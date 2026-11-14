//! Efeitos de uma camada do motion: o catálogo inteiro do EffectCraft (os mesmos efeitos do
//! After Effects), a lista de efeitos da camada e cada parâmetro, lido e escrito no tempo do
//! vídeo. É o que os painéis "Efeitos" e "Controles de efeito" usam.

use effectcraft_keyframe::{Keyframe, Value};
use effectcraft_project::build;
use effectcraft_project::props::{GroupKind, ParamUi, PropGroup, Property};
use effectcraft_project::{ItemId as EcItemId, Layer, Project as EcProject};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

/// Um efeito do catálogo.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub id: &'static str,
    /// Nome em português (o do After quando ainda não há tradução).
    pub nome: &'static str,
    /// O nome no After Effects (para quem vem de lá e para a busca).
    pub nome_after: &'static str,
    /// O que o efeito faz, numa frase.
    pub descricao: &'static str,
    /// Categoria, já em português.
    pub categoria: &'static str,
}

/// Nome em português e explicação de cada efeito, pelo nome do After (`dados/efeitos_pt.tsv`).
fn tabela_efeitos() -> &'static std::collections::HashMap<&'static str, (&'static str, &'static str)> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, (&'static str, &'static str)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        include_str!("dados/efeitos_pt.tsv")
            .lines()
            .filter_map(|l| {
                let mut c = l.split('\t');
                Some((c.next()?.trim(), (c.next()?.trim(), c.next().unwrap_or("").trim())))
            })
            .collect()
    })
}

/// Nomes de parâmetro em português, pelo nome do After (`dados/parametros_pt.tsv`).
fn tabela_parametros() -> &'static std::collections::HashMap<&'static str, &'static str> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        include_str!("dados/parametros_pt.tsv")
            .lines()
            .filter_map(|l| {
                let mut c = l.split('\t');
                Some((c.next()?.trim(), c.next()?.trim()))
            })
            .collect()
    })
}

/// O nome em português de um efeito do After (ou o próprio nome, se ainda não traduzido).
pub fn nome_pt(nome_after: &str) -> &str {
    tabela_efeitos().get(nome_after.trim()).map_or(nome_after, |(pt, _)| pt)
}

/// A explicação de um efeito (vazia se não houver).
pub fn descricao(nome_after: &str) -> &'static str {
    tabela_efeitos().get(nome_after.trim()).map_or("", |(_, d)| d)
}

/// O nome em português de um parâmetro (ou o original, se ainda não traduzido).
pub fn parametro_pt(nome_after: &str) -> String {
    tabela_parametros().get(nome_after.trim()).map_or_else(|| nome_after.to_string(), |pt| pt.to_string())
}

/// O nome de uma instância de efeito na camada em português ("Gaussian Blur 2" → "Desfoque
/// gaussiano 2"); o projeto guarda o nome do After (o pacote para o After continua igual).
fn nome_da_instancia(instancia: &str, id: &str) -> String {
    let Some(spec) = effectcraft_effects::find(id) else { return instancia.to_string() };
    match instancia.strip_prefix(spec.name) {
        Some(resto) => format!("{}{}", nome_pt(spec.name), resto),
        None => instancia.to_string(),
    }
}

/// Nome da categoria em português (as do After, traduzidas).
pub fn categoria_pt(c: &str) -> &'static str {
    match c {
        "3D Channel" => "Canal 3D",
        "Audio" => "Áudio",
        "Blur & Sharpen" => "Desfoque e nitidez",
        "Channel" => "Canal",
        "Color Correction" => "Correção de cor",
        "Distort" => "Distorção",
        "Expression Controls" => "Controles de expressão",
        "Generate" => "Gerar",
        "Immersive Video" => "Vídeo imersivo",
        "Keying" => "Recorte por cor",
        "Matte" => "Máscara de recorte",
        "Noise & Grain" => "Ruído e granulação",
        "Obsolete" => "Antigos",
        "Paint" => "Pintura",
        "Perspective" => "Perspectiva",
        "Simulation" => "Simulação",
        "Stylize" => "Estilizar",
        "Text" => "Texto",
        "Time" => "Tempo",
        "Transition" => "Transição",
        "Utility" => "Utilitário",
        _ => "Outros",
    }
}

/// O catálogo inteiro, por categoria e nome.
pub fn catalogo() -> Vec<Info> {
    let mut v: Vec<Info> = effectcraft_effects::all().into_iter().map(|s| Info { id: s.id, nome: nome_pt(s.name), nome_after: s.name, descricao: descricao(s.name), categoria: categoria_pt(s.category) }).collect();
    v.sort_by(|a, b| (a.categoria, a.nome).cmp(&(b.categoria, b.nome)));
    v
}

