//! Pack embutido "OZ Motion": os presets da seção 8 de `docs/estudos/repertorio-motion.md`,
//! montados com o motor (camadas, keyframes com curva de Bézier, recorte, efeitos e pai). Full HD,
//! 30 fps. Tudo fica editável no painel: texto, cor, fonte, keyframes e curvas.
//!
//! Tempos em quadros (30 fps) e posições em pixels do Full HD. Textos: `y` é a linha de base.

use effectcraft_project::keyframe::{Ease, Interp, Keyframe, Value};
use effectcraft_project::{ItemId as EcItemId, Project as EcProject, Property};
use effectcraft_time::{TICKS_PER_SECOND, Tick};
use oz_ponte::criar::{self, Alinhamento, Sombra};
use oz_ponte::curva::Curva;
use oz_ponte::formas::{self, TipoForma};
use oz_ponte::animador_texto::{self, Efeito as EfeitoParte, Partes, Unidade};
use oz_ponte::mola::Mola;
use oz_ponte::{camadas, efeitos};

pub const NOME_PACK: &str = "OZ Motion";
/// Pack embutido de looks (camadas de ajuste para pôr por cima do vídeo).
pub const NOME_PACK_LOOKS: &str = "OZ Looks";
const FPS: f64 = 30.0;
const W: f64 = 1920.0;
const H: f64 = 1080.0;

// Curvas do repertório (seção 3).
const CHEGADA: Curva = Curva { x1: 0.2, y1: 0.0, x2: 0.0, y2: 1.0 };
const CHEGADA_FORTE: Curva = Curva { x1: 0.05, y1: 0.7, x2: 0.1, y2: 1.0 };
const SAIDA: Curva = Curva { x1: 0.3, y1: 0.0, x2: 1.0, y2: 1.0 };
const SUAVE: Curva = Curva { x1: 0.4, y1: 0.0, x2: 0.2, y2: 1.0 };
const EXPO_SAIDA: Curva = Curva { x1: 0.16, y1: 1.0, x2: 0.3, y2: 1.0 };
const EXPO_ENTRA_SAI: Curva = Curva { x1: 0.87, y1: 0.0, x2: 0.13, y2: 1.0 };
const GAVETA: Curva = Curva { x1: 0.32, y1: 0.72, x2: 0.0, y2: 1.0 };
const SENO: Curva = Curva { x1: 0.37, y1: 0.0, x2: 0.63, y2: 1.0 };
const LINEAR: Curva = Curva::LINEAR;

// Cores neutras + um acento (âmbar); o usuário troca no nível rápido.
const BRANCO: [f32; 4] = [0.97, 0.97, 0.97, 1.0];
const PRETO: [f32; 4] = [0.06, 0.06, 0.07, 1.0];
const CINZA: [f32; 4] = [0.72, 0.72, 0.74, 1.0];
const ACENTO: [f32; 4] = [0.96, 0.65, 0.14, 1.0];

/// Valor de uma chave: ponto (posição, escala, âncora) ou número (rotação, opacidade, efeito).
#[derive(Clone, Copy)]
enum V {
    P(f64, f64),
    S(f64),
}

fn tick(q: f64) -> Tick {
    Tick((q / FPS * TICKS_PER_SECOND as f64).round() as i64)
}

/// O valor `v` no mesmo formato do que a propriedade já guarda.
fn valor(atual: &Value, v: V) -> Value {
    match (atual, v) {
        (Value::Vec3([_, _, z]), V::P(a, b)) => Value::Vec3([a, b, *z]),
        (Value::Vec2(_), V::P(a, b)) => Value::Vec2([a, b]),
        (_, V::S(a)) => Value::Scalar(a),
        (_, V::P(a, b)) => Value::Vec3([a, b, 0.0]),
    }
}

/// Keyframes com a curva de Bézier de cada trecho (como `cubic-bezier`). `curvas[j]` vale entre a
/// chave j e a j+1 (se faltar, repete a última).
fn por_chaves(pr: &mut Property, chaves: &[(f64, V)], curvas: &[Curva]) {
    let vals: Vec<Value> = chaves.iter().map(|(_, v)| valor(&pr.value, *v)).collect();
    let n_dim = if pr.spatial { 1 } else { vals[0].components().len().max(1) };
    let mut ks: Vec<Keyframe> = chaves
        .iter()
        .zip(&vals)
        .map(|((q, _), v)| {
            let mut k = Keyframe::new(tick(*q), v.clone());
            k.in_interp = Interp::Bezier;
            k.out_interp = Interp::Bezier;
            k.in_ease = vec![Ease { speed: 0.0, influence: 1.0 / 3.0 }; n_dim];
            k.out_ease = vec![Ease { speed: 0.0, influence: 1.0 / 3.0 }; n_dim];
            k.auto_bezier = false;
            // caminho reto entre as chaves (a tangente automática faz laço quando o valor se repete)
            k.spatial_auto = false;
            k
        })
        .collect();
    for j in 0..ks.len().saturating_sub(1) {
        let c = curvas.get(j).or(curvas.last()).copied().unwrap_or(SUAVE);
        let dur = (chaves[j + 1].0 - chaves[j].0).max(0.01) / FPS;
        let (ca, cb) = (vals[j].components(), vals[j + 1].components());
        let ds: Vec<f64> = if pr.spatial {
            vec![ca.iter().zip(&cb).map(|(x, y)| (y - x) * (y - x)).sum::<f64>().sqrt()]
        } else {
            ca.iter().zip(&cb).map(|(x, y)| (y - x).abs()).collect()
        };
        let (inf_s, inf_e) = (c.x1.clamp(0.01, 1.0), (1.0 - c.x2).clamp(0.01, 1.0));
        ks[j].out_ease = ds.iter().map(|d| Ease { speed: (c.y1 / inf_s) * d / dur, influence: inf_s }).collect();
        ks[j + 1].in_ease = ds.iter().map(|d| Ease { speed: ((1.0 - c.y2) / inf_e) * d / dur, influence: inf_e }).collect();
    }
    pr.keys = ks;
}

fn caminho(prop: &str) -> &str {
    match prop {
        "pos" => "transform/position",
        "esc" => "transform/scale",
        "rot" => "transform/rotation",
        "opac" => "transform/opacity",
        outro => outro,
    }
}

/// Um motion em montagem. As camadas são achadas pelo nome (único dentro do preset).
struct Mo {
    p: EcProject,
    comp: EcItemId,
    /// Total em quadros.
    q: f64,
}

impl Mo {
    fn novo(quadros: f64) -> Mo {
        let (p, comp) = formas::motion_forma(1920, 1080, (30, 1), quadros / FPS, TipoForma::Retangulo);
        Mo { p, comp, q: quadros }
    }

    fn i(&self, nome: &str) -> usize {
        self.p.comp(self.comp).and_then(|c| c.layers.iter().position(|l| l.name == nome)).unwrap_or_else(|| panic!("camada {nome}"))
    }

    fn prop(&mut self, nome: &str, caminho: &str) -> &mut Property {
        let i = self.i(nome);
        self.p.comp_mut(self.comp).unwrap().layers[i].props.prop_mut(caminho).unwrap_or_else(|| panic!("{nome}: {caminho}"))
    }

    /// Tira a animação padrão da camada nova (que está no topo) e põe no lugar.
    fn preparar(&mut self, nome: &str, x: f64, y: f64) {
        criar::renomear_camada(&mut self.p, self.comp, 0, nome);
        for (cam, v) in [("transform/position", V::P(x, y)), ("transform/scale", V::P(100.0, 100.0)), ("transform/rotation", V::S(0.0)), ("transform/opacity", V::S(100.0))] {
            let pr = self.prop(nome, cam);
            pr.keys.clear();
            pr.value = valor(&pr.value, v);
        }
    }

    fn forma(&mut self, nome: &str, tipo: TipoForma, tam: [f64; 2], raio: f64, cor: [f32; 4], x: f64, y: f64) {
        formas::adicionar_forma(&mut self.p, self.comp, tipo).unwrap();
        let mut f = formas::ler_forma(&self.p, self.comp, 0).unwrap();
        (f.largura, f.altura, f.arredondamento, f.cor) = (tam[0], tam[1], raio, cor);
        formas::escrever_forma(&mut self.p, self.comp, 0, &f);
        self.preparar(nome, x, y);
    }

    fn ret(&mut self, nome: &str, tam: [f64; 2], raio: f64, cor: [f32; 4], x: f64, y: f64) {
        self.forma(nome, TipoForma::Retangulo, tam, raio, cor, x, y);
    }

