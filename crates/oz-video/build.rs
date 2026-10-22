//! Põe o ícone do OZ Vídeo dentro do .exe (barra de tarefas, atalhos e o launcher do OZ Suite).

fn main() {
    println!("cargo:rerun-if-changed=assets/oz-video.rc");
    println!("cargo:rerun-if-changed=assets/oz-video.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/oz-video.rc", embed_resource::NONE).manifest_optional().expect("ícone do OZ Vídeo");
    }
}