/// Busca por nome (aceita os apelidos do After) ou categoria.
pub fn buscar(texto: &str) -> Vec<Info> {
    let q = texto.trim().to_lowercase();
    catalogo().into_iter().filter(|i| q.is_empty() || i.categoria.to_lowercase().contains(&q) || i.nome.to_lowercase().contains(&q) || i.nome_after.to_lowercase().contains(&q) || effectcraft_effects::find(i.id).is_some_and(|s| effectcraft_effects::name_matches(s, &q))).collect()
}

/// Como um parâmetro é mostrado no painel.
#[derive(Clone, Debug, PartialEq)]
pub enum Tipo {
    Numero { min: f64, max: f64, casas: u8, sufixo: &'static str },
    Ponto,
    Cor,
    Chave,
    Lista(Vec<String>),
    /// Outra camada do motion.
    Camada,
    Texto,
    /// Existe, mas ainda não tem editor aqui (caminho, degradê, arquivo).
    SoLeitura,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub uid: u64,
    /// Em português (o do After quando ainda não há tradução).
    pub nome: String,
    pub nome_after: String,
    pub tipo: Tipo,
    pub valor: Value,
    pub animada: bool,
    pub key_no_cursor: bool,
    /// Pode ter cronômetro (número, ponto, cor).
    pub animavel: bool,
    /// Recuo: parâmetros dentro de um subgrupo do efeito.
    pub nivel: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Efeito {
    pub uid: u64,
    pub id: String,
    pub nome: String,
    pub nome_after: String,
    pub descricao: &'static str,
    pub ligado: bool,
    pub params: Vec<Param>,
}

const TOLERANCIA: i64 = 2;

fn camada(p: &EcProject, comp: EcItemId, i: usize) -> Option<&Layer> {
    p.comp(comp)?.layers.get(i)
}

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

fn tempo_camada(l: &Layer, mapa: &MapaTempo, t: Tick) -> effectcraft_time::Tick {
    l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0))
}

fn key_perto(p: &Property, t: effectcraft_time::Tick) -> Option<usize> {
    p.keys.iter().position(|k| (k.time.0 - t.0).abs() <= TOLERANCIA)
}

fn tipo_de(pr: &Property) -> Option<Tipo> {
    Some(match &pr.ui {
        ParamUi::Hidden => return None,
        ParamUi::Slider { slider_min, slider_max, decimals, .. } => Tipo::Numero { min: *slider_min, max: *slider_max, casas: *decimals, sufixo: "" },
        ParamUi::Percent => Tipo::Numero { min: 0.0, max: 100.0, casas: 0, sufixo: "%" },
        ParamUi::Angle => Tipo::Numero { min: -360.0, max: 360.0, casas: 0, sufixo: "°" },
        ParamUi::Pixels => Tipo::Numero { min: 0.0, max: 500.0, casas: 0, sufixo: " px" },
        ParamUi::Number => match pr.value {
            Value::Scalar(_) => Tipo::Numero { min: f64::NEG_INFINITY, max: f64::INFINITY, casas: 1, sufixo: "" },
            Value::Vec2(_) => Tipo::Ponto,
            Value::Color(_) => Tipo::Cor,
            Value::Bool(_) => Tipo::Chave,
            Value::Str(_) => Tipo::Texto,
            _ => Tipo::SoLeitura,
        },
        ParamUi::Point => Tipo::Ponto,
        ParamUi::Color => Tipo::Cor,
        ParamUi::Checkbox => Tipo::Chave,
        ParamUi::Popup { options } => Tipo::Lista(options.iter().map(|o| parametro_pt(o)).collect()),
        ParamUi::Layer => Tipo::Camada,
        ParamUi::Text => Tipo::Texto,
        _ => Tipo::SoLeitura,
    })
}

fn id_do_efeito(g: &PropGroup) -> String {
    match &g.kind {
        GroupKind::Effect { effect } => effect.clone(),
        _ => g.match_id.clone(),
    }
}

