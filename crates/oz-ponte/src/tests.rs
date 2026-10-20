//! Testes da ponte. O último (`motion_aparece_por_cima_do_video_na_timeline`) é o teste de
//! junção da Fase 1: um motion do EffectCraft colocado na timeline do FilmCraft aparece por
//! cima do vídeo, com transparência, e o vídeo continua visível onde o motion é vazio.

use super::*;
use effectcraft_engine::demo::demo_project;
use filmcraft_time::TICKS_PER_SECOND;

/// A composição "Lower Third" da demo do EffectCraft: uma tarja animada com fundo transparente.
fn tarja() -> (EcProject, EcItemId) {
    let p = demo_project();
    let id = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).map(|i| i.id).expect("a demo tem a tarja");
    (p, id)
}

fn segundos(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64) as i64)
}

#[test]
fn conversao_de_cor_mantem_transparente_e_branco() {
    assert_eq!(para_linear_premultiplicado([0.0, 0.0, 0.0, 0.0]), [0.0; 4]);
    assert_eq!(para_linear_premultiplicado([1.0, 1.0, 1.0, 1.0]), [1.0; 4]);
    // cinza médio do sRGB (0,5) vale cerca de 0,214 em luz linear
    let [r, _, _, a] = para_linear_premultiplicado([0.5, 0.5, 0.5, 1.0]);
    assert!((r - 0.214).abs() < 0.002, "{r}");
    assert_eq!(a, 1.0);
    // meio transparente: a cor é convertida sem a pré-multiplicação e multiplicada de novo
    let [r, _, _, a] = para_linear_premultiplicado([0.25, 0.25, 0.25, 0.5]);
    assert!((r - 0.107).abs() < 0.002, "{r}");
    assert_eq!(a, 0.5);
}

#[test]
fn arquivo_ozmotion_vai_e_volta() {
    let (p, comp) = tarja();
    let texto = escrever_arquivo(&p, comp);
    let (p2, comp2) = ler_arquivo(texto.as_bytes()).unwrap();
    assert_eq!(comp2, comp);
    let (a, b) = (p.comp(comp).unwrap(), p2.comp(comp2).unwrap());
    assert_eq!((a.width, a.height, a.duration), (b.width, b.height, b.duration));
    assert_eq!(a.layers.len(), b.layers.len());
}

#[test]
fn arquivo_invalido_da_erro_claro() {
    assert!(ler_arquivo(b"isso nao e json").is_err());
    assert!(ler_arquivo(br#"{"comp": 1, "projeto": {}}"#).is_err());
    assert!(ler_arquivo(br#"{"ozMotion": 99, "comp": 1, "projeto": {}}"#).unwrap_err().to_string().contains("mais nova"));
    let (p, _) = tarja();
    let sem_comp = escrever_arquivo(&p, EcItemId(999_999));
    assert!(ler_arquivo(sem_comp.as_bytes()).unwrap_err().to_string().contains("não existe"));
}

#[test]
fn abridor_so_responde_a_ozmotion() {
    let (p, comp) = tarja();
    let bytes: Arc<[u8]> = escrever_arquivo(&p, comp).into_bytes().into();
    assert!(abridor("video.mp4", bytes.clone()).is_none());
    let fonte = abridor("tarja.OZMOTION", bytes).expect("é motion").expect("abre");
    let info = fonte.info();
    let v = info.video.as_ref().unwrap();
    assert!(v.has_alpha);
    assert_eq!((v.width, v.height), (1920, 1080));
    assert_eq!(info.duration.0, p.comp(comp).unwrap().duration.0);
}

#[test]
fn quadro_do_motion_tem_partes_transparentes_e_partes_visiveis() {
    let (p, comp) = tarja();
    let f = FonteMotion::new("tarja", Arc::new(p), comp).unwrap().quadro(segundos(2.0), 0.25);
    let filmcraft_frame::PixelData::RgbaF32(px) = &f.data else { panic!("formato inesperado") };
    let alfas: Vec<f32> = px.chunks_exact(4).map(|c| c[3]).collect();
    let vazios = alfas.iter().filter(|a| **a == 0.0).count();
    let cheios = alfas.iter().filter(|a| **a > 0.99).count();
    assert!(vazios > alfas.len() / 2, "a tarja deve deixar a maior parte do quadro transparente ({vazios}/{})", alfas.len());
    assert!(cheios > 100, "a tarja deve estar visível aos 2 s ({cheios} pixels opacos)");
}

#[test]
fn motion_aparece_por_cima_do_video_na_timeline() {
    use filmcraft_engine::Session;
    use serde_json::json;

    let mut s = Session::default();
    s.media.register_opener(abridor);
    s.execute("file.openDemoProject", json!({})).unwrap();

    let t = segundos(2.0);
    let antes = s.try_render_program_with_offline_at(0.25, t).unwrap().0;

    let (p, comp) = tarja();
    let pasta = std::env::temp_dir().join(format!("oz-ponte-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = pasta.join("tarja.ozmotion");
    std::fs::write(&arquivo, escrever_arquivo(&p, comp)).unwrap();

    let r = s.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": 0})).unwrap();
    assert!(r["clip"].as_u64().is_some(), "o motion virou clipe: {r}");

    let depois = s.try_render_program_with_offline_at(0.25, t).unwrap().0;
    assert_eq!((antes.w, antes.h), (depois.w, depois.h));

    let iguais = antes.px.chunks_exact(4).zip(depois.px.chunks_exact(4)).filter(|(a, b)| a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-4)).count();
    let total = antes.w * antes.h;
    // Onde a tarja é transparente o vídeo continua igual; onde ela aparece, muda.
    assert!(iguais > total / 2, "o vídeo deve continuar visível fora da tarja ({iguais}/{total} pixels iguais)");
    assert!(iguais < total, "a tarja deve aparecer por cima do vídeo");

    let _ = std::fs::remove_dir_all(&pasta);
}
