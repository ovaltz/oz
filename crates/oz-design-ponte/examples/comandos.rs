//! Lista os comandos de um motor (id, rótulo, atalho, parâmetros), um por linha em JSON.
//! Uso: `cargo run -p oz-design-ponte --example comandos -- vetor > comandos-vetor.jsonl`
fn main() {
    let motor = std::env::args().nth(1).unwrap_or_else(|| "vetor".into());
    let lista = match motor.as_str() {
        "vetor" => serde_json::to_value(vectorcraft_engine::Session::new().commands()),
        "paginas" => serde_json::to_value(designcraft_engine::Session::new().commands()),
        "apresentacao" => serde_json::to_value(deckcraft_engine::Session::new().commands()),
        "telas" => Ok(figcraft_engine::cmd::all_commands().iter().map(|c| serde_json::json!({"id": c.id, "label": c.label, "params": c.params})).collect()),
        outro => panic!("motor desconhecido: {outro} (vetor, paginas, apresentacao, telas)"),
    }
    .unwrap();
    for c in lista.as_array().unwrap() {
        println!("{c}");
    }
}