fn juntar_params(g: &PropGroup, efeito: &str, raiz: &PropGroup, lt: effectcraft_time::Tick, nivel: u8, saida: &mut Vec<Param>) {
    for n in &g.children {
        if let Some(pr) = n.as_prop() {
            let Some(tipo) = tipo_de(pr) else { continue };
            // o After esconde parâmetros que não valem para a opção escolhida
            let valor_de = |id: &str| raiz.get(id).map(|q| q.value_at(lt));
            if !effectcraft_effects::catalog::param_shown(efeito, &pr.match_id, &valor_de) {
                continue;
            }
            let animavel = matches!(tipo, Tipo::Numero { .. } | Tipo::Ponto | Tipo::Cor) && !pr.hold_only;
            saida.push(Param { uid: pr.uid, nome: parametro_pt(&pr.name), nome_after: pr.name.clone(), tipo, valor: pr.value_at(lt), animada: pr.is_animated(), key_no_cursor: key_perto(pr, lt).is_some(), animavel, nivel });
        } else if let Some(sub) = n.as_group() {
            juntar_params(sub, efeito, raiz, lt, nivel + 1, saida);
        }
    }
}

/// Os efeitos da camada `i`, na ordem em que são aplicados, com os valores no cursor.
pub fn listar(p: &EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> Vec<Efeito> {
    let Some(l) = camada(p, comp, i) else { return Vec::new() };
    let lt = tempo_camada(l, mapa, t);
    let Some(fx) = l.effects() else { return Vec::new() };
    fx.groups()
        .map(|g| {
            let id = id_do_efeito(g);
            let mut params = Vec::new();
            juntar_params(g, &id, g, lt, 0, &mut params);
            let nome = nome_da_instancia(&g.name, &id);
            let descricao = effectcraft_effects::find(&id).map_or("", |s| descricao(s.name));
            let nome_after = effectcraft_effects::find(&id).map_or_else(|| g.name.clone(), |s| s.name.to_string());
            Efeito { uid: g.uid, id, nome, nome_after, descricao, ligado: g.enabled, params }
        })
        .collect()
}

/// Põe um efeito no fim da lista da camada `i`. Devolve o identificador do efeito criado.
pub fn adicionar(p: &mut EcProject, comp: EcItemId, i: usize, id: &str) -> Option<u64> {
    let spec = effectcraft_effects::lookup(id)?;
    let (w, h) = p.comp(comp).map(|c| (c.width as f64, c.height as f64))?;
    let mut proximo = p.next_id;
    let l = camada_mut(p, comp, i)?;
    if l.props.sub("effects").is_none() {
        let g = build::effects(&mut build::Ids(&mut proximo));
        l.props.children.push(g.into());
    }
    let fx = l.props.sub_mut("effects")?;
    let n = fx.groups().filter(|g| id_do_efeito(g) == spec.id).count();
    let nome = if n == 0 { spec.name.to_string() } else { format!("{} {}", spec.name, n + 1) };
    let g = effectcraft_effects::instantiate(spec, &mut build::Ids(&mut proximo), &nome, [w, h]);
    let uid = g.uid;
    fx.children.push(g.into());
    p.next_id = p.next_id.max(proximo);
    Some(uid)
}

fn posicao(fx: &PropGroup, uid: u64) -> Option<usize> {
    fx.children.iter().position(|c| c.as_group().is_some_and(|g| g.uid == uid))
}

fn efeito_mut(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64) -> Option<&mut PropGroup> {
    let fx = camada_mut(p, comp, i)?.props.sub_mut("effects")?;
    let k = posicao(fx, uid)?;
    fx.children[k].as_group_mut()
}

pub fn remover(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64) -> bool {
    let Some(fx) = camada_mut(p, comp, i).and_then(|l| l.props.sub_mut("effects")) else { return false };
    let Some(k) = posicao(fx, uid) else { return false };
    fx.children.remove(k);
    true
}

/// Liga ou desliga o efeito (o "fx" do After).
pub fn ligar(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64, ligado: bool) -> bool {
    let Some(g) = efeito_mut(p, comp, i, uid) else { return false };
    g.enabled = ligado;
    true
}

/// Sobe (`-1`) ou desce (`+1`) o efeito na ordem.
pub fn mover(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64, passo: i32) -> bool {
    let Some(fx) = camada_mut(p, comp, i).and_then(|l| l.props.sub_mut("effects")) else { return false };
    let Some(k) = posicao(fx, uid) else { return false };
    let alvo = k as i32 + passo;
    if alvo < 0 || alvo as usize >= fx.children.len() {
        return false;
    }
    fx.children.swap(k, alvo as usize);
    true
}

/// Uma cópia do efeito logo abaixo, com identificadores novos.
pub fn duplicar(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64) -> bool {
    let mut proximo = p.next_id;
    let Some(fx) = camada_mut(p, comp, i).and_then(|l| l.props.sub_mut("effects")) else { return false };
    let Some(k) = posicao(fx, uid) else { return false };
    let Some(mut g) = fx.children[k].as_group().cloned() else { return false };
    g.reassign_uids(&mut proximo);
    g.name = format!("{} cópia", g.name);
    fx.children.insert(k + 1, g.into());
    p.next_id = p.next_id.max(proximo);
    true
}

/// Volta todos os parâmetros do efeito ao padrão (e tira os keyframes).
pub fn restaurar(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64) -> bool {
    let (w, h) = match p.comp(comp) {
        Some(c) => (c.width as f64, c.height as f64),
        None => return false,
    };
    let Some(g) = efeito_mut(p, comp, i, uid) else { return false };
    let id = id_do_efeito(g);
    let Some(spec) = effectcraft_effects::find(&id) else { return false };
    for ps in &spec.params {
        let folha = ps.id.rsplit('/').next().unwrap_or(ps.id);
        let padrao = effectcraft_effects::default_value(ps, [w, h]);
        g.walk_mut(&mut |pr| {
            if pr.match_id == folha {
                pr.value = padrao.clone();
                pr.keys.clear();
            }
        });
    }
    true
}

fn param_mut<'a>(p: &'a mut EcProject, comp: EcItemId, i: usize, uid: u64, mapa: &MapaTempo, t: Tick) -> Option<(&'a mut Property, effectcraft_time::Tick)> {
    let l = camada_mut(p, comp, i)?;
    let lt = tempo_camada(l, mapa, t);
    let pr = l.props.sub_mut("effects")?.find_mut(uid)?;
    Some((pr, lt))
}

