//! Correção de cor completa do clipe (como o Lumetri do Premiere): básico, rodas de cor, curvas,
//! HSL por faixa de cor, LUT e looks prontos. Tudo vai no efeito "lumetri" do FilmCraft, então
//! entra no desfazer (um gesto = um passo), aparece no visor e vai junto na exportação.
//!
//! O que é do OZ e não do motor: o HSL por faixa (vermelho, laranja…) é montado com as curvas
//! Matiz × Matiz / Matiz × Saturação / Matiz × Luminância do Lumetri, um ponto por faixa.

use filmcraft_engine::Session;
use filmcraft_project::keyframe::ParamValue;
use filmcraft_project::{ClipId, TrackItem};
use serde_json::{Value, json};

/// Controles do cartão Básico: (parâmetro do Lumetri, nome, mínimo, máximo, padrão, passo).
pub const BASICO: [(&str, &str, f64, f64, f64, f64); 10] = [
    ("exposure", "Exposição", -5.0, 5.0, 0.0, 0.05),
    ("contrast", "Contraste", -100.0, 100.0, 0.0, 1.0),
    ("highlights", "Realces", -100.0, 100.0, 0.0, 1.0),
    ("shadows", "Sombras", -100.0, 100.0, 0.0, 1.0),
    ("whites", "Brancos", -100.0, 100.0, 0.0, 1.0),
    ("blacks", "Pretos", -100.0, 100.0, 0.0, 1.0),
    ("temperature", "Temperatura", -100.0, 100.0, 0.0, 1.0),
    ("tint", "Matiz", -100.0, 100.0, 0.0, 1.0),
    ("vibrance", "Vibração", -100.0, 100.0, 0.0, 1.0),
    ("saturation", "Saturação", 0.0, 200.0, 100.0, 1.0),
];

/// Rodas: (parâmetro da roda, parâmetro da luminância, nome).
pub const RODAS: [(&str, &str, &str); 3] = [
    ("wheel_shadows", "wheel_shadows_l", "Sombras"),
    ("wheel_midtones", "wheel_midtones_l", "Meios-tons"),
    ("wheel_highlights", "wheel_highlights_l", "Realces"),
];

/// Curvas: (parâmetro, nome).
pub const CURVAS: [(&str, &str); 4] = [("curve_luma", "RGB"), ("curve_red", "Vermelho"), ("curve_green", "Verde"), ("curve_blue", "Azul")];

/// Faixas do HSL: (nome, matiz central em graus).
pub const FAIXAS: [(&str, f32); 8] = [
    ("Vermelho", 0.0),
    ("Laranja", 30.0),
    ("Amarelo", 60.0),
    ("Verde", 120.0),
    ("Ciano", 180.0),
    ("Azul", 230.0),
    ("Roxo", 275.0),
    ("Magenta", 320.0),
];

/// Quanto o matiz de uma faixa pode girar (graus, para cada lado).
pub const GIRO_MAX: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Grade {
    /// Na ordem de [`BASICO`].
    pub basico: [f64; 10],
    /// Look pronto (0 = nenhum), ver `propriedades_clipe::VISUAIS`.
    pub visual: u32,
    /// Por roda: x, y (dentro do círculo de raio 1) e luminância (-100 a 100).
    pub rodas: [[f64; 3]; 3],
    /// Pontos (x, y) de 0 a 1, na ordem de [`CURVAS`].
    pub curvas: [Vec<[f32; 2]>; 4],
    /// Por faixa de [`FAIXAS`]: matiz (graus, ±[`GIRO_MAX`]), saturação e luminância (-100 a 100).
    pub hsl: [[f64; 3]; 8],
    /// Referência da LUT no projeto ("lib:<id>"), vazia = nenhuma.
    pub lut: String,
    /// 0 a 100 (%).
    pub lut_intensidade: f64,
}

pub fn curva_neutra() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [1.0, 1.0]]
}

impl Default for Grade {
    fn default() -> Self {
        Grade {
            basico: BASICO.map(|b| b.4),
            visual: 0,
            rodas: [[0.0; 3]; 3],
            curvas: [curva_neutra(), curva_neutra(), curva_neutra(), curva_neutra()],
            hsl: [[0.0; 3]; 8],
            lut: String::new(),
            lut_intensidade: 100.0,
        }
    }
}