    /// Desenho fechado (pontos em volta da origem da camada), posto em `x, y`.
    fn desenho(&mut self, nome: &str, pontos: &[[f64; 2]], cor: [f32; 4], x: f64, y: f64) {
        formas::adicionar_desenho(&mut self.p, self.comp, pontos, true).unwrap();
        if let Some(mut f) = formas::ler_forma(&self.p, self.comp, 0) {
            f.cor = cor;
            formas::escrever_forma(&mut self.p, self.comp, 0, &f);
        }
        self.preparar(nome, x, y);
    }

    #[allow(clippy::too_many_arguments)]
    fn texto(&mut self, nome: &str, txt: &str, tam: f64, cor: [f32; 4], estilo: &str, al: Alinhamento, x: f64, y: f64) {
        criar::adicionar_texto(&mut self.p, self.comp, txt).unwrap();
        let mut t = criar::Texto::simples(txt, tam, cor);
        t.estilo = estilo.into();
        t.alinhamento = al;
        criar::escrever_texto(&mut self.p, self.comp, 0, &t);
        self.preparar(nome, x, y);
    }

    fn mudar_texto(&mut self, nome: &str, f: impl FnOnce(&mut criar::Texto)) {
        let i = self.i(nome);
        let mut t = criar::ler_texto(&self.p, self.comp, i).unwrap();
        f(&mut t);
        criar::escrever_texto(&mut self.p, self.comp, i, &t);
    }

    fn sombra(&mut self, nome: &str, s: Sombra) {
        let i = self.i(nome);
        criar::escrever_sombra(&mut self.p, self.comp, i, Some(s));
    }

    fn nulo(&mut self, nome: &str, x: f64, y: f64) {
        camadas::adicionar_nulo(&mut self.p, self.comp).unwrap();
        self.preparar(nome, x, y);
        let pr = self.prop(nome, "transform/anchor");
        pr.value = valor(&pr.value, V::P(0.0, 0.0));
    }

    /// Âncora da forma (em relação ao centro dela) mantendo o lugar na tela: para crescer de um lado.
    fn ancora(&mut self, nome: &str, ax: f64, ay: f64) {
        let pr = self.prop(nome, "transform/anchor");
        pr.value = valor(&pr.value, V::P(ax, ay));
        let pr = self.prop(nome, "transform/position");
        if let Value::Vec3([x, y, _]) | Value::Vec2([x, y]) = pr.value.clone() {
            pr.value = valor(&pr.value, V::P(x + ax, y + ay));
        }
    }

    /// Posição de repouso da camada (para escrever keyframes relativos).
    fn pos(&mut self, nome: &str) -> (f64, f64) {
        match self.prop(nome, "transform/position").value.clone() {
            Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => (x, y),
            _ => (0.0, 0.0),
        }
    }

    fn fixo(&mut self, nome: &str, prop: &str, v: V) {
        let cam = caminho(prop);
        let pr = self.prop(nome, cam);
        pr.keys.clear();
        pr.value = valor(&pr.value, v);
    }

    fn anim(&mut self, nome: &str, prop: &str, chaves: &[(f64, V)], curvas: &[Curva]) {
        let cam = caminho(prop);
        por_chaves(self.prop(nome, cam), chaves, curvas);
    }

    /// Mola de verdade no trecho que começa no keyframe em `de` (quadros): passa do destino e
    /// assenta exatamente no keyframe seguinte.
    fn mola(&mut self, nome: &str, prop: &str, de: f64, mola: Mola) {
        let cam = caminho(prop);
        let q = TICKS_PER_SECOND / 30;
        let ok = oz_ponte::mola::no_trecho(self.prop(nome, cam), tick(de), q, mola);
        assert!(ok, "mola em {nome}/{prop}");
    }

    /// Animador por parte (letra/palavra/linha) começando no quadro `de`.
    fn por_parte(&mut self, nome: &str, de: f64, cfg: &animador_texto::Config) -> f64 {
        let i = self.i(nome);
        animador_texto::aplicar(&mut self.p, self.comp, i, tick(de), cfg).expect("animador por parte")
    }

    /// Efeito novo na camada; devolve o uid.
    fn efeito(&mut self, nome: &str, id: &str) -> u64 {
        let i = self.i(nome);
        efeitos::adicionar(&mut self.p, self.comp, i, id).unwrap_or_else(|| panic!("efeito {id}"))
    }

    fn param(&mut self, nome: &str, uid: u64, param: &str) -> &mut Property {
        fn achar<'a>(g: &'a mut effectcraft_project::PropGroup, m: &str) -> Option<&'a mut Property> {
            for c in g.children.iter_mut() {
                match c {
                    effectcraft_project::Node::Prop(p) if p.match_id == m => return Some(p),
                    effectcraft_project::Node::Group(sub) => {
                        if let Some(p) = achar(sub, m) {
                            return Some(p);
                        }
                    }
                    _ => {}
                }
            }
            None
        }
        let i = self.i(nome);
        let l = &mut self.p.comp_mut(self.comp).unwrap().layers[i];
        l.props.sub_mut("effects").and_then(|fx| fx.find_group_mut(uid)).and_then(|g| achar(g, param)).unwrap_or_else(|| panic!("{nome}: {param}"))
    }

    fn param_fixo(&mut self, nome: &str, uid: u64, param: &str, v: V) {
        let pr = self.param(nome, uid, param);
        pr.value = valor(&pr.value, v);
        pr.keys.clear();
    }

    fn param_anim(&mut self, nome: &str, uid: u64, param: &str, chaves: &[(f64, V)], curvas: &[Curva]) {
        por_chaves(self.param(nome, uid, param), chaves, curvas);
    }

    fn config(&mut self, nome: &str, f: impl FnOnce(&mut camadas::Config, &Mo)) {
        let i = self.i(nome);
        let mut cfg = camadas::ler(&self.p, self.comp, i).unwrap();
        f(&mut cfg, self);
        camadas::escrever(&mut self.p, self.comp, i, &cfg);
    }

    /// `alvo` só aparece dentro de `recorte` (track matte pela transparência); o recorte some.
    fn recorte(&mut self, alvo: &str, recorte: &str) {
        let k = self.i(recorte);
        self.config(alvo, |c, _| c.recorte = Some((k, camadas::RECORTES[0].0)));
        self.config(recorte, |c, _| c.visivel = false);
    }

    fn modo(&mut self, nome: &str, modo: &str) {
        let m = camadas::MODOS.iter().find(|(_, n)| *n == modo).unwrap().0;
        self.config(nome, |c, _| c.modo = m);
    }

    fn desfoque_movimento(&mut self, nome: &str) {
        self.config(nome, |c, _| c.desfoque_movimento = true);
        if let Some(c) = self.p.comp_mut(self.comp) {
            c.enable_motion_blur = true;
        }
    }

    fn pai(&mut self, filho: &str, pai: &str) {
        let k = self.i(pai);
        self.config(filho, |c, _| c.pai = Some(k));
    }

    /// Cópia de uma camada (para servir de recorte), com outro nome, logo acima dela.
    fn copia(&mut self, nome: &str, novo: &str) {
        let i = self.i(nome);
        let k = camadas::duplicar(&mut self.p, self.comp, i).unwrap();
        criar::renomear_camada(&mut self.p, self.comp, k, novo);
    }

    fn fim(mut self) -> String {
        // a forma que o motion já trazia é a de baixo de todas
        let n = self.p.comp(self.comp).map_or(0, |c| c.layers.len());
        criar::apagar_camada(&mut self.p, self.comp, n - 1);
        camadas::limpar_referencias(&mut self.p, self.comp);
        oz_ponte::escrever_arquivo(&self.p, self.comp)
    }
}

/// Base do texto centralizado verticalmente em `cy` (a letra apoia na linha de base).
fn base(cy: f64, tam: f64) -> f64 {
    cy + tam * 0.35
}

const SOMBRA_TITULO: Sombra = Sombra { cor: [0.0, 0.0, 0.0, 1.0], opacidade: 45.0, direcao: 135.0, distancia: 3.0, suavidade: 12.0 };

