//! Fase 0 do OZ Design por linha de comando: desenha uma peça no Vetor, coloca nas três abas,
//! exporta, muda a cor, atualiza e exporta de novo. Mostra os tempos de cada passo.
//!
//! Uso: `oz-design-juncao [pasta de saída]` (padrão: `oz-design-juncao-saida`).

use std::path::Path;
use std::time::Instant;

use oz_design_ponte::{Aba, Documento, Resultado};
use serde_json::json;

fn medir<T>(nome: &str, f: impl FnOnce() -> Resultado<T>) -> Resultado<T> {
    let t = Instant::now();
    let r = f()?;
    println!("{nome:<40} {:>8.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    Ok(r)
}

fn exportar(d: &mut Documento, pasta: &Path) -> Resultado<()> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let gravar = |nome: &str, bytes: Vec<u8>| std::fs::write(pasta.join(nome), bytes).map_err(|e| e.to_string());
    gravar("peca.png", medir("  Vetor → PNG", || d.png_vetor())?)?;
    std::fs::copy(d.arquivo_peca(), pasta.join("peca.svg")).map_err(|e| e.to_string())?;
    gravar("paginas.pdf", medir("  Páginas → PDF", || d.pdf_paginas())?)?;
    gravar("pagina.png", medir("  Páginas → PNG", || d.png_paginas(1584))?)?;
    gravar("apresentacao.pptx", medir("  Apresentação → .pptx", || d.pptx())?)?;
    gravar("slide.png", medir("  Apresentação → PNG", || d.png_slide())?)?;
    gravar("tela.png", medir("  Telas → PNG", || d.png_tela())?)?;
    gravar("tela.pdf", medir("  Telas → PDF", || d.pdf_tela())?)?;
    Ok(())
}

fn memoria_pico() -> Option<String> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines().find(|l| l.starts_with("VmHWM")).map(|l| l.split_whitespace().skip(1).collect::<Vec<_>>().join(" "))
}

fn main() -> Result<(), String> {
    let saida = std::env::args().nth(1).unwrap_or_else(|| "oz-design-juncao-saida".into());
    let saida = Path::new(&saida);
    let total = Instant::now();

    let mut d = medir("Abrir os quatro motores", || Documento::novo(&saida.join("pecas"), 200.0, 200.0))?;
    let circulo = medir("Vetor: desenhar a peça", || {
        let c = d.executar(Aba::Vetor, "shape.ellipse", json!({"x": 20, "y": 20, "width": 160, "height": 160}))?["id"].clone();
        d.executar(Aba::Vetor, "paint.setFill", json!({"color": "#ff3b30", "ids": [c]}))?;
        let e = d.executar(Aba::Vetor, "shape.star", json!({"cx": 100, "cy": 100, "radius1": 50, "radius2": 22}))?["id"].clone();
        d.executar(Aba::Vetor, "paint.setFill", json!({"color": "#ffffff", "ids": [e]}))?;
        Ok(c)
    })?;
    medir("Colocar em Páginas (vinculado)", || d.colocar_em_paginas(72.0, 72.0, 200.0))?;
    medir("Colocar na Apresentação (EMF)", || d.colocar_na_apresentacao([380.0, 170.0, 200.0, 200.0]))?;
    medir("Colocar em Telas (vetor)", || d.colocar_em_telas(95.0, 322.0))?;
    println!("Exportar (antes):");
    exportar(&mut d, &saida.join("1-antes"))?;

    d.executar(Aba::Vetor, "paint.setFill", json!({"color": "#0a84ff", "ids": [circulo]}))?;
    let n = medir("Mudar a cor no Vetor e atualizar", || d.atualizar())?;
    println!("  {n} lugares atualizados");
    println!("Exportar (depois):");
    exportar(&mut d, &saida.join("2-depois"))?;

    println!("Total: {:.2} s", total.elapsed().as_secs_f64());
    if let Some(m) = memoria_pico() {
        println!("Memória (pico): {m}");
    }
    println!("Arquivos em {}", saida.display());
    Ok(())
}
