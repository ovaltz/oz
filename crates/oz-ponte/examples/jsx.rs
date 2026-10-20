//! Imprime o pacote para o After do texto padrão (para conferir o script gerado).
fn main() {
    let (p, comp) = oz_ponte::criar::motion_texto(1920, 1080, (30, 1), 3.0, "Seu texto");
    let pacote = oz_ponte::after::gerar(&p, comp);
    println!("{}", pacote.jsx);
    println!("---\n{}", oz_ponte::after::relatorio(&pacote, "Texto"));
}