/// Muda o valor de um parâmetro no cursor (keyframe se animado; valor fixo se não).
pub fn escrever(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64, mapa: &MapaTempo, t: Tick, valor: Value) -> bool {
    let Some((pr, lt)) = param_mut(p, comp, i, uid, mapa, t) else { return false };
    let lt = key_perto(pr, lt).map_or(lt, |k| pr.keys[k].time);
    pr.set_value_at(lt, valor);
    true
}

pub fn animar(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64, mapa: &MapaTempo, t: Tick, ligar: bool) -> bool {
    let Some((pr, lt)) = param_mut(p, comp, i, uid, mapa, t) else { return false };
    pr.set_animated(ligar, lt);
    true
}

pub fn alternar_key(p: &mut EcProject, comp: EcItemId, i: usize, uid: u64, mapa: &MapaTempo, t: Tick) -> bool {
    let Some((pr, lt)) = param_mut(p, comp, i, uid, mapa, t) else { return false };
    match key_perto(pr, lt) {
        Some(k) => {
            pr.keys.remove(k);
        }
        None => {
            let v = pr.value_at(lt);
            effectcraft_keyframe::set_key(&mut pr.keys, Keyframe::new(lt, v));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::motion_texto;

    fn mapa() -> MapaTempo {
        MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(filmcraft_time::TICKS_PER_SECOND * 3) }
    }

    #[test]
    fn catalogo_tem_centenas_de_efeitos_todos_com_categoria() {
        let c = catalogo();
        assert!(c.len() > 200, "{}", c.len());
        assert!(c.iter().all(|i| i.categoria != "Outros"), "categoria sem tradução: {:?}", c.iter().find(|i| i.categoria == "Outros"));
        assert!(buscar("gaussian").iter().any(|i| i.nome.to_lowercase().contains("gaussian")));
        assert!(buscar("desfoque").len() > 3);
    }

    /// Todo efeito do catálogo tem nome em português e explicação (e a tabela não tem sobra).
    #[test]
    fn todo_efeito_tem_nome_em_portugues_e_explicacao() {
        let c = catalogo();
        let faltando: Vec<&str> = c.iter().filter(|i| i.nome == i.nome_after && !matches!(i.nome_after, "Cryptomatte" | "Colorama" | "Compressor" | "Fractal")).map(|i| i.nome_after).collect();
        assert!(faltando.is_empty(), "sem tradução: {faltando:?}");
        let sem_texto: Vec<&str> = c.iter().filter(|i| i.descricao.is_empty()).map(|i| i.nome_after).collect();
        assert!(sem_texto.is_empty(), "sem explicação: {sem_texto:?}");
        let nomes: std::collections::HashSet<&str> = c.iter().map(|i| i.nome_after).collect();
        let sobra: Vec<&&str> = tabela_efeitos().keys().filter(|k| !nomes.contains(**k)).collect();
        assert!(sobra.is_empty(), "na tabela mas não no catálogo: {sobra:?}");
        assert_eq!(parametro_pt("Blurriness"), "Quantidade de desfoque");
        assert_eq!(parametro_pt("Algo Novo"), "Algo Novo");
        assert!(buscar("desfoque gaussiano").iter().any(|i| i.nome_after == "Gaussian Blur"));
        assert!(buscar("glow").iter().any(|i| i.nome == "Brilho"));
    }

    #[test]
    fn adiciona_muda_anima_reordena_e_remove() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        let m = mapa();
        let antes = listar(&p, comp, 0, &m, Tick(0)).len();
        let desfoque_id = buscar("gaussian blur")[0].id;
        let brilho_id = buscar("glow")[0].id;
        let a = adicionar(&mut p, comp, 0, desfoque_id).unwrap();
        let b = adicionar(&mut p, comp, 0, brilho_id).unwrap();
        let lista = listar(&p, comp, 0, &m, Tick(0));
        assert_eq!(lista[antes..].iter().map(|e| e.uid).collect::<Vec<_>>(), vec![a, b]);
        let num = lista[antes].params.iter().find(|q| matches!(q.tipo, Tipo::Numero { .. }) && q.animavel).expect("o desfoque tem um número").clone();
        assert!(escrever(&mut p, comp, 0, num.uid, &m, Tick(0), Value::Scalar(42.0)));
        assert!(animar(&mut p, comp, 0, num.uid, &m, Tick(0), true));
        let um_seg = Tick(filmcraft_time::TICKS_PER_SECOND);
        assert!(escrever(&mut p, comp, 0, num.uid, &m, um_seg, Value::Scalar(0.0)));
        let ver = |p: &EcProject, t: Tick| listar(p, comp, 0, &m, t).into_iter().find(|e| e.uid == a).unwrap().params.into_iter().find(|q| q.uid == num.uid).unwrap();
        assert_eq!(ver(&p, Tick(0)).valor, Value::Scalar(42.0));
        assert_eq!(ver(&p, um_seg).valor, Value::Scalar(0.0));
        assert!(ver(&p, um_seg).animada && ver(&p, um_seg).key_no_cursor);
        assert!(mover(&mut p, comp, 0, b, -1));
        assert_eq!(listar(&p, comp, 0, &m, Tick(0))[antes].uid, b);
        assert!(ligar(&mut p, comp, 0, b, false));
        assert!(!listar(&p, comp, 0, &m, Tick(0))[antes].ligado);
        assert!(duplicar(&mut p, comp, 0, a));
        assert_eq!(listar(&p, comp, 0, &m, Tick(0)).len(), antes + 3);
        assert!(restaurar(&mut p, comp, 0, a));
        assert!(!ver(&p, Tick(0)).animada);
        assert!(remover(&mut p, comp, 0, a));
        assert!(remover(&mut p, comp, 0, b));
        assert_eq!(listar(&p, comp, 0, &m, Tick(0)).len(), antes + 1);
    }

    /// Todo efeito do catálogo entra numa camada e é listado sem quebrar.
    #[test]
    fn todo_efeito_do_catalogo_pode_ser_adicionado() {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 1.0, "Oi");
        let antes = listar(&p, comp, 0, &mapa(), Tick(0)).len();
        for inf in catalogo() {
            assert!(adicionar(&mut p, comp, 0, inf.id).is_some(), "{}", inf.id);
        }
        assert_eq!(listar(&p, comp, 0, &mapa(), Tick(0)).len(), antes + catalogo().len());
    }
}

#[cfg(test)]
mod despejo {
    #[test]
    #[ignore]
    fn despejar_catalogo() {
        let mut s = String::new();
        for i in super::catalogo() {
            s.push_str(&format!("{}\t{}\t{}\n", i.id, i.nome, i.categoria));
        }
        std::fs::write("C:/jtmp/catalogo_efeitos.tsv", s).unwrap();
        // nomes de parâmetro, com quantos efeitos usam cada um
        let mut conta: std::collections::BTreeMap<String, usize> = Default::default();
        for spec in effectcraft_effects::all() {
            for ps in &spec.params {
                *conta.entry(ps.name.to_string()).or_default() += 1;
            }
        }
        let mut v: Vec<_> = conta.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let t: String = v.iter().map(|(n, c)| format!("{c}	{n}
")).collect();
        std::fs::write("C:/jtmp/parametros_efeitos.tsv", t).unwrap();
    }
}