fn achar(s: &Session, clip: ClipId) -> Option<&TrackItem> {
    s.active_sequence()?.find_item(clip).map(|(_, c)| c)
}

pub fn tem_lumetri(s: &Session, clip: ClipId) -> bool {
    achar(s, clip).is_some_and(|c| c.effects.iter().any(|e| e.effect == "lumetri"))
}

/// Valor de uma curva de matiz no ponto `x` (0–1): o ponto mais perto (as curvas que o OZ grava
/// têm um ponto por faixa).
fn y_da_curva_matiz(c: &[[f32; 2]], x: f32) -> Option<f32> {
    c.iter().find(|p| (p[0] - x).abs() < 1e-3).map(|p| p[1])
}

pub fn ler(s: &Session, clip: ClipId) -> Grade {
    let mut g = Grade::default();
    let Some(e) = achar(s, clip).and_then(|c| c.effects.iter().find(|e| e.effect == "lumetri")) else { return g };
    let num = |p: &str, padrao: f64| e.param(p).and_then(|x| x.value.as_f64()).unwrap_or(padrao);
    for (i, b) in BASICO.iter().enumerate() {
        g.basico[i] = num(b.0, b.4);
    }
    g.visual = num("look", 0.0) as u32;
    for (i, (roda, luz, _)) in RODAS.iter().enumerate() {
        if let Some(ParamValue::Vec2(v)) = e.param(roda).map(|p| &p.value) {
            g.rodas[i][0] = if v.x.is_finite() { v.x } else { 0.0 };
            g.rodas[i][1] = if v.y.is_finite() { v.y } else { 0.0 };
        }
        g.rodas[i][2] = num(luz, 0.0);
    }
    for (i, (p, _)) in CURVAS.iter().enumerate() {
        if let Some(ParamValue::Curve(c)) = e.param(p).map(|p| &p.value)
            && c.len() >= 2
        {
            g.curvas[i] = c.clone();
        }
    }
    let curva = |p: &str| match e.param(p).map(|p| &p.value) {
        Some(ParamValue::Curve(c)) => c.clone(),
        _ => Vec::new(),
    };
    let (hh, hs, hl) = (curva("hue_vs_hue"), curva("hue_vs_sat"), curva("hue_vs_luma"));
    for (i, (_, graus)) in FAIXAS.iter().enumerate() {
        let x = graus / 360.0;
        if let Some(y) = y_da_curva_matiz(&hh, x) {
            g.hsl[i][0] = ((y - 0.5) * 360.0) as f64;
        }
        if let Some(y) = y_da_curva_matiz(&hs, x) {
            g.hsl[i][1] = ((y * 2.0 - 1.0) * 100.0) as f64;
        }
        if let Some(y) = y_da_curva_matiz(&hl, x) {
            g.hsl[i][2] = ((y * 2.0 - 1.0) * 100.0) as f64;
        }
    }
    if let Some(ParamValue::Text(t)) = e.param("look_lut").map(|p| &p.value) {
        g.lut = t.clone();
    }
    g.lut_intensidade = num("look_intensity", 100.0).clamp(0.0, 100.0);
    // arredonda o que veio de f32 para comparar com o que a tela escreve
    for f in g.hsl.iter_mut().flatten() {
        *f = (*f * 100.0).round() / 100.0;
    }
    g
}

/// Uma curva de matiz com um ponto por faixa (vazia quando tudo é neutro: o motor pula).
fn curva_matiz(hsl: &[[f64; 3]; 8], k: usize) -> Value {
    if hsl.iter().all(|f| f[k].abs() < 1e-9) {
        return json!([]);
    }
    let pts: Vec<[f32; 2]> = FAIXAS
        .iter()
        .zip(hsl)
        .map(|((_, graus), f)| {
            let y = match k {
                0 => 0.5 + (f[0].clamp(-GIRO_MAX, GIRO_MAX) / 360.0) as f32,
                _ => (0.5 * (1.0 + f[k].clamp(-100.0, 100.0) / 100.0)) as f32,
            };
            [graus / 360.0, y]
        })
        .collect();
    json!(pts)
}

fn curva_json(c: &[[f32; 2]]) -> Value {
    let mut c: Vec<[f32; 2]> = c.iter().map(|p| [p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0)]).collect();
    c.sort_by(|a, b| a[0].total_cmp(&b[0]));
    json!(c)
}

