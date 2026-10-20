//! Pacote para o After Effects: um script `.jsx` que recria o motion no After (composições,
//! precomps, textos, sólidos, transformação com keyframes, interpolação e suavização) e um
//! relatório do que não tem equivalente. Não gera `.aep` (formato fechado).

use effectcraft_keyframe::{Interp, Keyframe, Justify, TextDoc, Value};
use effectcraft_project::{ItemId as EcItemId, ItemKind, Layer, LayerSource, Project as EcProject};
use effectcraft_time::TICKS_PER_SECOND;

#[derive(Clone, Debug, PartialEq)]
pub struct Pacote {
    pub jsx: String,
    /// O que não foi para o script (vira item do relatório).
    pub avisos: Vec<String>,
    /// Fontes usadas (o After precisa tê-las instaladas).
    pub fontes: Vec<String>,
}

/// Texto JavaScript entre aspas, com escape.
fn js(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

fn seg(t: effectcraft_time::Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND as f64
}

fn num(v: f64) -> String {
    let r = (v * 10_000.0).round() / 10_000.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r}") }
}

fn rgb(c: [f32; 4]) -> String {
    format!("[{}, {}, {}]", num(f64::from(c[0])), num(f64::from(c[1])), num(f64::from(c[2])))
}

struct Gerador<'a> {
    p: &'a EcProject,
    linhas: Vec<String>,
    avisos: Vec<String>,
    fontes: Vec<String>,
    feitas: Vec<(EcItemId, String)>,
}

