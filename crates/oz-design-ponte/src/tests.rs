//! Fase 0: a peça do Vetor entra nas três abas, atualiza junto e sai em PDF, `.pptx` e PNG.

use super::*;

const VERMELHO: &str = "#ff0000";
const AZUL: &str = "#0000ff";

/// Onde fica o centro da peça em cada saída (frações da imagem).
const CENTRO_PAGINA: (f64, f64) = (172.0 / 612.0, 172.0 / 792.0);
const CENTRO_SLIDE: (f64, f64) = (0.5, 0.5);
const CENTRO_TELA: (f64, f64) = (0.5, 0.5);

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join("oz-design-testes").join(nome);
    let _ = std::fs::remove_dir_all(&p);
    p
}

/// Círculo vermelho de 160 pt numa peça de 200 × 200, colocado nas três abas.
fn documento(nome: &str) -> (Documento, Value) {
    let mut d = Documento::novo(&pasta(nome), 200.0, 200.0).unwrap();
    let circulo = d.executar(Aba::Vetor, "shape.ellipse", json!({"x": 20, "y": 20, "width": 160, "height": 160})).unwrap()["id"].clone();
    d.executar(Aba::Vetor, "paint.setFill", json!({"color": VERMELHO, "ids": [circulo]})).unwrap();
    d.colocar_em_paginas(72.0, 72.0, 200.0).unwrap();
    d.colocar_na_apresentacao([380.0, 170.0, 200.0, 200.0]).unwrap();
    d.colocar_em_telas(95.0, 322.0).unwrap();
    (d, circulo)
}

fn eh_vermelho([r, g, b, a]: [u8; 4]) -> bool {
    r > 200 && g < 60 && b < 60 && a > 200
}

fn eh_azul([r, g, b, a]: [u8; 4]) -> bool {
    b > 200 && r < 60 && g < 60 && a > 200
}

/// As cores no centro da peça: Vetor, Páginas, slide e tela.
fn cores(d: &mut Documento) -> [[u8; 4]; 4] {
    let vetor = Imagem::de_png(&d.png_vetor().unwrap()).unwrap();
    let pagina = Imagem::de_png(&d.png_paginas(792).unwrap()).unwrap();
    let slide = Imagem::de_png(&d.png_slide().unwrap()).unwrap();
    let tela = Imagem::de_png(&d.png_tela().unwrap()).unwrap();
    [
        vetor.cor(0.5, 0.5),
        pagina.cor(CENTRO_PAGINA.0, CENTRO_PAGINA.1),
        slide.cor(CENTRO_SLIDE.0, CENTRO_SLIDE.1),
        tela.cor(CENTRO_TELA.0, CENTRO_TELA.1),
    ]
}

#[test]
fn peca_do_vetor_aparece_nas_tres_abas() {
    let (mut d, _) = documento("aparece");
    for (aba, cor) in ["Vetor", "Páginas", "Apresentação", "Telas"].iter().zip(cores(&mut d)) {
        assert!(eh_vermelho(cor), "{aba}: esperava vermelho no centro da peça, veio {cor:?}");
    }
    // Fora da peça continua o fundo (não é a peça esticada na página inteira).
    let pagina = Imagem::de_png(&d.png_paginas(792).unwrap()).unwrap();
    assert!(!eh_vermelho(pagina.cor(0.9, 0.9)), "Páginas: canto da página não devia ser vermelho");
    let slide = Imagem::de_png(&d.png_slide().unwrap()).unwrap();
    assert!(!eh_vermelho(slide.cor(0.1, 0.1)), "Apresentação: canto do slide não devia ser vermelho");
    let tela = Imagem::de_png(&d.png_tela().unwrap()).unwrap();
    assert_eq!((tela.largura, tela.altura), (390, 844));
    assert!(!eh_vermelho(tela.cor(0.5, 0.05)), "Telas: topo da tela não devia ser vermelho");
}

#[test]
fn mudar_no_vetor_atualiza_as_tres_abas() {
    let (mut d, circulo) = documento("atualiza");
    d.executar(Aba::Vetor, "paint.setFill", json!({"color": AZUL, "ids": [circulo]})).unwrap();
    assert_eq!(d.atualizar().unwrap(), 3);
    for (aba, cor) in ["Vetor", "Páginas", "Apresentação", "Telas"].iter().zip(cores(&mut d)) {
        assert!(eh_azul(cor), "{aba}: esperava azul depois de atualizar, veio {cor:?}");
    }
    // Atualizar de novo não duplica nada nas Telas (a peça velha sai).
    d.atualizar().unwrap();
    let tela = d.executar(Aba::Telas, "file.export", json!({"format": "svg", "ids": [d.tela.clone()]})).unwrap();
    let svg = String::from_utf8(de_b64(&tela, "data").unwrap()).unwrap();
    assert_eq!(svg.matches("#0000FF").count() + svg.matches("#0000ff").count() + svg.matches("rgb(0,0,255)").count(), 1, "{svg}");
}

#[test]
fn exporta_pdf_pptx_e_png() {
    let (mut d, _) = documento("exporta");
    let pdf = d.pdf_paginas().unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    assert_eq!(designcraft_render::pdf_page_count(&pdf), Some(1));
    let pptx = d.pptx().unwrap();
    assert!(pptx.starts_with(b"PK"), "pptx é um zip");
    let png = d.png_slide().unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert!(d.pdf_tela().unwrap().starts_with(b"%PDF"));
    // O .pptx reabre no próprio motor de apresentação com o slide e a imagem.
    let mut k = deckcraft_engine::Session::new();
    let caminho = pasta("exporta-reabre").join("deck.pptx");
    std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
    std::fs::write(&caminho, &pptx).unwrap();
    k.execute("file.open", &json!({"path": texto(&caminho)})).unwrap();
    let info = k.execute("file.info", &json!({})).unwrap();
    assert_eq!(info["slides"], 1, "{info}");
}

#[test]
fn peca_continua_vetor_nas_exportacoes() {
    let (mut d, _) = documento("vetor");
    // Páginas: o PDF desenha a peça com curvas, sem nenhuma imagem dentro.
    let pdf = d.pdf_paginas().unwrap();
    assert_eq!(String::from_utf8_lossy(&pdf).matches("/Subtype/Image").count(), 0);
    // Apresentação: o .pptx leva a peça em EMF (vetor) e só ela; o PNG provisório não fica.
    let pptx = d.pptx().unwrap();
    let t = String::from_utf8_lossy(&pptx);
    assert!(t.contains("ppt/media/image1.emf"), "pptx sem o EMF");
    assert!(!t.contains(".png"), "pptx ficou com o PNG provisório");
    // Telas: a peça vira camadas de vetor editáveis, não imagem.
    let tela = d.tela.clone();
    let svg = String::from_utf8(
        de_b64(&d.executar(Aba::Telas, "file.export", json!({"format": "svg", "ids": [tela]})).unwrap(), "data").unwrap(),
    )
    .unwrap();
    assert!(svg.contains("<path") && !svg.contains("<image"), "{svg}");
}