/// Os parâmetros que mudam de `antes` para `nova`, já no formato do FilmCraft.
fn diferencas(antes: &Grade, nova: &Grade) -> Vec<(&'static str, Value)> {
    let mut v = Vec::new();
    for (i, b) in BASICO.iter().enumerate() {
        if antes.basico[i] != nova.basico[i] {
            v.push((b.0, json!(nova.basico[i].clamp(b.2, b.3))));
        }
    }
    if antes.visual != nova.visual {
        v.push(("look", json!(nova.visual.min(crate::propriedades_clipe::VISUAIS.len() as u32 - 1))));
    }
    for (i, (roda, luz, _)) in RODAS.iter().enumerate() {
        if antes.rodas[i][..2] != nova.rodas[i][..2] {
            let (x, y) = (nova.rodas[i][0], nova.rodas[i][1]);
            let r = (x * x + y * y).sqrt();
            let k = if r > 1.0 { 1.0 / r } else { 1.0 };
            v.push((*roda, json!([x * k, y * k])));
        }
        if antes.rodas[i][2] != nova.rodas[i][2] {
            v.push((*luz, json!(nova.rodas[i][2].clamp(-100.0, 100.0))));
        }
    }
    for (i, (p, _)) in CURVAS.iter().enumerate() {
        if antes.curvas[i] != nova.curvas[i] {
            v.push((*p, curva_json(&nova.curvas[i])));
        }
    }
    for (k, p) in ["hue_vs_hue", "hue_vs_sat", "hue_vs_luma"].into_iter().enumerate() {
        if antes.hsl.iter().zip(&nova.hsl).any(|(a, b)| a[k] != b[k]) {
            v.push((p, curva_matiz(&nova.hsl, k)));
        }
    }
    if antes.lut_intensidade != nova.lut_intensidade {
        v.push(("look_intensity", json!(nova.lut_intensidade.clamp(0.0, 100.0))));
    }
    v
}