impl Gerador<'_> {
    fn l(&mut self, s: impl Into<String>) {
        self.linhas.push(s.into());
    }

    /// Cria a composição (e as precomps que ela usa, antes) e devolve o nome da variável JS.
    fn comp(&mut self, id: EcItemId) -> Option<String> {
        if let Some((_, v)) = self.feitas.iter().find(|(i, _)| *i == id) {
            return Some(v.clone());
        }
        let c = self.p.comp(id)?;
        let nome = self.p.items.get(&id).map(|i| i.name.clone()).unwrap_or_else(|| "Motion".into());
        // precomps primeiro
        for l in &c.layers {
            if let LayerSource::Comp { item } = &l.source {
                self.comp(*item);
            }
        }
        let v = format!("c{}", id.0);
        let fps = c.frame_rate.num as f64 / c.frame_rate.den.max(1) as f64;
        self.l(format!("var {v} = app.project.items.addComp({}, {}, {}, 1, {}, {});", js(&nome), c.width, c.height, num(seg(c.duration)), num(fps)));
        self.l(format!("{v}.bgColor = [{}, {}, {}];", num(f64::from(c.background[0])), num(f64::from(c.background[1])), num(f64::from(c.background[2]))));
        self.feitas.push((id, v.clone()));
        // no After cada camada nova entra por cima: cria de baixo para cima
        for (i, l) in c.layers.iter().enumerate().rev() {
            self.camada(&v, &nome, i, l);
        }
        Some(v)
    }

    fn camada(&mut self, comp: &str, nome_comp: &str, i: usize, l: &Layer) {
        let lv = format!("{comp}_l{i}");
        let criada = match &l.source {
            LayerSource::Text => {
                self.l(format!("var {lv} = {comp}.layers.addText(\"\");"));
                true
            }
            LayerSource::Solid { item } => match self.p.items.get(item).map(|it| &it.kind) {
                Some(ItemKind::Solid(s)) => {
                    let cor = [s.color[0], s.color[1], s.color[2], 1.0];
                    self.l(format!("var {lv} = {comp}.layers.addSolid({}, {}, {}, {}, 1);", rgb(cor), js(&l.name), s.width, s.height));
                    true
                }
                _ => false,
            },
            LayerSource::Comp { item } => match self.feitas.iter().find(|(id, _)| id == item).map(|(_, v)| v.clone()) {
                Some(pv) => {
                    self.l(format!("var {lv} = {comp}.layers.add({pv});"));
                    true
                }
                None => false,
            },
            LayerSource::Null => {
                self.l(format!("var {lv} = {comp}.layers.addNull();"));
                true
            }
            _ => false,
        };
        if !criada {
            self.avisos.push(format!("{nome_comp} › {}: tipo de camada sem equivalente no script (formas, mídia, câmera…); fica de fora", l.name));
            return;
        }
        self.l(format!("{lv}.name = {};", js(&l.name)));
        self.l(format!("{lv}.startTime = {}; {lv}.inPoint = {}; {lv}.outPoint = {};", num(seg(l.start_time)), num(seg(l.in_point)), num(seg(l.out_point))));
        if matches!(l.source, LayerSource::Text) {
            self.texto(&lv, l);
        }
        for (caminho, nome_ae) in [("transform/anchor", "Anchor Point"), ("transform/position", "Position"), ("transform/scale", "Scale"), ("transform/rotation", "Rotation"), ("transform/opacity", "Opacity")] {
            if let Some(pr) = l.props.prop(caminho) {
                self.propriedade(&lv, l, nome_ae, &pr.value, &pr.keys);
                if pr.has_expression() {
                    self.avisos.push(format!("{} › {nome_ae}: expressão não exportada", l.name));
                }
            }
        }
        if let Some(fx) = l.effects() {
            let mut outros = 0;
            for g in fx.groups() {
                if g.match_id == "ec.perspective.dropshadow" {
                    self.sombra(&lv, g);
                } else {
                    outros += 1;
                }
            }
            if outros > 0 {
                self.avisos.push(format!("{} : efeitos não exportados (aplicar no After ou usar o render)", l.name));
            }
        }
        if l.masks().is_some_and(|m| !m.children.is_empty()) {
            self.avisos.push(format!("{} : máscaras não exportadas", l.name));
        }
    }

    /// Drop Shadow: os parâmetros têm a mesma ordem no After (Shadow Color, Opacity, Direction,
    /// Distance, Softness, Shadow Only). A opacidade do Drop Shadow do After vai de 0 a 255 por
    /// dentro (mostra em %): o script confere o máximo do controle antes de escrever.
    fn sombra(&mut self, lv: &str, g: &effectcraft_project::PropGroup) {
        let n = |id: &str| match g.get(id).map(|p| &p.value) {
            Some(Value::Scalar(v)) => *v,
            _ => 0.0,
        };
        let cor = match g.get("color").map(|p| &p.value) {
            Some(Value::Color(c)) => [c[0] as f32, c[1] as f32, c[2] as f32, 1.0],
            _ => [0.0, 0.0, 0.0, 1.0],
        };
        self.l(format!("var fx = {lv}.property(\"ADBE Effect Parade\").addProperty(\"ADBE Drop Shadow\");"));
        self.l(format!("fx.property(1).setValue({});", rgb(cor)));
        self.l(format!("var op = fx.property(2); op.setValue(op.maxValue > 100 ? {} * 2.55 : {});", num(n("opacity")), num(n("opacity"))));
        self.l(format!("fx.property(3).setValue({}); fx.property(4).setValue({}); fx.property(5).setValue({});", num(n("direction")), num(n("distance")), num(n("softness"))));
    }

    /// Valor no formato do After para a propriedade.
    fn valor(nome_ae: &str, v: &Value) -> Option<(String, usize)> {
        match (nome_ae, v) {
            ("Position" | "Anchor Point", Value::Vec3([x, y, _]) | Value::Vec2([x, y])) => Some((format!("[{}, {}]", num(*x), num(*y)), 1)),
            ("Scale", Value::Vec3([x, y, z])) => Some((format!("[{}, {}, {}]", num(*x), num(*y), num(*z)), 3)),
            ("Scale", Value::Vec2([x, y])) => Some((format!("[{}, {}, 100]", num(*x), num(*y)), 3)),
            (_, Value::Scalar(s)) => Some((num(*s), 1)),
            _ => None,
        }
    }

    fn propriedade(&mut self, lv: &str, l: &Layer, nome_ae: &str, valor: &Value, keys: &[Keyframe]) {
        let pv = format!("{lv}.property(\"Transform\").property({})", js(nome_ae));
        if keys.is_empty() {
            if let Some((v, _)) = Self::valor(nome_ae, valor) {
                self.l(format!("{pv}.setValue({v});"));
            }
            return;
        }
        for k in keys {
            if let Some((v, _)) = Self::valor(nome_ae, &k.value) {
                // keyframes do EffectCraft ficam no tempo da camada; no After, no tempo da comp
                self.l(format!("{pv}.setValueAtTime({}, {v});", num(seg(l.comp_time(k.time)))));
            }
        }
        let dims = keys.first().and_then(|k| Self::valor(nome_ae, &k.value)).map_or(1, |(_, d)| d);
        let tipo = |i: Interp| match i {
            Interp::Linear => "KeyframeInterpolationType.LINEAR",
            Interp::Bezier => "KeyframeInterpolationType.BEZIER",
            Interp::Hold => "KeyframeInterpolationType.HOLD",
        };
        for (n, k) in keys.iter().enumerate() {
            let i = n + 1;
            self.l(format!("{pv}.setInterpolationTypeAtKey({i}, {}, {});", tipo(k.in_interp), tipo(k.out_interp)));
            if !k.in_ease.is_empty() || !k.out_ease.is_empty() {
                let eases = |e: &[effectcraft_keyframe::Ease]| {
                    let um = |x: &effectcraft_keyframe::Ease| format!("new KeyframeEase({}, {})", num(x.speed), num((x.influence * 100.0).clamp(0.1, 100.0)));
                    let base = e.first().copied().unwrap_or_default();
                    (0..dims).map(|d| um(e.get(d).unwrap_or(&base))).collect::<Vec<_>>().join(", ")
                };
                self.l(format!("{pv}.setTemporalEaseAtKey({i}, [{}], [{}]);", eases(&k.in_ease), eases(&k.out_ease)));
            }
        }
    }

    fn doc(&mut self, var: &str, d: &TextDoc) {
        if !d.font.is_empty() && !self.fontes.contains(&format!("{} {}", d.font, d.style)) {
            self.fontes.push(format!("{} {}", d.font, d.style));
        }
        self.l(format!("{var}.text = {};", js(&d.text)));
        self.l(format!("{var}.fontSize = {};", num(d.size)));
        if !d.font.is_empty() {
            // nome PostScript ("Inter-Bold"); se a fonte não estiver instalada o After usa outra
            self.l(format!("try {{ {var}.font = {}; }} catch (e) {{}}", js(&format!("{}-{}", d.font.replace(' ', ""), d.style.replace(' ', "")))));
        }
        self.l(format!("{var}.applyFill = true; {var}.fillColor = {};", rgb(d.fill)));
        if d.apply_stroke && d.stroke_width > 0.0 {
            self.l(format!("{var}.applyStroke = true; {var}.strokeColor = {}; {var}.strokeWidth = {}; {var}.strokeOverFill = {};", rgb(d.stroke), num(d.stroke_width), d.stroke_over_fill));
        }
        let j = match d.justify {
            Justify::Center => "CENTER_JUSTIFY",
            Justify::Right => "RIGHT_JUSTIFY",
            _ => "LEFT_JUSTIFY",
        };
        self.l(format!("{var}.justification = ParagraphJustification.{j};"));
        // cor/tamanho por trecho (legenda palavra por palavra): só nas versões do After que têm
        // TextDocument.characterRange; nas outras o texto fica com a cor base
        if d.runs.len() > 1 {
            let mut ini = 0;
            for r in &d.runs {
                let fim = ini + r.len;
                if r.style.fill != d.fill || (r.style.size - d.size).abs() > 1e-6 {
                    self.l(format!(
                        "if ({var}.characterRange) {{ var r = {var}.characterRange({ini}, {fim}); r.fillColor = {}; r.fontSize = {}; }}",
                        rgb(r.style.fill),
                        num(r.style.size)
                    ));
                }
                ini = fim;
            }
        }
    }

    fn texto(&mut self, lv: &str, l: &Layer) {
        let Some(pr) = l.props.prop("text/sourceText") else { return };
        let st = format!("{lv}.property(\"Source Text\")");
        let docs: Vec<(Option<f64>, TextDoc)> = if pr.keys.is_empty() {
            match &pr.value {
                Value::Text(d) => vec![(None, (**d).clone())],
                _ => vec![],
            }
        } else {
            pr.keys.iter().filter_map(|k| match &k.value {
                Value::Text(d) => Some((Some(seg(l.comp_time(k.time))), (**d).clone())),
                _ => None,
            }).collect()
        };
        if docs.iter().any(|(_, d)| d.runs.len() > 1) {
            self.avisos.push(format!("{}: destaque por palavra precisa do After 2024 ou mais novo (nos antigos fica na cor base)", l.name));
        }
        for (t, d) in docs {
            self.l(format!("var td = {st}.value;"));
            self.doc("td", &d);
            match t {
                None => self.l(format!("{st}.setValue(td);")),
                Some(t) => self.l(format!("{st}.setValueAtTime({}, td);", num(t))),
            }
        }
    }
}

