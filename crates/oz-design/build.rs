//! Põe o ícone do OZ Design dentro do .exe (barra de tarefas, atalhos e o launcher do OZ Suite).

fn main() {
    println!("cargo:rerun-if-changed=assets/oz-design.rc");
    println!("cargo:rerun-if-changed=assets/oz-design.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/oz-design.rc", embed_resource::NONE).manifest_optional().expect("ícone do OZ Design");
    }
}