/// 1. Título que sobe firme e sai subindo.
fn linha_firme() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let (cx, y) = (W / 2.0, base(H / 2.0, 110.0));
    m.texto("Título", "Seu título aqui", 110.0, BRANCO, "Bold", Alinhamento::Centro, cx, y);
    m.sombra("Título", SOMBRA_TITULO);
    m.anim("Título", "pos", &[(0.0, V::P(cx, y + 40.0)), (15.0, V::P(cx, y)), (f - 10.0, V::P(cx, y)), (f, V::P(cx, y - 20.0))], &[CHEGADA, LINEAR, SAIDA]);
    m.anim("Título", "opac", &[(0.0, V::S(0.0)), (12.0, V::S(100.0)), (f - 10.0, V::S(100.0)), (f, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    m.fim()
}

/// 2. Título cinematográfico: a nitidez chega devagar.
fn foco_lento() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let (cx, y) = (W / 2.0, base(H / 2.0, 120.0));
    m.texto("Título", "Seu título aqui", 120.0, BRANCO, "Medium", Alinhamento::Centro, cx, y);
    m.mudar_texto("Título", |t| t.espacamento = 40.0);
    m.sombra("Título", SOMBRA_TITULO);
    m.anim("Título", "esc", &[(0.0, V::P(108.0, 108.0)), (30.0, V::P(100.0, 100.0))], &[SUAVE]);
    m.anim("Título", "opac", &[(0.0, V::S(0.0)), (24.0, V::S(100.0)), (f - 18.0, V::S(100.0)), (f, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    let fx = m.efeito("Título", "ec.blur.gaussian");
    m.param_anim("Título", fx, "blurriness", &[(0.0, V::S(30.0)), (30.0, V::S(0.0)), (f - 18.0, V::S(0.0)), (f, V::S(15.0))], &[SUAVE, LINEAR, SAIDA]);
    m.fim()
}

/// 3b. Título de 3 linhas: cada linha sobe de dentro do próprio recorte, 3 q depois da anterior.
fn degraus() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let tam = 96.0;
    let x = 240.0;
    let linhas = ["Cada linha", "sobe no", "seu tempo"];
    let y0 = 430.0;
    for (n, txt) in linhas.iter().enumerate() {
        let y = y0 + n as f64 * tam * 1.15;
        let (nome, rec) = (format!("Linha {}", n + 1), format!("Recorte {}", n + 1));
        m.ret(&rec, [1500.0, tam * 1.2], 0.0, BRANCO, x + 750.0, y - tam * 0.33);
        m.texto(&nome, txt, tam, BRANCO, "Bold", Alinhamento::Esquerda, x, y);
        let (a, d) = (3.0 * n as f64, tam * 1.3);
        // saída em ordem reversa (a última linha sai primeiro), 12 q, 2 q entre linhas
        let s = f - 12.0 - 2.0 * (linhas.len() - 1 - n) as f64;
        m.anim(&nome, "pos", &[(a, V::P(x, y + d)), (a + 18.0, V::P(x, y)), (s, V::P(x, y)), (s + 12.0, V::P(x, y - d))], &[EXPO_SAIDA, LINEAR, SAIDA]);
        m.recorte(&nome, &rec);
    }
    m.fim()
}

/// 3. Título herói que sobe de trás de uma linha e recebe uma faixa de luz.
fn corte_de_luz() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let tam = 150.0;
    let (cx, cy) = (W / 2.0, H / 2.0);
    let y = base(cy, tam);
    // mais alto em cima: cabe o acento das maiúsculas (Í, Ã)
    m.ret("Recorte", [1700.0, tam * 1.5], 0.0, BRANCO, cx, cy - tam * 0.15);
    m.texto("Título", "SEU TÍTULO", tam, [0.86, 0.86, 0.88, 1.0], "Bold", Alinhamento::Centro, cx, y);
    m.mudar_texto("Título", |t| t.espacamento = 20.0);
    let d = tam * 1.45;
    m.anim("Título", "pos", &[(0.0, V::P(cx, y + d)), (15.0, V::P(cx, y)), (f - 10.0, V::P(cx, y)), (f, V::P(cx, y + d))], &[CHEGADA_FORTE, LINEAR, SAIDA]);
    m.recorte("Título", "Recorte");
    // a luz só aparece em cima das letras: recorte numa cópia parada do título
    m.texto("Letras do brilho", "SEU TÍTULO", tam, BRANCO, "Bold", Alinhamento::Centro, cx, y);
    m.mudar_texto("Letras do brilho", |t| t.espacamento = 20.0);
    m.ret("Brilho", [140.0, 420.0], 0.0, [1.0, 0.96, 0.85, 1.0], cx, cy);
    m.fixo("Brilho", "rot", V::S(18.0));
    m.anim("Brilho", "pos", &[(12.0, V::P(cx - 900.0, cy)), (30.0, V::P(cx + 900.0, cy))], &[SUAVE]);
    m.fixo("Brilho", "opac", V::S(85.0));
    let fx = m.efeito("Brilho", "ec.blur.gaussian");
    m.param_fixo("Brilho", fx, "blurriness", V::S(40.0));
    m.modo("Brilho", "Adicionar");
    m.recorte("Brilho", "Letras do brilho");
    m.fim()
}

/// 4. Título enérgico: estoura com overshoot (3 keys) e um giro pequeno.
fn estalo() -> String {
    let mut m = Mo::novo(90.0);
    let f = m.q;
    let tam = 140.0;
    let (cx, y) = (W / 2.0, base(H / 2.0, tam));
    m.texto("Título", "SEU TÍTULO", tam, BRANCO, "Bold", Alinhamento::Centro, cx, y);
    m.mudar_texto("Título", |t| {
        t.contorno = 8.0;
        t.cor_contorno = PRETO;
    });
    // a escala gira em volta do meio das letras, não da linha de base
    let pr = m.prop("Título", "transform/anchor");
    pr.value = valor(&pr.value, V::P(0.0, -tam * 0.35));
    m.fixo("Título", "pos", V::P(cx, H / 2.0));
    m.anim("Título", "esc", &[(0.0, V::P(0.0, 0.0)), (14.0, V::P(100.0, 100.0)), (f - 8.0, V::P(100.0, 100.0)), (f, V::P(80.0, 80.0))], &[LINEAR, LINEAR, SAIDA]);
    // pop com mola de verdade (passa ~11% e assenta)
    m.mola("Título", "esc", 0.0, Mola::POP);
    m.anim("Título", "rot", &[(0.0, V::S(-6.0)), (10.0, V::S(0.0))], &[CHEGADA]);
    m.anim("Título", "opac", &[(0.0, V::S(0.0)), (3.0, V::S(100.0)), (f - 8.0, V::S(100.0)), (f, V::S(0.0))], &[LINEAR, LINEAR, SAIDA]);
    m.desfoque_movimento("Título");
    m.fim()
}

/// 5. Tarja: a barra abre da esquerda e nome e cargo deslizam dentro dela.
fn fita() -> String {
    let mut m = Mo::novo(150.0);
    let f = m.q;
    let (x0, cy, bw, bh) = (192.0, 880.0, 640.0, 140.0);
    m.ret("Barra", [bw, bh], 0.0, PRETO, x0 + bw / 2.0, cy);
    m.ancora("Barra", -bw / 2.0, 0.0);
    m.copia("Barra", "Recorte da barra");
    m.ret("Acento", [10.0, bh], 0.0, ACENTO, x0 + 5.0, cy);
    let tx = x0 + 44.0;
    m.texto("Nome", "Nome Sobrenome", 54.0, BRANCO, "Bold", Alinhamento::Esquerda, tx, cy - 6.0);
    m.texto("Cargo", "Cargo ou função", 38.0, CINZA, "Medium", Alinhamento::Esquerda, tx, cy + 44.0);
    for nome in ["Barra", "Recorte da barra"] {
        m.anim(nome, "esc", &[(0.0, V::P(0.0, 100.0)), (12.0, V::P(100.0, 100.0)), (f - 11.0, V::P(100.0, 100.0)), (f, V::P(0.0, 100.0))], &[GAVETA, LINEAR, SAIDA]);
    }
    m.anim("Acento", "esc", &[(0.0, V::P(100.0, 0.0)), (10.0, V::P(100.0, 100.0)), (f - 6.0, V::P(100.0, 100.0)), (f, V::P(100.0, 0.0))], &[GAVETA, LINEAR, SAIDA]);
    // saída reversa: cargo primeiro, nome +2 q, barra +4 q
    for (nome, ent, sai) in [("Nome", 4.0, f - 13.0), ("Cargo", 7.0, f - 15.0)] {
        let (x, y) = m.pos(nome);
        m.anim(nome, "pos", &[(ent, V::P(x - 30.0, y)), (ent + 12.0, V::P(x, y)), (sai, V::P(x, y)), (sai + 8.0, V::P(x - 30.0, y))], &[CHEGADA, LINEAR, SAIDA]);
        m.anim(nome, "opac", &[(ent, V::S(0.0)), (ent + 8.0, V::S(100.0)), (sai, V::S(100.0)), (sai + 8.0, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
        m.recorte(nome, "Recorte da barra");
    }
    m.fim()
}

/// 6. Tarja de dois blocos: cada texto sobe de dentro do seu bloco.
fn bloco_duplo() -> String {
    let mut m = Mo::novo(150.0);
    let f = m.q;
    let x0 = 192.0;
    let (aw, ah, ay) = (620.0, 100.0, 850.0);
    let (bw, bh, by) = (440.0, 64.0, ay + ah / 2.0 + 32.0);
    m.ret("Bloco A", [aw, ah], 0.0, PRETO, x0 + aw / 2.0, ay);
    m.ancora("Bloco A", -aw / 2.0, 0.0);
    m.copia("Bloco A", "Recorte A");
    m.ret("Bloco B", [bw, bh], 0.0, BRANCO, x0 + bw / 2.0, by);
    m.ancora("Bloco B", -bw / 2.0, 0.0);
    m.copia("Bloco B", "Recorte B");
    for (nome, a) in [("Bloco A", 0.0), ("Recorte A", 0.0), ("Bloco B", 3.0), ("Recorte B", 3.0)] {
        // fecha depois dos textos (recolher na barra): B primeiro, A +2 q
        let s = if a > 0.0 { f - 10.0 } else { f - 8.0 };
        m.anim(nome, "esc", &[(a, V::P(0.0, 100.0)), (a + 10.0, V::P(100.0, 100.0)), (s, V::P(100.0, 100.0)), (s + 8.0, V::P(0.0, 100.0))], &[GAVETA, LINEAR, SAIDA]);
    }
    let tx = x0 + 32.0;
    m.texto("Nome", "Nome Sobrenome", 56.0, BRANCO, "Bold", Alinhamento::Esquerda, tx, base(ay, 56.0));
    m.texto("Cargo", "Cargo ou função", 36.0, PRETO, "SemiBold", Alinhamento::Esquerda, tx, base(by, 36.0));
    for (nome, rec, ent, d) in [("Nome", "Recorte A", 4.0, ah), ("Cargo", "Recorte B", 7.0, bh)] {
        let (x, y) = m.pos(nome);
        let sai = f - 12.0;
        m.anim(nome, "pos", &[(ent, V::P(x, y + d)), (ent + 12.0, V::P(x, y)), (sai, V::P(x, y)), (sai + 6.0, V::P(x, y + d))], &[CHEGADA_FORTE, LINEAR, SAIDA]);
        m.recorte(nome, rec);
    }
    m.fim()
}

/// 7. Tarja com selo redondo (foto ou iniciais), barra e texto.
fn selo_redondo() -> String {
    let mut m = Mo::novo(150.0);
    let f = m.q;
    let (cx, cy, d) = (272.0, 880.0, 150.0);
    let (bw, bh) = (540.0, 116.0);
    m.ret("Barra", [bw, bh], bh / 2.0, PRETO, cx + bw / 2.0, cy);
    m.ancora("Barra", -bw / 2.0, 0.0);
    m.forma("Círculo", TipoForma::Elipse, [d, d], 0.0, ACENTO, cx, cy);
    m.forma("Foto", TipoForma::Elipse, [d - 16.0, d - 16.0], 0.0, [0.22, 0.22, 0.24, 1.0], cx, cy);
    m.texto("Iniciais", "NS", 52.0, BRANCO, "Bold", Alinhamento::Centro, cx, base(cy, 52.0));
    let tx = cx + d / 2.0 + 30.0;
    m.texto("Nome", "Nome Sobrenome", 48.0, BRANCO, "Bold", Alinhamento::Esquerda, tx, cy - 4.0);
    m.texto("Cargo", "Cargo ou função", 32.0, CINZA, "Medium", Alinhamento::Esquerda, tx, cy + 36.0);
    m.anim("Círculo", "esc", &[(0.0, V::P(0.0, 0.0)), (14.0, V::P(100.0, 100.0)), (f - 8.0, V::P(100.0, 100.0)), (f, V::P(0.0, 0.0))], &[LINEAR, LINEAR, SAIDA]);
    m.mola("Círculo", "esc", 0.0, Mola::POP);
    m.anim("Barra", "esc", &[(6.0, V::P(0.0, 100.0)), (16.0, V::P(100.0, 100.0)), (f - 12.0, V::P(100.0, 100.0)), (f - 4.0, V::P(0.0, 100.0))], &[GAVETA, LINEAR, SAIDA]);
    for (nome, ent, sai) in [("Nome", 10.0, f - 14.0), ("Cargo", 13.0, f - 16.0)] {
        let (x, y) = m.pos(nome);
        m.anim(nome, "pos", &[(ent, V::P(x, y + 24.0)), (ent + 10.0, V::P(x, y))], &[CHEGADA]);
        m.anim(nome, "opac", &[(ent, V::S(0.0)), (ent + 8.0, V::S(100.0)), (sai, V::S(100.0)), (sai + 6.0, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    }
    // foto e iniciais seguem o círculo (pop e saída juntos)
    m.pai("Foto", "Círculo");
    m.pai("Iniciais", "Círculo");
    m.fim()
}

/// 10. Ênfase: o marca-texto cresce atrás da palavra.
fn marca_texto() -> String {
    let mut m = Mo::novo(90.0);
    let f = m.q;
    let tam = 96.0;
    let (cx, cy) = (W / 2.0, H / 2.0);
    let (rw, rh) = (1040.0, tam * 1.05);
    m.ret("Marca", [rw, rh], 6.0, [1.0, 0.82, 0.2, 1.0], cx, cy + 4.0);
    m.ancora("Marca", -rw / 2.0, 0.0);
    m.texto("Palavra", "palavra em destaque", tam, PRETO, "Bold", Alinhamento::Centro, cx, base(cy, tam));
    m.anim("Marca", "esc", &[(2.0, V::P(0.0, 100.0)), (10.0, V::P(100.0, 100.0))], &[CHEGADA]);
    for nome in ["Marca", "Palavra"] {
        m.anim(nome, "opac", &[(0.0, V::S(0.0)), (4.0, V::S(100.0)), (f - 6.0, V::S(100.0)), (f, V::S(0.0))], &[LINEAR, LINEAR, SAIDA]);
    }
    m.modo("Marca", "Multiplicar");
    m.fim()
}

/// 11. Ênfase: pulso de escala (duas batidas).
fn batida() -> String {
    let mut m = Mo::novo(60.0);
    let tam = 120.0;
    let (cx, cy) = (W / 2.0, H / 2.0);
    m.texto("Destaque", "Seu destaque", tam, BRANCO, "Bold", Alinhamento::Centro, cx, cy);
    m.sombra("Destaque", SOMBRA_TITULO);
    let pr = m.prop("Destaque", "transform/anchor");
    pr.value = valor(&pr.value, V::P(0.0, -tam * 0.35));
    let mut ch = Vec::new();
    for b in [0.0, 30.0] {
        ch.extend([(b, V::P(100.0, 100.0)), (b + 6.0, V::P(108.0, 108.0)), (b + 12.0, V::P(100.0, 100.0))]);
    }
    m.anim("Destaque", "esc", &ch, &[SENO, SENO, LINEAR, SENO, SENO]);
    m.fim()
}

/// 14. Transição: três faixas cobrem a tela e descobrem (o corte fica no meio).
fn cortina_viva() -> String {
    // todas cobrem a tela juntas entre q 13 e 17: o corte A/B vai em q 15
    let mut m = Mo::novo(30.0);
    let cores = [PRETO, ACENTO, [0.14, 0.14, 0.16, 1.0]];
    for (n, cor) in cores.iter().enumerate() {
        let nome = format!("Faixa {}", n + 1);
        let y = H / 6.0 + n as f64 * H / 3.0;
        m.ret(&nome, [W, H / 3.0 + 2.0], 0.0, *cor, W / 2.0, y);
        let a = 2.0 * n as f64;
        m.anim(&nome, "pos", &[(a, V::P(-W / 2.0, y)), (a + 9.0, V::P(W / 2.0, y)), (a + 17.0, V::P(W / 2.0, y)), (a + 26.0, V::P(W * 1.5, y))], &[EXPO_ENTRA_SAI, LINEAR, EXPO_ENTRA_SAI]);
        m.desfoque_movimento(&nome);
    }
    m.fim()
}

/// 15. Vinheta de logo: fundo, linha, logo que entra em foco, palavras, brilho e saída.
fn assinatura() -> String {
    let mut m = Mo::novo(75.0);
    let (cx, cy) = (W / 2.0, H / 2.0);
    m.ret("Fundo", [W, H], 0.0, [0.05, 0.05, 0.06, 1.0], cx, cy);
    m.ret("Linha", [380.0, 4.0], 2.0, ACENTO, cx, 660.0);
    m.ret("Logo", [150.0, 150.0], 36.0, BRANCO, cx, 440.0);
    m.texto("Palavra 1", "Sua", 72.0, BRANCO, "Bold", Alinhamento::Direita, cx - 12.0, 610.0);
    m.texto("Palavra 2", "Marca", 72.0, BRANCO, "Medium", Alinhamento::Esquerda, cx + 12.0, 610.0);
    m.copia("Logo", "Recorte do brilho");
    m.ret("Brilho", [60.0, 320.0], 0.0, [1.0, 1.0, 1.0, 1.0], cx, 440.0);
    m.nulo("Grupo", cx, cy);

    m.anim("Fundo", "esc", &[(0.0, V::P(105.0, 105.0)), (20.0, V::P(100.0, 100.0))], &[SUAVE]);
    m.anim("Linha", "esc", &[(6.0, V::P(0.0, 100.0)), (24.0, V::P(100.0, 100.0))], &[CHEGADA]);
    for nome in ["Logo", "Recorte do brilho"] {
        m.anim(nome, "esc", &[(12.0, V::P(80.0, 80.0)), (30.0, V::P(100.0, 100.0))], &[SUAVE]);
    }
    m.anim("Logo", "opac", &[(12.0, V::S(0.0)), (22.0, V::S(100.0)), (63.0, V::S(100.0)), (75.0, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    let fx = m.efeito("Logo", "ec.blur.gaussian");
    m.param_anim("Logo", fx, "blurriness", &[(12.0, V::S(20.0)), (30.0, V::S(0.0))], &[SUAVE]);
    for (nome, a) in [("Palavra 1", 24.0), ("Palavra 2", 27.0)] {
        let (x, y) = m.pos(nome);
        m.anim(nome, "pos", &[(a, V::P(x, y + 30.0)), (a + 15.0, V::P(x, y))], &[CHEGADA]);
    }
    for (nome, a) in [("Fundo", 0.0), ("Linha", 6.0), ("Palavra 1", 24.0), ("Palavra 2", 27.0)] {
        let dur = if nome == "Fundo" { 1.0 } else { 10.0 };
        m.anim(nome, "opac", &[(a, V::S(0.0)), (a + dur, V::S(100.0)), (63.0, V::S(100.0)), (75.0, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    }
    m.fixo("Brilho", "rot", V::S(20.0));
    m.anim("Brilho", "pos", &[(40.0, V::P(cx - 160.0, 440.0)), (55.0, V::P(cx + 160.0, 440.0))], &[SUAVE]);
    m.fixo("Brilho", "opac", V::S(60.0));
    let fx = m.efeito("Brilho", "ec.blur.gaussian");
    m.param_fixo("Brilho", fx, "blurriness", V::S(18.0));
    m.recorte("Brilho", "Recorte do brilho");
    m.anim("Grupo", "esc", &[(63.0, V::P(100.0, 100.0)), (75.0, V::P(96.0, 96.0))], &[SAIDA]);
    for nome in ["Linha", "Logo", "Palavra 1", "Palavra 2", "Recorte do brilho", "Brilho"] {
        m.pai(nome, "Grupo");
    }
    m.fim()
}

/// 16. Chamada (CTA): botão estoura, ícone gira, texto sobe; uma batida no meio; sai encolhendo.
fn chamada() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let (cx, cy) = (W / 2.0, 880.0);
    let (bw, bh) = (460.0, 116.0);
    m.ret("Botão", [bw, bh], bh / 2.0, BRANCO, cx, cy);
    let ix = cx - bw / 2.0 + 70.0;
    m.forma("Fundo do ícone", TipoForma::Elipse, [72.0, 72.0], 0.0, PRETO, ix, cy);
    m.desenho("Ícone", &[[-11.0, -16.0], [17.0, 0.0], [-11.0, 16.0]], BRANCO, ix + 2.0, cy);
    m.texto("Texto", "Saiba mais", 52.0, PRETO, "Bold", Alinhamento::Centro, cx + 36.0, base(cy, 52.0));
    m.nulo("Grupo", cx, cy);
    m.anim("Botão", "esc", &[(0.0, V::P(0.0, 0.0)), (14.0, V::P(100.0, 100.0))], &[LINEAR]);
    m.mola("Botão", "esc", 0.0, Mola::POP);
    m.anim("Ícone", "rot", &[(4.0, V::S(-20.0)), (14.0, V::S(0.0))], &[CHEGADA]);
    m.anim("Fundo do ícone", "esc", &[(4.0, V::P(0.0, 0.0)), (12.0, V::P(100.0, 100.0))], &[CHEGADA_FORTE]);
    m.anim("Ícone", "opac", &[(4.0, V::S(0.0)), (10.0, V::S(100.0)), (f - 9.0, V::S(100.0)), (f, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    let (x, y) = m.pos("Texto");
    m.anim("Texto", "pos", &[(6.0, V::P(x, y + 24.0)), (14.0, V::P(x, y))], &[CHEGADA]);
    m.anim("Texto", "opac", &[(6.0, V::S(0.0)), (12.0, V::S(100.0)), (f - 9.0, V::S(100.0)), (f, V::S(0.0))], &[SUAVE, LINEAR, SAIDA]);
    for nome in ["Botão", "Fundo do ícone"] {
        m.anim(nome, "opac", &[(0.0, V::S(100.0)), (f - 9.0, V::S(100.0)), (f, V::S(0.0))], &[LINEAR, SAIDA]);
    }
    // batida no meio e saída encolhendo: no grupo
    m.anim("Grupo", "esc", &[(54.0, V::P(100.0, 100.0)), (60.0, V::P(106.0, 106.0)), (66.0, V::P(100.0, 100.0)), (f - 9.0, V::P(100.0, 100.0)), (f, V::P(80.0, 80.0))], &[SENO, SENO, LINEAR, SAIDA]);
    for nome in ["Botão", "Fundo do ícone", "Ícone", "Texto"] {
        m.pai(nome, "Grupo");
    }
    m.fim()
}

/// 17. Título por letra: cada letra sobe de baixo com um desfoque leve, 1,5 q depois da anterior.
fn cascata() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let tam = 130.0;
    let (cx, y) = (W / 2.0, base(H / 2.0, tam));
    m.texto("Título", "SEU TÍTULO", tam, BRANCO, "Bold", Alinhamento::Centro, cx, y);
    m.mudar_texto("Título", |t| t.espacamento = 10.0);
    m.sombra("Título", SOMBRA_TITULO);
    let mut cfg = animador_texto::Config::novo(Unidade::Letra, EfeitoParte::Subir);
    cfg.partes = Partes { opacidade: 0.0, y: 0.55, desfoque: 0.08, ..Partes::NADA };
    cfg.atraso = 1.5;
    cfg.duracao = 14.0;
    m.por_parte("Título", 0.0, &cfg);
    m.anim("Título", "opac", &[(f - 10.0, V::S(100.0)), (f, V::S(0.0))], &[SAIDA]);
    m.fim()
}

/// 18. Frase palavra a palavra: cada palavra cresce de 70% e aparece, 4 q depois da anterior.
fn palavra_a_palavra() -> String {
    let mut m = Mo::novo(120.0);
    let f = m.q;
    let tam = 96.0;
    let (cx, y) = (W / 2.0, base(H / 2.0, tam));
    m.texto("Frase", "Uma palavra de cada vez", tam, BRANCO, "SemiBold", Alinhamento::Centro, cx, y);
    m.sombra("Frase", SOMBRA_TITULO);
    let mut cfg = animador_texto::Config::novo(Unidade::Palavra, EfeitoParte::Escalar);
    cfg.partes = Partes { opacidade: 0.0, escala: 70.0, y: 0.15, ..Partes::NADA };
    cfg.atraso = 4.0;
    cfg.duracao = 10.0;
    m.por_parte("Frase", 0.0, &cfg);
    // a escala de cada palavra em volta do meio dela
    let i = m.i("Frase");
    let l = &mut m.p.comp_mut(m.comp).unwrap().layers[i];
    if let Some(pr) = l.props.prop_mut("text/moreOptions/anchorGrouping") {
        pr.value = Value::Enum(1);
    }
    if let Some(pr) = l.props.prop_mut("text/moreOptions/groupingAlignment") {
        pr.value = Value::Vec2([0.0, -35.0]);
    }
    m.anim("Frase", "opac", &[(f - 9.0, V::S(100.0)), (f, V::S(0.0))], &[SAIDA]);
    m.fim()
}

/// Os presets do pack, na ordem do repertório.
pub fn presets() -> Vec<(&'static str, String)> {
    vec![
        ("Linha Firme", linha_firme()),
        ("Foco Lento", foco_lento()),
        ("Degraus", degraus()),
        ("Corte de Luz", corte_de_luz()),
        ("Estalo", estalo()),
        ("Fita", fita()),
        ("Bloco Duplo", bloco_duplo()),
        ("Selo Redondo", selo_redondo()),
        ("Marca-Texto", marca_texto()),
        ("Batida", batida()),
        ("Cortina Viva", cortina_viva()),
        ("Assinatura", assinatura()),
        ("Chamada", chamada()),
        ("Cascata", cascata()),
        ("Palavra a Palavra", palavra_a_palavra()),
    ]
}

/// Um look: só uma camada de ajuste ("Look") com os efeitos, do tamanho do vídeo, para pôr por
/// cima do clipe. 5 s (estica com o clipe).
fn look(montar: impl FnOnce(&mut Mo)) -> String {
    let mut m = Mo::novo(150.0);
    camadas::adicionar_ajuste(&mut m.p, m.comp).unwrap();
    criar::renomear_camada(&mut m.p, m.comp, 0, "Look");
    montar(&mut m);
    m.fim()
}

fn fixos(m: &mut Mo, uid: u64, params: &[(&str, V)]) {
    for (p, v) in params {
        m.param_fixo("Look", uid, p, *v);
    }
}

/// O pack OZ Looks: looks de pós-produção feitos com efeitos do motor.
pub fn looks() -> Vec<(&'static str, String)> {
    vec![
        ("Brilho Estourado", look(|m| {
            let g = m.efeito("Look", "ec.stylize.glow");
            fixos(m, g, &[("threshold", V::S(55.0)), ("radius", V::S(70.0)), ("intensity", V::S(1.4))]);
            let e = m.efeito("Look", "ec.color.exposure");
            fixos(m, e, &[("exposure", V::S(0.25))]);
        })),
        ("Filme Antigo", look(|m| {
            let l = m.efeito("Look", "ec.color.lumetri");
            fixos(m, l, &[("fadedFilm", V::S(45.0)), ("saturation", V::S(65.0)), ("temperature", V::S(25.0)), ("contrast", V::S(-10.0))]);
            let g = m.efeito("Look", "ec.noise.addgrain");
            fixos(m, g, &[("intensity", V::S(0.7)), ("size", V::S(1.4))]);
            let pr = m.param("Look", g, "monochromatic");
            pr.value = Value::Bool(true);
            let v = m.efeito("Look", "ec.stylize.ccvignette");
            fixos(m, v, &[("amount", V::S(60.0))]);
            let pr = m.param("Look", v, "center");
            pr.value = Value::Vec2([W / 2.0, H / 2.0]);
        })),
        ("Glitch Digital", look(|m| {
            let f = m.q;
            let g = m.efeito("Look", "ec.vr.digitalglitch");
            fixos(m, g, &[("masterAmplitude", V::S(60.0)), ("scanlines", V::S(15.0))]);
            m.param_anim("Look", g, "distortionEvolution", &[(0.0, V::S(0.0)), (f, V::S(1440.0))], &[LINEAR]);
            let c = m.efeito("Look", "ec.vr.chromaticaberrations");
            fixos(m, c, &[("aberrationRed", V::S(14.0)), ("aberrationBlue", V::S(-14.0))]);
        })),
        ("Sonho", look(|m| {
            let g = m.efeito("Look", "ec.stylize.glow");
            fixos(m, g, &[("threshold", V::S(35.0)), ("radius", V::S(140.0)), ("intensity", V::S(0.7))]);
            let l = m.efeito("Look", "ec.color.lumetri");
            fixos(m, l, &[("saturation", V::S(85.0)), ("exposure", V::S(0.15)), ("contrast", V::S(-15.0))]);
        })),
        ("Cor Quente", look(|m| {
            let l = m.efeito("Look", "ec.color.lumetri");
            fixos(m, l, &[("temperature", V::S(35.0)), ("saturation", V::S(110.0))]);
            let p = m.efeito("Look", "ec.color.photofilter");
            fixos(m, p, &[("density", V::S(25.0))]);
        })),
        ("Cor Fria", look(|m| {
            let l = m.efeito("Look", "ec.color.lumetri");
            fixos(m, l, &[("temperature", V::S(-20.0)), ("saturation", V::S(95.0))]);
            let p = m.efeito("Look", "ec.color.photofilter");
            // "Cooling Filter (80)" (o 0 é o de esquentar)
            m.param("Look", p, "filter").value = Value::Enum(3);
            fixos(m, p, &[("density", V::S(22.0))]);
        })),
        ("Preto e Branco Contrastado", look(|m| {
            m.efeito("Look", "ec.color.blackwhite");
            let b = m.efeito("Look", "ec.color.brightnesscontrast");
            fixos(m, b, &[("contrast", V::S(70.0))]);
        })),
        ("Vinheta Cinema", look(|m| {
            let v = m.efeito("Look", "ec.stylize.ccvignette");
            fixos(m, v, &[("amount", V::S(85.0))]);
            let pr = m.param("Look", v, "center");
            pr.value = Value::Vec2([W / 2.0, H / 2.0]);
            let l = m.efeito("Look", "ec.color.lumetri");
            fixos(m, l, &[("contrast", V::S(15.0)), ("saturation", V::S(90.0))]);
        })),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Camadas que cada preset precisa ter (de qualquer ordem).
    const CAMADAS: [(&str, &[&str]); 15] = [
        ("Linha Firme", &["Título"]),
        ("Foco Lento", &["Título"]),
        ("Degraus", &["Linha 1", "Linha 2", "Linha 3", "Recorte 1", "Recorte 2", "Recorte 3"]),
        ("Corte de Luz", &["Título", "Recorte", "Brilho", "Letras do brilho"]),
        ("Estalo", &["Título"]),
        ("Fita", &["Barra", "Recorte da barra", "Acento", "Nome", "Cargo"]),
        ("Bloco Duplo", &["Bloco A", "Bloco B", "Recorte A", "Recorte B", "Nome", "Cargo"]),
        ("Selo Redondo", &["Círculo", "Foto", "Iniciais", "Barra", "Nome", "Cargo"]),
        ("Marca-Texto", &["Marca", "Palavra"]),
        ("Batida", &["Destaque"]),
        ("Cortina Viva", &["Faixa 1", "Faixa 2", "Faixa 3"]),
        ("Assinatura", &["Fundo", "Linha", "Logo", "Palavra 1", "Palavra 2", "Brilho", "Recorte do brilho", "Grupo"]),
        ("Chamada", &["Botão", "Fundo do ícone", "Ícone", "Texto", "Grupo"]),
        ("Cascata", &["Título"]),
        ("Palavra a Palavra", &["Frase"]),
    ];

    fn fonte(arq: &str) -> oz_ponte::FonteMotion {
        oz_ponte::FonteMotion::from_bytes("t", arq.as_bytes()).unwrap()
    }

    fn quadro(f: &oz_ponte::FonteMotion, q: f64, escala: f32) -> filmcraft_frame::VideoFrame {
        f.quadro(filmcraft_time::Tick((q / FPS * filmcraft_time::TICKS_PER_SECOND as f64).round() as i64), escala)
    }

    fn pixels(q: &filmcraft_frame::VideoFrame) -> &[f32] {
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        px
    }

    fn duracao_quadros(arq: &str) -> f64 {
        let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap();
        let c = p.comp(comp).unwrap();
        (c.duration.0 as f64 / TICKS_PER_SECOND as f64 * FPS).round()
    }

    #[test]
    fn pack_oz_motion_vem_depois_do_basico_com_os_15() {
        let r = std::env::temp_dir().join(format!("oz-video-packs-ozmotion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        crate::packs::garantir_embutido(&r);
        let packs = crate::packs::listar(&r);
        assert_eq!(packs.iter().map(|p| p.nome.as_str()).collect::<Vec<_>>(), vec![crate::packs::PACK_EMBUTIDO, NOME_PACK, NOME_PACK_LOOKS, crate::presets_texto::NOME_PACK]);
        assert!(packs[1].embutido());
        let mut nomes: Vec<String> = packs[1].presets.iter().map(|p| p.nome.clone()).collect();
        let mut esperados: Vec<String> = CAMADAS.iter().map(|(n, _)| n.to_string()).collect();
        nomes.sort();
        esperados.sort();
        assert_eq!(nomes, esperados);
        assert!(crate::packs::criar_pack(&r, NOME_PACK, "").is_err(), "nome reservado");
        assert!(crate::packs::salvar_preset(&packs[1].pasta, "x", &packs[1].presets[0].arquivo).is_err(), "não recebe presets");
        // apagar um preset: volta
        std::fs::remove_file(&packs[1].presets[0].arquivo).unwrap();
        crate::packs::garantir_embutido(&r);
        assert_eq!(crate::packs::listar(&r)[1].presets.len(), 15);
        assert_eq!(crate::packs::listar(&r)[2].presets.len(), looks().len());
        assert!(crate::packs::listar(&r)[2].embutido());
        let _ = std::fs::remove_dir_all(r);
    }

    #[test]
    fn cada_preset_abre_tem_as_camadas_e_anima() {
        let todos = presets();
        assert_eq!(todos.len(), 15);
        for (nome, arq) in &todos {
            let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap_or_else(|e| panic!("{nome}: {e}"));
            let c = p.comp(comp).unwrap();
            assert_eq!((c.width, c.height), (1920, 1080), "{nome}");
            let tem: Vec<&str> = c.layers.iter().map(|l| l.name.as_str()).collect();
            let (_, esperadas) = CAMADAS.iter().find(|(n, _)| n == nome).unwrap();
            for e in *esperadas {
                assert!(tem.contains(e), "{nome}: falta a camada {e} (tem {tem:?})");
            }
            assert_eq!(tem.len(), esperadas.len(), "{nome}: camadas a mais {tem:?}");
            let f = fonte(arq);
            let meio = quadro(&f, (duracao_quadros(arq) / 2.0).round(), 0.25);
            let px = pixels(&meio);
            let visiveis = px.chunks(4).filter(|p| p[3] > 0.2).count();
            assert!(visiveis > 200, "{nome}: o quadro do meio está vazio ({visiveis} px)");
            let entrada = quadro(&f, 3.0, 0.25);
            let dif: f32 = px.iter().zip(pixels(&entrada)).map(|(a, b)| (a - b).abs()).sum();
            assert!(dif > 50.0, "{nome}: a entrada é igual ao meio ({dif})");
        }
    }

    /// Conferência visual: `cargo test -p oz-video presets_png -- --ignored` grava em C:\jtmp\presets.
    /// `OZ_QUADROS=5,10` grava também esses quadros.
    #[test]
    #[ignore]
    fn presets_png() {
        let pasta = std::path::Path::new(r"C:\jtmp\presets");
        std::fs::create_dir_all(pasta).unwrap();
        let extra: Vec<f64> = std::env::var("OZ_QUADROS").ok().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
        let so: Option<String> = std::env::var("OZ_PRESET").ok();
        for (nome, arq) in presets() {
            if so.as_deref().is_some_and(|s| s != nome) {
                continue;
            }
            let f = fonte(&arq);
            let total = duracao_quadros(&arq);
            let mut quais = vec![("entrada".to_string(), 3.0), ("meio".to_string(), (total / 2.0).round())];
            for q in &extra {
                quais.push((format!("q{q}"), *q));
            }
            for (rotulo, q) in quais {
                let fr = quadro(&f, q, 0.5);
                png(&pasta.join(format!("{nome} - {rotulo}.png")), fr.width as usize, fr.height as usize, pixels(&fr));
            }
        }
    }

    /// Base de teste para os looks: faixas de cor, um círculo claro e um tom de pele, embaixo do look.
    fn com_base(arq: &str) -> oz_ponte::FonteMotion {
        let (mut p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap();
        let cores: [[f32; 4]; 6] = [[0.85, 0.2, 0.2, 1.0], [0.95, 0.7, 0.2, 1.0], [0.25, 0.7, 0.35, 1.0], [0.2, 0.45, 0.9, 1.0], [0.55, 0.3, 0.8, 1.0], [0.1, 0.1, 0.12, 1.0]];
        // cada peça nova vai para o fundo: as elipses entram primeiro para ficar por cima das faixas
        let mut pecas: Vec<(TipoForma, [f64; 2], [f32; 4], f64, f64)> = vec![(TipoForma::Elipse, [420.0, 420.0], [0.97, 0.97, 0.95, 1.0], W * 0.3, H * 0.45), (TipoForma::Elipse, [360.0, 360.0], [0.86, 0.66, 0.52, 1.0], W * 0.7, H * 0.55)];
        pecas.extend(cores.iter().enumerate().map(|(k, c)| (TipoForma::Retangulo, [W / 6.0 + 2.0, H], *c, W / 12.0 + k as f64 * W / 6.0, H / 2.0)));
        for (tipo, tam, cor, x, y) in pecas {
            formas::adicionar_forma(&mut p, comp, tipo).unwrap();
            let mut f = formas::ler_forma(&p, comp, 0).unwrap();
            (f.largura, f.altura, f.arredondamento, f.cor) = (tam[0], tam[1], 0.0, cor);
            formas::escrever_forma(&mut p, comp, 0, &f);
            let l = &mut p.comp_mut(comp).unwrap().layers[0];
            for (cam, v) in [("transform/position", Value::Vec3([x, y, 0.0])), ("transform/scale", Value::Vec3([100.0, 100.0, 100.0])), ("transform/opacity", Value::Scalar(100.0)), ("transform/rotation", Value::Scalar(0.0))] {
                let pr = l.props.prop_mut(cam).unwrap();
                pr.keys.clear();
                pr.value = pr.value.with_components(&v.components()[..pr.value.dims()]);
            }
            let n = p.comp(comp).unwrap().layers.len();
            criar::mover_camada(&mut p, comp, 0, n - 1);
        }
        oz_ponte::FonteMotion::new("t", std::sync::Arc::new(p), comp).unwrap()
    }

    /// Um look sem efeitos (a base pura).
    fn sem_look() -> String {
        let (mut p, comp) = oz_ponte::ler_arquivo(looks()[0].1.as_bytes()).unwrap();
        if let Some(fx) = p.comp_mut(comp).unwrap().layers[0].props.sub_mut("effects") {
            fx.children.clear();
        }
        oz_ponte::escrever_arquivo(&p, comp)
    }

    #[test]
    fn cada_look_e_uma_camada_de_ajuste_que_muda_a_imagem() {
        let todos = looks();
        assert_eq!(todos.len(), 8);
        let base = com_base(&sem_look());
        let px_base = pixels(&quadro(&base, 30.0, 0.25)).to_vec();
        for (nome, arq) in &todos {
            let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap_or_else(|e| panic!("{nome}: {e}"));
            let c = p.comp(comp).unwrap();
            assert_eq!(c.layers.len(), 1, "{nome}");
            assert_eq!(c.layers[0].name, "Look");
            assert!(c.layers[0].switches.adjustment, "{nome}: é camada de ajuste");
            assert!(c.layers[0].props.sub("effects").is_some_and(|fx| fx.groups().count() >= 1), "{nome}: tem efeitos");
            let f = com_base(arq);
            let px = pixels(&quadro(&f, 30.0, 0.25)).to_vec();
            let dif: f32 = px.iter().zip(&px_base).map(|(a, b)| (a - b).abs()).sum::<f32>() / px.len() as f32;
            assert!(dif > 0.01, "{nome}: o look não mudou a imagem ({dif})");
        }
    }

    #[test]
    fn estalo_selo_e_chamada_passam_do_destino_com_mola() {
        for (nome, camada) in [("Estalo", "Título"), ("Selo Redondo", "Círculo"), ("Chamada", "Botão")] {
            let arq = presets().into_iter().find(|(n, _)| *n == nome).unwrap().1;
            let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap();
            let l = p.comp(comp).unwrap().layers.iter().find(|l| l.name == camada).unwrap();
            let e = l.props.prop("transform/scale").unwrap();
            let maior = (0..20).map(|q| e.value_at(tick(q as f64)).components()[0]).fold(0.0, f64::max);
            // o destino é o valor em q 14 (com pai, a escala guardada é compensada pelo pai)
            let destino = e.value_at(tick(14.0)).components()[0];
            assert!(maior > destino * 1.08, "{nome}: {maior} × {destino}");
            assert!((e.value_at(tick(20.0)).components()[0] - destino).abs() < 1e-6, "{nome}: assenta no destino");
        }
    }

    #[test]
    fn cascata_mostra_as_letras_em_momentos_diferentes() {
        let arq = presets().into_iter().find(|(n, _)| *n == "Cascata").unwrap().1;
        let f = fonte(&arq);
        let alfa_por_lado = |q: f64| {
            let fr = quadro(&f, q, 0.25);
            let px = pixels(&fr);
            let w = fr.width as usize;
            let (mut e, mut d) = (0.0f32, 0.0f32);
            for (k, p) in px.chunks(4).enumerate() {
                if (k % w) < w / 2 { e += p[3] } else { d += p[3] }
            }
            (e, d)
        };
        let (e, d) = alfa_por_lado(8.0);
        assert!(e > d * 2.0 + 1.0, "a esquerda chega antes: {e} × {d}");
        let (e2, d2) = alfa_por_lado(60.0);
        assert!((e2 - d2).abs() < (e2 + d2) * 0.3, "no meio está tudo lá: {e2} × {d2}");
    }

    /// Conferência visual da 2ª rodada: `cargo test -p oz-video presets2_png -- --ignored` grava em
    /// C:\jtmp\presets2 (looks sobre uma base colorida, presets com mola e por parte, legendas novas).
    #[test]
    #[ignore]
    fn presets2_png() {
        let pasta = std::path::Path::new(r"C:\jtmp\presets2");
        std::fs::create_dir_all(pasta).unwrap();
        let grava = |nome: &str, fr: &filmcraft_frame::VideoFrame| png(&pasta.join(format!("{nome}.png")), fr.width as usize, fr.height as usize, pixels(fr));
        let base = com_base(&sem_look());
        grava("Look - (base sem look)", &quadro(&base, 30.0, 0.5));
        for (nome, arq) in looks() {
            grava(&format!("Look - {nome}"), &quadro(&com_base(&arq), 30.0, 0.5));
        }
        for (nome, qs) in [("Estalo", vec![3.0, 5.0, 8.0, 14.0]), ("Selo Redondo", vec![4.0, 7.0, 20.0]), ("Chamada", vec![4.0, 7.0, 20.0]), ("Cascata", vec![4.0, 8.0, 14.0, 30.0]), ("Palavra a Palavra", vec![3.0, 8.0, 14.0, 30.0])] {
            let arq = presets().into_iter().find(|(n, _)| *n == nome).unwrap().1;
            let f = fonte(&arq);
            for q in qs {
                grava(&format!("{nome} - q{q}"), &quadro(&f, q, 0.5));
            }
        }
        let s = |x: f64| filmcraft_time::Tick((x * filmcraft_time::TICKS_PER_SECOND as f64) as i64);
        let falas: Vec<oz_ponte::legendas::Palavra> = [("isso", 0.0, 0.4), ("muda", 0.4, 0.8), ("tudo", 0.8, 1.3)].iter().map(|(t, a, b)| oz_ponte::legendas::Palavra { texto: (*t).into(), inicio: s(*a), fim: s(*b) }).collect();
        for id in ["pulso", "caixa"] {
            let est = oz_ponte::legendas::presets().into_iter().find(|p| p.id == id).unwrap().estilo;
            let (p, comp, _) = oz_ponte::legendas::motion_legendas(1080, 1920, (30, 1), &falas, &est).unwrap();
            let f = oz_ponte::FonteMotion::new("t", std::sync::Arc::new(p), comp).unwrap();
            for q in [1.0, 3.0, 11.0, 13.0, 26.0] {
                grava(&format!("Legenda {id} - q{q}"), &quadro(&f, q, 0.5));
            }
        }
    }

    /// PNG simples (sem compressão) sobre um xadrez escuro, para olhar.
    fn png(caminho: &std::path::Path, w: usize, h: usize, px: &[f32]) {
        let srgb = |c: f32| {
            let c = c.clamp(0.0, 1.0);
            let v = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
            (v * 255.0).round() as u8
        };
        let mut cru = Vec::with_capacity(h * (w * 3 + 1));
        for y in 0..h {
            cru.push(0u8);
            for x in 0..w {
                let i = (y * w + x) * 4;
                let xadrez = if ((x / 16) + (y / 16)) % 2 == 0 { 0.16 } else { 0.2 };
                let a = px[i + 3].clamp(0.0, 1.0);
                for k in 0..3 {
                    cru.push(srgb(px[i + k] + xadrez * (1.0 - a)));
                }
            }
        }
        let crc = |dados: &[u8]| {
            let mut c: u32 = 0xFFFF_FFFF;
            for b in dados {
                c ^= u32::from(*b);
                for _ in 0..8 {
                    c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                }
            }
            !c
        };
        let mut z = vec![0x78, 0x01];
        let n_blocos = cru.len().div_ceil(65535);
        for (n, bloco) in cru.chunks(65535).enumerate() {
            z.push(u8::from(n + 1 == n_blocos));
            let l = bloco.len() as u16;
            z.extend(l.to_le_bytes());
            z.extend((!l).to_le_bytes());
            z.extend(bloco);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for x in &cru {
            a = (a + u32::from(*x)) % 65521;
            b = (b + a) % 65521;
        }
        z.extend(((b << 16) | a).to_be_bytes());
        let mut out = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        let mut pedaco = |tipo: &[u8], dados: &[u8]| {
            out.extend((dados.len() as u32).to_be_bytes());
            let mut td = tipo.to_vec();
            td.extend(dados);
            out.extend(&td);
            out.extend(crc(&td).to_be_bytes());
        };
        let mut ihdr = Vec::new();
        ihdr.extend((w as u32).to_be_bytes());
        ihdr.extend((h as u32).to_be_bytes());
        ihdr.extend([8, 2, 0, 0, 0]);
        pedaco(b"IHDR", &ihdr);
        pedaco(b"IDAT", &z);
        pedaco(b"IEND", &[]);
        std::fs::write(caminho, out).unwrap();
    }

    /// Auditoria: cada preset embutido (OZ Básico, OZ Motion, OZ Looks), depois de posto no
    /// projeto, é editável como se a pessoa tivesse feito do zero.
    #[test]
    fn auditoria_todo_preset_e_editavel() {
        use filmcraft_time::Tick;
        use oz_ponte::timeline_motion::{MapaTempo, faixas, mover_keyframes};
        let mut todos: Vec<(String, String)> = Vec::new();
        for (n, b) in crate::packs::presets_embutidos().into_iter().chain(presets()).chain(looks()) {
            todos.push((n.to_string(), b));
        }
        let mut problemas: Vec<String> = Vec::new();
        for (nome, bytes) in &todos {
            let (p, comp) = oz_ponte::ler_arquivo(bytes.as_bytes()).unwrap();
            let c = p.comp(comp).unwrap();
            let dur = Tick(c.duration.0);
            let mapa = MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: dur };
            let t = Tick(dur.0 / 2);
            let n = c.layers.len();
            if faixas(&p, comp, &mapa).len() != n {
                problemas.push(format!("{nome}: nem toda camada aparece na lista"));
            }
            let recortes: Vec<_> = c.layers.iter().filter_map(|l| l.track_matte.map(|m| m.layer)).collect();
            for (i, l) in c.layers.iter().enumerate() {
                if l.switches.locked {
                    problemas.push(format!("{nome}: \"{}\" travada", l.name));
                }
                if !l.switches.video && !recortes.contains(&l.id) {
                    problemas.push(format!("{nome}: \"{}\" escondida sem ser recorte", l.name));
                }
                let mut q = p.clone();
                if let Some(mut tx) = oz_ponte::criar::ler_texto(&q, comp, i) {
                    tx.texto = "TROCADO".into();
                    if !oz_ponte::criar::escrever_texto(&mut q, comp, i, &tx) || oz_ponte::criar::ler_texto(&q, comp, i).map(|x| x.texto) != Some("TROCADO".into()) {
                        problemas.push(format!("{nome}: texto de \"{}\" não troca", l.name));
                    }
                }
                let mut q = p.clone();
                if let Some(mut f) = oz_ponte::formas::ler_forma(&q, comp, i)
                    && f.tipo != oz_ponte::formas::TipoForma::Desenho
                {
                    f.largura += 10.0;
                    f.cor = [0.1, 0.2, 0.3, 1.0];
                    if !oz_ponte::formas::escrever_forma(&mut q, comp, i, &f) || oz_ponte::formas::ler_forma(&q, comp, i).map(|x| x.cor) != Some(f.cor) {
                        problemas.push(format!("{nome}: forma \"{}\" não muda", l.name));
                    }
                }
                let tem_efeito = l.effects().is_some_and(|e| !e.children.is_empty());
                if tem_efeito && oz_ponte::efeitos::listar(&p, comp, i, &mapa, t).is_empty() {
                    problemas.push(format!("{nome}: efeitos de \"{}\" não aparecem", l.name));
                }
            }
            // keyframes aparecem e andam
            let f = faixas(&p, comp, &mapa);
            if let Some((i, k)) = f.iter().enumerate().find_map(|(i, x)| x.keyframes.first().map(|k| (i, *k))) {
                let mut q = p.clone();
                if mover_keyframes(&mut q, comp, i, &mapa, k, Tick(k.0 + filmcraft_time::TICKS_PER_SECOND / 30)) == 0 {
                    problemas.push(format!("{nome}: keyframe não anda"));
                }
            }
        }
        assert!(problemas.is_empty(), "presets com partes não editáveis:
{}", problemas.join("
"));
    }

    #[test]
    fn corte_de_luz_trocar_o_titulo_troca_as_letras_do_brilho() {
        let b = presets().into_iter().find(|(n, _)| *n == "Corte de Luz").unwrap().1;
        let (mut p, comp) = oz_ponte::ler_arquivo(b.as_bytes()).unwrap();
        let idx = |p: &effectcraft_project::Project, n: &str| p.comp(comp).unwrap().layers.iter().position(|l| l.name == n).unwrap();
        let (t, b2) = (idx(&p, "Título"), idx(&p, "Letras do brilho"));
        let mut tx = oz_ponte::criar::ler_texto(&p, comp, t).unwrap();
        tx.texto = "NOVO".into();
        oz_ponte::criar::escrever_texto(&mut p, comp, t, &tx);
        assert_eq!(oz_ponte::criar::ler_texto(&p, comp, b2).unwrap().texto, "NOVO");
    }
}