/// Grava a correção (põe o Lumetri na primeira vez). Só o que mudou; `comeco` = primeiro passo de
/// um gesto (os seguintes se juntam a ele no desfazer). A LUT tem a sua função ([`carregar_lut`]).
pub fn escrever(s: &mut Session, clip: ClipId, nova: &Grade, comeco: bool) -> Result<(), String> {
    let tem = tem_lumetri(s, clip);
    let mudados = diferencas(&ler(s, clip), nova);
    if mudados.is_empty() {
        return Ok(());
    }
    let inicio = achar(s, clip).map(|c| c.start).unwrap_or_default();
    // um gesto = um passo: cada chamada vira um grupo "Cor"; os passos seguintes do mesmo gesto
    // descartam o seu "antes" (o do começo do gesto já está guardado)
    let juntar = !comeco && s.history.undo.last().is_some_and(|u| u.0 == PASSO);
    let n = s.history.undo.len();
    s.edit_group(PASSO, |s| {
        if !tem {
            s.execute("effects.apply", json!({"clips": [clip.0], "effect": "lumetri"}))?;
        }
        for (nome, v) in &mudados {
            s.execute("effects.setParam", json!({"clip": clip.0, "effect": "lumetri", "param": nome, "value": v, "time": inicio.0, "mask": null}))?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    if juntar && s.history.undo.len() > n {
        s.history.undo.truncate(n);
    }
    Ok(())
}

/// Nome do passo de cor no desfazer.
pub const PASSO: &str = "Cor";

/// Tira toda a correção do clipe.
pub fn zerar(s: &mut Session, clip: ClipId) -> Result<(), String> {
    crate::propriedades_clipe::zerar_cor(s, clip)
}

/// Carrega um .cube como LUT criativa do clipe (confere o arquivo antes). Um passo no desfazer.
pub fn carregar_lut(s: &mut Session, clip: ClipId, caminho: &std::path::Path) -> Result<(), String> {
    crate::lut::ler_arquivo(caminho).map_err(|e| format!("LUT inválida: {e}"))?;
    let c = caminho.to_string_lossy().to_string();
    s.edit_group("LUT", |s| s.execute("lumetri.setLook", json!({"clip": clip.0, "path": c})).map(|_| ())).map_err(|e| e.to_string())
}

pub fn tirar_lut(s: &mut Session, clip: ClipId) -> Result<(), String> {
    if ler(s, clip).lut.is_empty() {
        return Ok(());
    }
    s.execute("lumetri.setLook", json!({"clip": clip.0, "lut": ""})).map(|_| ()).map_err(|e| e.to_string())
}

/// Nome da LUT para a tela.
pub fn nome_lut(s: &Session, r: &str) -> String {
    if r.is_empty() {
        return "Nenhuma".into();
    }
    let n = filmcraft_engine::render::luts::label(Some(&s.project), r);
    if n.is_empty() { r.to_string() } else { n }
}

/// Antes/depois: liga ou desliga a correção de todos os clipes só para ver (não entra no desfazer
/// nem muda o que é salvo, desde que se volte com `false`). Devolve se mudou algo.
pub fn ver_sem_correcao(s: &mut Session, sem: bool) -> bool {
    let Some(id) = s.state.active_sequence else { return false };
    let Some(q) = std::sync::Arc::make_mut(&mut s.project).sequence_mut(id) else { return false };
    let mut mudou = false;
    for t in q.video_tracks.iter_mut() {
        for c in t.items.iter_mut() {
            for e in c.effects.iter_mut().filter(|e| e.effect == "lumetri") {
                if e.enabled == sem {
                    e.enabled = !sem;
                    mudou = true;
                }
            }
        }
    }
    mudou
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regua::tick;
    use filmcraft_time::Tick;

    fn demo() -> (Session, ClipId, Tick) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = crate::modelo::trilhas(&s.project, s.active_sequence().unwrap());
        let c = t.iter().find(|t| t.sigla == "V1").unwrap().clipes[0].clone();
        (s, c.id, Tick((c.inicio.0 + c.fim.0) / 2))
    }

    fn quadro(s: &mut Session, t: Tick) -> Vec<f32> {
        s.try_render_program_with_offline_at(0.1, t).unwrap().0.px
    }

    fn media(px: &[f32]) -> [f32; 3] {
        let n = (px.len() / 4) as f32;
        let mut m = [0.0f32; 3];
        for c in px.chunks(4) {
            for k in 0..3 {
                m[k] += c[k] / n;
            }
        }
        m
    }

    #[test]
    fn sem_lumetri_le_o_padrao() {
        let (s, c, _) = demo();
        assert_eq!(ler(&s, c), Grade::default());
    }

    #[test]
    fn basico_vai_e_volta_e_um_gesto_e_um_passo() {
        let (mut s, c, t) = demo();
        let antes = quadro(&mut s, t);
        let n = s.history.undo.len();
        let mut g = Grade::default();
        for (i, v) in [(2usize, -40.0), (2, -60.0), (2, -80.0)] {
            g.basico[i] = v;
            escrever(&mut s, c, &g, i == 2 && v == -40.0).unwrap();
        }
        assert_eq!(ler(&s, c).basico[2], -80.0);
        assert_eq!(s.history.undo.len(), n + 1, "pôr o efeito e arrastar = um passo");
        g.basico[3] = 50.0;
        g.basico[8] = 30.0;
        g.basico[7] = 20.0;
        escrever(&mut s, c, &g, true).unwrap();
        let l = ler(&s, c);
        assert_eq!((l.basico[3], l.basico[8], l.basico[7]), (50.0, 30.0, 20.0));
        assert_ne!(quadro(&mut s, t), antes);
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(ler(&s, c).basico[3], 0.0, "o segundo gesto sai inteiro");
        assert_eq!(ler(&s, c).basico[2], -80.0);
    }

    #[test]
    fn roda_de_realces_esquenta_a_imagem() {
        let (mut s, c, t) = demo();
        let antes = media(&quadro(&mut s, t));
        let mut g = Grade::default();
        // ângulo 0 = vermelho (ver wheel_rgb do FilmCraft)
        g.rodas[1] = [0.8, 0.0, 0.0];
        escrever(&mut s, c, &g, true).unwrap();
        assert_eq!(ler(&s, c).rodas[1][..2], [0.8, 0.0]);
        let depois = media(&quadro(&mut s, t));
        assert!(depois[0] - depois[2] > antes[0] - antes[2] + 0.01, "{antes:?} -> {depois:?}");
        // fora do círculo: o ponto volta para a borda
        g.rodas[0] = [3.0, 4.0, 10.0];
        escrever(&mut s, c, &g, true).unwrap();
        let r = ler(&s, c).rodas[0];
        assert!(((r[0] * r[0] + r[1] * r[1]).sqrt() - 1.0).abs() < 1e-6 && r[2] == 10.0);
    }

    #[test]
    fn curva_rgb_escurece() {
        let (mut s, c, t) = demo();
        let antes = media(&quadro(&mut s, t));
        let mut g = Grade::default();
        g.curvas[0] = vec![[0.0, 0.0], [0.5, 0.25], [1.0, 1.0]];
        escrever(&mut s, c, &g, true).unwrap();
        assert_eq!(ler(&s, c).curvas[0].len(), 3);
        let depois = media(&quadro(&mut s, t));
        assert!(depois.iter().sum::<f32>() < antes.iter().sum::<f32>() - 0.03, "{antes:?} -> {depois:?}");
        // curva só do azul
        g.curvas[3] = vec![[0.0, 0.0], [1.0, 0.3]];
        escrever(&mut s, c, &g, true).unwrap();
        let azul = media(&quadro(&mut s, t));
        assert!(azul[2] < depois[2] * 0.5 && (azul[0] - depois[0]).abs() < 1e-4, "{depois:?} -> {azul:?}");
    }

    #[test]
    fn hsl_por_faixa_le_o_que_gravou_e_muda_a_imagem() {
        let (mut s, c, t) = demo();
        let antes = quadro(&mut s, t);
        let mut g = Grade::default();
        for f in 0..8 {
            g.hsl[f] = [0.0, -100.0, 0.0];
        }
        g.hsl[3] = [15.0, -100.0, 20.0];
        escrever(&mut s, c, &g, true).unwrap();
        assert_eq!(ler(&s, c).hsl, g.hsl);
        let cinza = quadro(&mut s, t);
        let colorido = |px: &[f32]| px.chunks(4).filter(|c| (c[0] - c[1]).abs() > 0.04 || (c[1] - c[2]).abs() > 0.04).count();
        assert!(colorido(&cinza) < colorido(&antes) / 4, "{} -> {}", colorido(&antes), colorido(&cinza));
        // voltar tudo a zero esvazia as curvas (o motor pula)
        escrever(&mut s, c, &Grade::default(), true).unwrap();
        assert_eq!(ler(&s, c).hsl, [[0.0; 3]; 8]);
    }

    #[test]
    fn lut_carrega_muda_a_imagem_e_vai_na_exportacao() {
        let (mut s, c, t) = demo();
        let antes = media(&quadro(&mut s, t));
        // LUT 2³ que inverte as cores
        let mut txt = String::from("LUT_3D_SIZE 2\n");
        for b in 0..2 {
            for g in 0..2 {
                for r in 0..2 {
                    txt.push_str(&format!("{} {} {}\n", 1 - r, 1 - g, 1 - b));
                }
            }
        }
        let d = std::env::temp_dir().join(format!("oz-cor-lut-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let arq = d.join("inverte.cube");
        std::fs::write(&arq, txt).unwrap();
        let ruim = d.join("ruim.cube");
        std::fs::write(&ruim, "LUT_3D_SIZE 2\n0 0 0\n").unwrap();
        assert!(carregar_lut(&mut s, c, &ruim).unwrap_err().contains("LUT inválida"));
        let n = s.history.undo.len();
        carregar_lut(&mut s, c, &arq).unwrap();
        assert_eq!(s.history.undo.len(), n + 1, "carregar a LUT é um passo");
        let g = ler(&s, c);
        assert!(g.lut.starts_with("lib:"), "{}", g.lut);
        assert_eq!(nome_lut(&s, &g.lut), "inverte");
        // a LUT fica guardada no projeto (o arquivo salvo e a exportação levam junto)
        assert!(s.project.luts.iter().any(|l| l.name == "inverte"));
        let depois = media(&quadro(&mut s, t));
        assert!((depois[0] - antes[0]).abs() > 0.05, "{antes:?} -> {depois:?}");
        // intensidade 0 = sem efeito
        escrever(&mut s, c, &Grade { lut_intensidade: 0.0, ..g.clone() }, true).unwrap();
        let zero = media(&quadro(&mut s, t));
        assert!((zero[0] - antes[0]).abs() < 0.02, "{antes:?} -> {zero:?}");
        tirar_lut(&mut s, c).unwrap();
        assert!(ler(&s, c).lut.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn antes_e_depois_nao_entra_no_desfazer() {
        let (mut s, c, t) = demo();
        let original = quadro(&mut s, t);
        escrever(&mut s, c, &Grade { basico: { let mut b = Grade::default().basico; b[9] = 0.0; b }, ..Grade::default() }, true).unwrap();
        let corrigido = quadro(&mut s, t);
        let n = s.history.undo.len();
        assert!(ver_sem_correcao(&mut s, true));
        assert_eq!(quadro(&mut s, t), original, "sem a correção, o original");
        assert!(ver_sem_correcao(&mut s, false));
        assert_eq!(quadro(&mut s, t), corrigido);
        assert_eq!(s.history.undo.len(), n);
        assert!(!ver_sem_correcao(&mut s, false), "já estava ligado");
        let _ = tick(0.0);
    }

}

/// Cor automática: mede a imagem (pixels sRGB) e devolve quanto somar no Básico
/// (exposição, contraste, brancos, pretos, temperatura, matiz). Pensado para o quadro do visor.
pub fn ajuste_automatico(px: &[[u8; 3]]) -> [f64; 10] {
    let mut d = [0.0; 10];
    if px.is_empty() {
        return d;
    }
    let lin = |v: u8| v as f64 / 255.0;
    let mut lumas: Vec<f64> = px.iter().map(|p| 0.2126 * lin(p[0]) + 0.7152 * lin(p[1]) + 0.0722 * lin(p[2])).collect();
    lumas.sort_by(|a, b| a.total_cmp(b));
    let n = lumas.len();
    let pct = |p: f64| lumas[((n - 1) as f64 * p).round() as usize];
    let media = lumas.iter().sum::<f64>() / n as f64;
    let (lo, hi) = (pct(0.02), pct(0.98));
    // exposição: média perto de 0,45
    d[0] = ((0.45 / media.max(0.02)).log2() * 0.7).clamp(-2.0, 2.0);
    if d[0].abs() < 0.1 {
        d[0] = 0.0;
    }
    // contraste: imagem "lavada" ganha contraste
    let faixa = hi - lo;
    if faixa < 0.75 {
        d[1] = ((0.8 - faixa) * 70.0).clamp(0.0, 40.0);
    }
    // brancos e pretos: estica até perto das pontas
    if hi < 0.9 {
        d[4] = ((0.95 - hi) * 120.0).clamp(0.0, 50.0);
    }
    if lo > 0.06 {
        d[5] = (-(lo - 0.03) * 150.0).clamp(-50.0, 0.0);
    }
    // balanço de branco pelo "mundo cinza": a média das cores deve ser neutra
    let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
    for p in px {
        r += lin(p[0]);
        g += lin(p[1]);
        b += lin(p[2]);
    }
    let m = ((r + g + b) / 3.0).max(1e-6);
    // azulado (b > r) esquenta; avermelhado esfria
    d[6] = (((b - r) / m) * 60.0).clamp(-40.0, 40.0);
    // esverdeado puxa para o magenta
    d[7] = (((g - (r + b) / 2.0) / m) * 60.0).clamp(-40.0, 40.0);
    for k in [6, 7] {
        if d[k].abs() < 2.0 {
            d[k] = 0.0;
        }
    }
    d
}

#[cfg(test)]
mod testes_automatico {
    use super::*;

    #[test]
    fn escuro_sobe_exposicao_e_azulado_esquenta() {
        let escuro: Vec<[u8; 3]> = (0..1000).map(|i| [20 + (i % 30) as u8, 22 + (i % 30) as u8, 50 + (i % 30) as u8]).collect();
        let d = ajuste_automatico(&escuro);
        assert!(d[0] > 0.5, "sobe a exposição: {d:?}");
        assert!(d[6] > 5.0, "esquenta: {d:?}");
        let neutro: Vec<[u8; 3]> = (0..1000).map(|i| { let v = (i % 256) as u8; [v, v, v] }).collect();
        let d = ajuste_automatico(&neutro);
        assert_eq!((d[6], d[7]), (0.0, 0.0), "cinza não mexe no balanço");
    }
}
