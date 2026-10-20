//! Demonstração da junção: abre a demo do FilmCraft, coloca a tarja animada da demo do
//! EffectCraft por cima (como clipe de motion) e exporta em H.264.
//!
//! Uso: `cargo run --release -p oz-ponte --example juncao -- <saida.mp4> [auto|off] [auto|off]`
//! O segundo argumento escolhe o encoder: `auto` usa o da placa de vídeo quando houver,
//! `off` usa o encoder próprio (só processador). O terceiro liga (`auto`) ou desliga (`off`)
//! a montagem das imagens pela placa de vídeo.

use std::time::Instant;

use effectcraft_engine::demo::demo_project;
use filmcraft_engine::Session;
use filmcraft_time::TICKS_PER_SECOND;
use serde_json::json;

fn main() {
    let mut args = std::env::args().skip(1);
    let saida = args.next().expect("uso: juncao <saida.mp4> [auto|off]");
    let hardware = args.next().unwrap_or_else(|| "auto".into());
    let gpu = args.next().unwrap_or_else(|| "auto".into());

    // liga decodificação e codificação pela placa de vídeo / Windows (NVENC, Media Foundation)
    println!("hardware: {:?}", filmcraft_platform::register());
    let mut s = Session::default();
    s.media.register_opener(oz_ponte::abridor);
    s.execute("file.openDemoProject", json!({})).expect("demo do FilmCraft");

    let p = demo_project();
    let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).map(|i| i.id).expect("tarja");
    let arquivo = std::env::temp_dir().join("oz-juncao-tarja.ozmotion");
    std::fs::write(&arquivo, oz_ponte::escrever_arquivo(&p, comp)).expect("gravar .ozmotion");

    let em = 3 * TICKS_PER_SECOND;
    let r = s.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": em})).expect("colocar motion");
    println!("motion na timeline: {r}");

    let inicio = Instant::now();
    let r = s
        .execute("file.exportMedia", json!({"path": saida, "format": "h264", "hardwareEncoding": hardware, "gpuRendering": gpu, "wait": true}))
        .expect("exportar");
    println!("exportado em {:.1} s (encoder: {hardware}, montagem pela placa: {gpu})", inicio.elapsed().as_secs_f64());
    println!("{r}");
}