/// Gera o pacote de um motion: o script recria `comp` (e as precomps) no projeto aberto do After.
pub fn gerar(projeto: &EcProject, comp: EcItemId) -> Pacote {
    let mut g = Gerador { p: projeto, linhas: Vec::new(), avisos: Vec::new(), fontes: Vec::new(), feitas: Vec::new() };
    g.l("// Gerado pelo OZ Vídeo: recria o motion no After Effects (Arquivo > Scripts > Executar arquivo de script).");
    g.l("(function () {");
    g.l("app.beginUndoGroup(\"OZ Vídeo\");");
    let principal = g.comp(comp);
    if let Some(v) = &principal {
        g.l(format!("{v}.openInViewer();"));
    }
    g.l("app.endUndoGroup();");
    g.l("})();");
    Pacote { jsx: g.linhas.join("\n"), avisos: g.avisos, fontes: g.fontes }
}

/// Texto do relatório de compatibilidade.
pub fn relatorio(p: &Pacote, nome: &str) -> String {
    let mut s = format!("OZ Vídeo — pacote para o After Effects: {nome}\n\nComo usar: no After, Arquivo > Scripts > Executar arquivo de script… e escolha {nome}.jsx.\n\n");
    s += "Fontes usadas (instale no PC do After):\n";
    for f in &p.fontes {
        s += &format!("  - {f}\n");
    }
    if p.fontes.is_empty() {
        s += "  (nenhuma)\n";
    }
    s += "\nO que não tem equivalente no script:\n";
    for a in &p.avisos {
        s += &format!("  - {a}\n");
    }
    if p.avisos.is_empty() {
        s += "  Nada: tudo foi recriado.\n";
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Roda o script num EffectCraft limpo (que entende o modelo de objetos do After) e devolve
    /// o projeto resultante.
    fn rodar(jsx: &str) -> EcProject {
        let mut s = effectcraft_host::session();
        let r = s.execute("script.run", serde_json::json!({ "code": jsx })).expect("o script roda");
        assert!(r["error"].is_null(), "erro no script: {}\n{jsx}", r["error"]);
        (*s.project).clone()
    }

    fn comp_por_nome<'a>(p: &'a EcProject, nome: &str) -> &'a effectcraft_project::Comp {
        let id = p.items.values().find(|i| i.name == nome && p.comp(i.id).is_some()).unwrap_or_else(|| panic!("comp {nome}")).id;
        p.comp(id).unwrap()
    }

    #[test]
    fn texto_animado_vai_e_volta() {
        let (p, comp) = crate::criar::motion_texto(1920, 1080, (30, 1), 3.0, "Olá \"mundo\"");
        let pacote = gerar(&p, comp);
        assert!(pacote.avisos.is_empty(), "{:?}", pacote.avisos);
        let volta = rodar(&pacote.jsx);
        let c = comp_por_nome(&volta, "Texto");
        assert_eq!((c.width, c.height), (1920, 1080));
        assert_eq!(c.layers.len(), 1);
        let l = &c.layers[0];
        let orig = &p.comp(comp).unwrap().layers[0];
        // keyframes de opacidade e posição: mesmos tempos e valores
        for caminho in ["transform/opacity", "transform/position"] {
            let (a, b) = (orig.props.prop(caminho).unwrap(), l.props.prop(caminho).unwrap());
            assert_eq!(a.keys.len(), b.keys.len(), "{caminho}");
            for (x, y) in a.keys.iter().zip(&b.keys) {
                assert!((seg(orig.comp_time(x.time)) - seg(l.comp_time(y.time))).abs() < 0.002, "{caminho}: tempo {} vs {}", seg(orig.comp_time(x.time)), seg(l.comp_time(y.time)));
                assert_eq!(x.out_interp, y.out_interp, "{caminho}: interpolação");
            }
        }
        let Value::Text(d) = &l.props.prop("text/sourceText").unwrap().value else { panic!() };
        assert_eq!(d.text, "Olá \"mundo\"");
        assert!((d.size - 97.0).abs() < 0.5);
    }

    #[test]
    fn contorno_fonte_e_sombra_vao_e_voltam() {
        let (mut p, comp) = crate::criar::motion_texto(1920, 1080, (30, 1), 3.0, "Sombra");
        let mut t = crate::criar::ler_texto(&p, comp, 0).unwrap();
        t.fonte = "JetBrains Mono".into();
        t.estilo = "Regular".into();
        t.contorno = 10.0;
        crate::criar::escrever_texto(&mut p, comp, 0, &t);
        let s = crate::criar::Sombra { opacidade: 75.0, distancia: 9.0, suavidade: 14.0, ..Default::default() };
        crate::criar::escrever_sombra(&mut p, comp, 0, Some(s));
        let pacote = gerar(&p, comp);
        assert!(pacote.avisos.is_empty(), "a sombra tem equivalente: {:?}", pacote.avisos);
        let volta = rodar(&pacote.jsx);
        let id = volta.items.values().find(|i| i.name == "Texto" && volta.comp(i.id).is_some()).unwrap().id;
        let voltou = crate::criar::ler_sombra(&volta, id, 0).expect("sombra voltou");
        assert!((voltou.opacidade - 75.0).abs() < 0.01 && (voltou.distancia - 9.0).abs() < 0.01 && (voltou.suavidade - 14.0).abs() < 0.01, "{voltou:?}");
        let tv = crate::criar::ler_texto(&volta, id, 0).unwrap();
        // o After guarda a fonte pelo nome PostScript
        assert_eq!((tv.fonte.as_str(), tv.contorno), ("JetBrainsMono-Regular", 10.0));
    }

    #[test]
    fn tarja_com_precomp_e_solidos() {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let pacote = gerar(&p, comp);
        let volta = rodar(&pacote.jsx);
        let orig = p.comp(comp).unwrap();
        let c = comp_por_nome(&volta, "Lower Third");
        let exportaveis = orig.layers.iter().filter(|l| matches!(l.source, LayerSource::Text | LayerSource::Solid { .. } | LayerSource::Comp { .. } | LayerSource::Null)).count();
        assert_eq!(c.layers.len(), exportaveis, "as camadas que têm equivalente voltaram; avisos: {:?}", pacote.avisos);
        let nomes = |c: &effectcraft_project::Comp| c.layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>();
        let esperados: Vec<String> = orig.layers.iter().filter(|l| matches!(l.source, LayerSource::Text | LayerSource::Solid { .. } | LayerSource::Comp { .. } | LayerSource::Null)).map(|l| l.name.clone()).collect();
        assert_eq!(nomes(c), esperados, "mesma ordem de cima para baixo");
    }

    #[test]
    fn legenda_avisa_do_destaque_por_palavra() {
        use crate::legendas::{Estilo, Palavra, motion_legendas};
        let s = |x: f64| filmcraft_time::Tick((x * TICKS_PER_SECOND as f64) as i64);
        let palavras = vec![Palavra { texto: "oi".into(), inicio: s(0.0), fim: s(0.4) }, Palavra { texto: "gente".into(), inicio: s(0.4), fim: s(0.9) }];
        let (p, comp, _) = motion_legendas(1080, 1920, (30, 1), &palavras, &Estilo::default()).unwrap();
        let pacote = gerar(&p, comp);
        assert!(pacote.avisos.iter().any(|a| a.contains("palavra")), "{:?}", pacote.avisos);
        let volta = rodar(&pacote.jsx);
        let c = comp_por_nome(&volta, "Legendas");
        let src = c.layers[0].props.prop("text/sourceText").unwrap();
        assert_eq!(src.keys.len(), 2, "uma troca de texto por palavra");
        assert!(relatorio(&pacote, "Legendas").contains("Fontes usadas"));
    }
}
