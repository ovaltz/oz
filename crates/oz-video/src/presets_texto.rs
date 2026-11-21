//! Pack embutido "OZ Textos": textos animados prontos (kinetic typography), seções 5, 6 e 7 de
//! `docs/estudos/repertorio-motion.md`. Cada preset é um motion de texto Full HD, 30 fps, 4 s, com
//! entrada e saída, feito com o animador por parte (letra, palavra, linha), mola, máscaras e
//! efeitos do motor. Tudo continua editável: texto, fonte, cor, tamanho, keyframes.
//!
//! Tempos em quadros (30 fps), posições em pixels do Full HD; `y` dos textos é a linha de base.

use effectcraft_project::keyframe::{Interp, Keyframe, Value, easy_ease};
use effectcraft_project::{ItemId as EcItemId, Project as EcProject, Property, build, build::Ids};
use effectcraft_time::{TICKS_PER_SECOND, Tick};
use oz_ponte::animador_texto::{self, Config, CurvaParte, Efeito, Ordem, Partes, Unidade};
use oz_ponte::criar::{self, Alinhamento, Sombra};
use oz_ponte::formas::{self, TipoForma};
use oz_ponte::mola::Mola;
use oz_ponte::{efeitos, mascaras};

pub const NOME_PACK: &str = "OZ Textos";
const FPS: f64 = 30.0;
const W: f64 = 1920.0;
const H: f64 = 1080.0;
/// Duração de cada preset (4 s).
const TOTAL: f64 = 120.0;

const BRANCO: [f32; 4] = [0.97, 0.97, 0.97, 1.0];
const PRETO: [f32; 4] = [0.06, 0.06, 0.07, 1.0];
const CINZA: [f32; 4] = [0.72, 0.72, 0.74, 1.0];
const ACENTO: [f32; 4] = [0.96, 0.65, 0.14, 1.0];
const SOMBRA: Sombra = Sombra { cor: [0.0, 0.0, 0.0, 1.0], opacidade: 45.0, direcao: 135.0, distancia: 3.0, suavidade: 12.0 };

#[derive(Clone, Copy)]
enum V {
    P(f64, f64),
    S(f64),
}

/// Como o valor anda até a próxima chave.
#[derive(Clone, Copy, PartialEq)]
enum C {
    Suave,
    Linear,
    /// Corte seco (pisca, glitch).
    Seco,
}

fn tick(q: f64) -> Tick {
    Tick((q / FPS * TICKS_PER_SECOND as f64).round() as i64)
}

fn valor(atual: &Value, v: V) -> Value {
    match (atual, v) {
        (Value::Vec3([_, _, z]), V::P(a, b)) => Value::Vec3([a, b, *z]),
        (Value::Vec2(_), V::P(a, b)) => Value::Vec2([a, b]),
        (_, V::S(a)) => Value::Scalar(a),
        (_, V::P(a, b)) => Value::Vec3([a, b, 0.0]),
    }
}

fn chaves_em(pr: &mut Property, chaves: &[(f64, V)], c: C) {
    pr.keys = chaves
        .iter()
        .map(|(q, v)| {
            let mut k = Keyframe::new(tick(*q), valor(&pr.value, *v));
            k.spatial_auto = false;
            match c {
                C::Suave => easy_ease(&mut k, true, true),
                C::Linear => {}
                C::Seco => {
                    k.in_interp = Interp::Hold;
                    k.out_interp = Interp::Hold;
                }
            }
            k
        })
        .collect();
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

/// Base do texto centralizado verticalmente em `cy`.
fn base(cy: f64, tam: f64) -> f64 {
    cy + tam * 0.35
}

/// Um motion em montagem (camadas achadas pelo nome).
struct Tx {
    p: EcProject,
    comp: EcItemId,
}

impl Tx {
    fn novo() -> Tx {
        let (p, comp) = formas::motion_forma(1920, 1080, (30, 1), TOTAL / FPS, TipoForma::Retangulo);
        Tx { p, comp }
    }

    fn i(&self, nome: &str) -> usize {
        self.p.comp(self.comp).and_then(|c| c.layers.iter().position(|l| l.name == nome)).unwrap_or_else(|| panic!("camada {nome}"))
    }

    fn prop(&mut self, nome: &str, cam: &str) -> &mut Property {
        let i = self.i(nome);
        self.p.comp_mut(self.comp).unwrap().layers[i].props.prop_mut(cam).unwrap_or_else(|| panic!("{nome}: {cam}"))
    }

    fn preparar(&mut self, nome: &str, x: f64, y: f64) {
        criar::renomear_camada(&mut self.p, self.comp, 0, nome);
        for (cam, v) in [("transform/position", V::P(x, y)), ("transform/scale", V::P(100.0, 100.0)), ("transform/rotation", V::S(0.0)), ("transform/opacity", V::S(100.0))] {
            let pr = self.prop(nome, cam);
            pr.keys.clear();
            pr.value = valor(&pr.value, v);
        }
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

    fn sombra(&mut self, nome: &str) {
        let i = self.i(nome);
        criar::escrever_sombra(&mut self.p, self.comp, i, Some(SOMBRA));
    }

    fn ret(&mut self, nome: &str, tam: [f64; 2], raio: f64, cor: [f32; 4], x: f64, y: f64) {
        formas::adicionar_forma(&mut self.p, self.comp, TipoForma::Retangulo).unwrap();
        let mut f = formas::ler_forma(&self.p, self.comp, 0).unwrap();
        (f.largura, f.altura, f.arredondamento, f.cor) = (tam[0], tam[1], raio, cor);
        formas::escrever_forma(&mut self.p, self.comp, 0, &f);
        self.preparar(nome, x, y);
    }

    /// Âncora (em relação à origem) mantendo o lugar na tela.
    fn ancora(&mut self, nome: &str, ax: f64, ay: f64) {
        let pr = self.prop(nome, "transform/anchor");
        pr.value = valor(&pr.value, V::P(ax, ay));
        let pr = self.prop(nome, "transform/position");
        if let Value::Vec3([x, y, _]) | Value::Vec2([x, y]) = pr.value.clone() {
            pr.value = valor(&pr.value, V::P(x + ax, y + ay));
        }
    }

    fn pos(&mut self, nome: &str) -> (f64, f64) {
        match self.prop(nome, "transform/position").value.clone() {
            Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => (x, y),
            _ => (0.0, 0.0),
        }
    }

    fn anim(&mut self, nome: &str, prop: &str, chaves: &[(f64, V)], c: C) {
        let cam = caminho(prop);
        chaves_em(self.prop(nome, cam), chaves, c);
    }

    fn mola(&mut self, nome: &str, prop: &str, de: f64, mola: Mola) {
        let cam = caminho(prop);
        let ok = oz_ponte::mola::no_trecho(self.prop(nome, cam), tick(de), TICKS_PER_SECOND / 30, mola);
        assert!(ok, "mola em {nome}/{prop}");
    }

    fn por_parte(&mut self, nome: &str, de: f64, cfg: &Config) -> f64 {
        let i = self.i(nome);
        animador_texto::aplicar(&mut self.p, self.comp, i, tick(de), cfg).expect("animador por parte")
    }

    /// Saída padrão: some (e anda `dy`) nos últimos `n` quadros.
    fn saida(&mut self, nome: &str, n: f64, dy: f64) {
        let f = TOTAL;
        self.anim(nome, "opac", &[(f - n, V::S(100.0)), (f, V::S(0.0))], C::Suave);
        if dy.abs() > 0.0 {
            let (x, y) = self.pos(nome);
            self.anim(nome, "pos", &[(f - n, V::P(x, y)), (f, V::P(x, y + dy))], C::Suave);
        }
    }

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

    fn param_anim(&mut self, nome: &str, uid: u64, param: &str, chaves: &[(f64, V)], c: C) {
        chaves_em(self.param(nome, uid, param), chaves, c);
    }

    /// Máscara retangular no espaço da camada (fica parada enquanto o animador mexe as letras).
    fn mascara(&mut self, nome: &str, centro: [f64; 2], tam: [f64; 2]) {
        let i = self.i(nome);
        mascaras::adicionar_em(&mut self.p, self.comp, i, mascaras::FormaMascara::Retangulo, centro, tam).expect("máscara");
    }

    /// Animador extra só de espaçamento entre letras (tracking), na seleção inteira.
    fn tracking(&mut self, nome: &str, chaves: &[(f64, f64)]) {
        let mut proximo = self.p.next_id;
        let mut ids = Ids(&mut proximo);
        let mut props = build::text_anim_props(&mut ids, "tracking", false);
        let anim = {
            if let Some(pr) = props.iter_mut().find(|p| p.match_id == "tracking") {
                let v: Vec<(f64, V)> = chaves.iter().map(|(q, a)| (*q, V::S(*a))).collect();
                chaves_em(pr, &v, C::Suave);
            }
            build::text_animator(&mut ids, "Espaçamento", props)
        };
        self.p.next_id = proximo;
        let i = self.i(nome);
        let l = &mut self.p.comp_mut(self.comp).unwrap().layers[i];
        l.props.group_mut("text/animators").expect("animadores").children.push(anim.into());
    }

    /// Caixa do texto na tela no quadro `q` (esquerda, topo, direita, baixo).
    fn caixa(&self, nome: &str, q: f64) -> [f64; 4] {
        let i = self.i(nome);
        let caixas = oz_ponte::timeline_motion::caixas_camadas(&self.p, self.comp, tick(q));
        let c = caixas.into_iter().find(|(k, _)| *k == i).map(|(_, c)| c).expect("caixa do texto");
        let xs = c.iter().map(|p| p[0]);
        let ys = c.iter().map(|p| p[1]);
        [xs.clone().fold(f64::MAX, f64::min), ys.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max), ys.fold(f64::MIN, f64::max)]
    }

    fn fim(mut self) -> String {
        let n = self.p.comp(self.comp).map_or(0, |c| c.layers.len());
        criar::apagar_camada(&mut self.p, self.comp, n - 1);
        oz_ponte::camadas::limpar_referencias(&mut self.p, self.comp);
        oz_ponte::escrever_arquivo(&self.p, self.comp)
    }
}

fn cfg(u: Unidade, e: Efeito, partes: Partes, atraso: f64, duracao: f64, ordem: Ordem, curva: CurvaParte) -> Config {
    let mut c = Config::novo(u, e);
    (c.partes, c.atraso, c.duracao, c.ordem, c.curva) = (partes, atraso, duracao, ordem, curva);
    c
}

fn titulo(t: &mut Tx, txt: &str, tam: f64, estilo: &str) {
    t.texto("Título", txt, tam, BRANCO, estilo, Alinhamento::Centro, W / 2.0, base(H / 2.0, tam));
    t.sombra("Título");
}

// ------------------------------------------------------------------ por letra

/// Letras sobem uma a uma com um leve desfoque; o título sai subindo.
fn cascata_subindo() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "SUBINDO", 150.0, "Bold");
    t.mudar_texto("Título", |x| x.espacamento = 20.0);
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Subir, Partes { opacidade: 0.0, y: 0.7, desfoque: 0.06, ..Partes::NADA }, 2.0, 14.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, -40.0);
    t.fim()
}

/// Máquina de escrever com cursor piscando que acompanha o fim do texto.
fn maquina_de_escrever() -> String {
    let mut t = Tx::novo();
    let tam = 84.0;
    let x0 = W * 0.18;
    let y = base(H / 2.0, tam);
    t.texto("Texto", "digitando agora...", tam, BRANCO, "Medium", Alinhamento::Esquerda, x0, y);
    let total = t.por_parte("Texto", 6.0, &cfg(Unidade::Letra, Efeito::MaquinaDeEscrever, Partes { opacidade: 0.0, ..Partes::NADA }, 3.0, 0.5, Ordem::Esquerda, CurvaParte::Linear));
    let [_, topo, dir, baixo] = t.caixa("Texto", TOTAL - 20.0);
    let alt = (baixo - topo).max(tam * 0.8);
    t.ret("Cursor", [tam * 0.08, alt], 2.0, ACENTO, x0, (topo + baixo) / 2.0);
    // anda junto com a digitação, depois pisca
    let fim_digitar = 6.0 + total;
    t.anim("Cursor", "pos", &[(6.0, V::P(x0 + 8.0, (topo + baixo) / 2.0)), (fim_digitar, V::P(dir + 14.0, (topo + baixo) / 2.0))], C::Linear);
    let mut pisca = vec![(0.0, V::S(100.0))];
    let mut q = fim_digitar;
    let mut aceso = false;
    while q < TOTAL - 12.0 {
        pisca.push((q, V::S(if aceso { 100.0 } else { 0.0 })));
        aceso = !aceso;
        q += 8.0;
    }
    t.anim("Cursor", "opac", &pisca, C::Seco);
    t.saida("Texto", 10.0, 0.0);
    t.fim()
}

/// Letras caem do alto e a linha inteira quica ao assentar.
fn letras_caindo() -> String {
    let mut t = Tx::novo();
    let tam = 150.0;
    titulo(&mut t, "QUIQUE", tam, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Subir, Partes { opacidade: 0.0, y: -1.6, ..Partes::NADA }, 2.5, 10.0, Ordem::Aleatoria, CurvaParte::Linear));
    let (x, y) = t.pos("Título");
    t.anim("Título", "pos", &[(18.0, V::P(x, y + 18.0)), (30.0, V::P(x, y))], C::Suave);
    t.mola("Título", "pos", 18.0, Mola::QUIQUE);
    t.anim("Título", "opac", &[(TOTAL - 10.0, V::S(100.0)), (TOTAL, V::S(0.0))], C::Suave);
    t.fim()
}

/// Cada letra gira e cresce do zero.
fn letras_girando() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "GIRANDO", 140.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Escalar, Partes { opacidade: 0.0, escala: 0.0, rotacao: -180.0, ..Partes::NADA }, 2.0, 14.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.anim("Título", "esc", &[(TOTAL - 10.0, V::P(100.0, 100.0)), (TOTAL, V::P(80.0, 80.0))], C::Suave);
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// As letras entram em foco uma depois da outra.
fn foco_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Em foco", 150.0, "SemiBold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Desfocar, Partes { opacidade: 0.0, desfoque: 0.3, escala: 120.0, ..Partes::NADA }, 2.0, 16.0, Ordem::Esquerda, CurvaParte::Suave));
    let i = t.efeito("Título", "ec.blur.gaussian");
    t.param_anim("Título", i, "blurriness", &[(TOTAL - 12.0, V::S(0.0)), (TOTAL, V::S(40.0))], C::Suave);
    t.saida("Título", 12.0, 0.0);
    t.fim()
}

/// Cada letra cresce com mola e o título inteiro balança ao chegar.
fn mola_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "ELÁSTICO", 140.0, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Escalar, Partes { opacidade: 0.0, escala: 20.0, y: 0.3, ..Partes::NADA }, 1.5, 8.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.anim("Título", "esc", &[(4.0, V::P(80.0, 80.0)), (16.0, V::P(100.0, 100.0))], C::Suave);
    t.mola("Título", "esc", 4.0, Mola::ELASTICA);
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Letras aparecem do meio para as pontas.
fn do_centro() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "DO CENTRO", 140.0, "Bold");
    t.mudar_texto("Título", |x| x.espacamento = 30.0);
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Escalar, Partes { opacidade: 0.0, escala: 40.0, ..Partes::NADA }, 3.0, 12.0, Ordem::Centro, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.anim("Título", "esc", &[(TOTAL - 10.0, V::P(100.0, 100.0)), (TOTAL, V::P(110.0, 110.0))], C::Suave);
    t.fim()
}

/// Letras em ordem aleatória, tortas e deslocadas, até a palavra se arrumar.
fn embaralhar() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "EMBARALHA", 140.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Subir, Partes { opacidade: 0.0, y: 0.5, rotacao: 60.0, escala: 140.0, ..Partes::NADA }, 2.5, 10.0, Ordem::Aleatoria, CurvaParte::Chegada));
    t.saida("Título", 8.0, 0.0);
    t.fim()
}

// ------------------------------------------------------------------ por palavra

/// Cada palavra estoura de pequena, com mola na frase.
fn palavra_pop() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Cada palavra um pop", 110.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Escalar, Partes { opacidade: 0.0, escala: 30.0, ..Partes::NADA }, 5.0, 8.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.anim("Título", "esc", &[(2.0, V::P(92.0, 92.0)), (14.0, V::P(100.0, 100.0))], C::Suave);
    t.mola("Título", "esc", 2.0, Mola::POP);
    t.saida("Título", 10.0, 30.0);
    t.fim()
}

/// Três palavras, uma por linha, entrando alternadas pela esquerda e pela direita.
fn palavras_alternadas() -> String {
    let mut t = Tx::novo();
    let tam = 120.0;
    let palavras = ["ENTRA", "PELOS", "LADOS"];
    for (k, p) in palavras.iter().enumerate() {
        let y = base(H / 2.0 + (k as f64 - 1.0) * tam * 1.1, tam);
        let nome = format!("Palavra {}", k + 1);
        t.texto(&nome, p, tam, if k == 1 { ACENTO } else { BRANCO }, "Black", Alinhamento::Centro, W / 2.0, y);
        t.sombra(&nome);
        let lado = if k % 2 == 0 { -1.0 } else { 1.0 };
        let de = 4.0 + k as f64 * 5.0;
        t.anim(&nome, "pos", &[(de, V::P(W / 2.0 + lado * 700.0, y)), (de + 14.0, V::P(W / 2.0, y))], C::Suave);
        t.anim(&nome, "opac", &[(de, V::S(0.0)), (de + 6.0, V::S(100.0)), (TOTAL - 12.0 + k as f64 * 2.0, V::S(100.0)), (TOTAL - 4.0 + k as f64 * 2.0, V::S(0.0))], C::Suave);
        let i = t.i(&nome);
        let cfg_borrao = oz_ponte::camadas::ler(&t.p, t.comp, i).map(|mut c| {
            c.desfoque_movimento = true;
            c
        });
        if let Some(c) = cfg_borrao {
            oz_ponte::camadas::escrever(&mut t.p, t.comp, i, &c);
        }
    }
    if let Some(c) = t.p.comp_mut(t.comp) {
        c.enable_motion_blur = true;
    }
    t.fim()
}

/// Frase e uma palavra em destaque: a caixa cresce da esquerda e a palavra aparece por cima.
fn caixa_no_destaque() -> String {
    let mut t = Tx::novo();
    let tam = 96.0;
    let y1 = base(H / 2.0 - tam * 0.6, tam);
    let y2 = base(H / 2.0 + tam * 0.75, tam);
    t.texto("Frase", "isso aqui é", tam, BRANCO, "SemiBold", Alinhamento::Centro, W / 2.0, y1);
    t.sombra("Frase");
    t.por_parte("Frase", 0.0, &cfg(Unidade::Palavra, Efeito::Subir, Partes { opacidade: 0.0, y: 0.5, ..Partes::NADA }, 4.0, 10.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.texto("Destaque", "IMPORTANTE", tam, PRETO, "Black", Alinhamento::Centro, W / 2.0, y2);
    let [esq, topo, dir, baixo] = t.caixa("Destaque", 60.0);
    let (lw, lh) = (dir - esq + 48.0, baixo - topo + 28.0);
    t.ret("Caixa", [lw, lh], 8.0, ACENTO, (esq + dir) / 2.0, (topo + baixo) / 2.0);
    // a caixa fica embaixo da palavra
    let k = t.i("Caixa");
    let d = t.i("Destaque");
    if let Some(c) = t.p.comp_mut(t.comp) {
        let l = c.layers.remove(k);
        c.layers.insert(d, l);
    }
    t.ancora("Caixa", -lw / 2.0, 0.0);
    t.anim("Caixa", "esc", &[(14.0, V::P(0.0, 100.0)), (26.0, V::P(100.0, 100.0)), (TOTAL - 12.0, V::P(100.0, 100.0)), (TOTAL - 2.0, V::P(0.0, 100.0))], C::Suave);
    t.anim("Destaque", "opac", &[(20.0, V::S(0.0)), (28.0, V::S(100.0)), (TOTAL - 14.0, V::S(100.0)), (TOTAL - 8.0, V::S(0.0))], C::Suave);
    t.anim("Frase", "opac", &[(TOTAL - 10.0, V::S(100.0)), (TOTAL, V::S(0.0))], C::Suave);
    t.fim()
}

/// Palavras sobem com mola, uma depois da outra.
fn palavras_em_mola() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "palavras com mola", 120.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Subir, Partes { opacidade: 0.0, y: 0.9, escala: 70.0, ..Partes::NADA }, 6.0, 12.0, Ordem::Esquerda, CurvaParte::Suave));
    let (x, y) = t.pos("Título");
    t.anim("Título", "pos", &[(6.0, V::P(x, y + 30.0)), (20.0, V::P(x, y))], C::Suave);
    t.mola("Título", "pos", 6.0, Mola::ELASTICA);
    t.saida("Título", 10.0, -30.0);
    t.fim()
}

// ------------------------------------------------------------------ por linha

/// Três linhas sobem de trás de uma máscara (degraus), cada uma na sua vez; saem subindo.
fn linhas_na_mascara() -> String {
    let mut t = Tx::novo();
    let tam = 100.0;
    let linhas = ["TRÊS LINHAS", "SAEM DA", "MÁSCARA"];
    for (k, txt) in linhas.iter().enumerate() {
        let y = base(H / 2.0 + (k as f64 - 1.0) * tam * 1.15, tam);
        let nome = format!("Linha {}", k + 1);
        t.texto(&nome, txt, tam, if k == 2 { ACENTO } else { BRANCO }, "Black", Alinhamento::Centro, W / 2.0, y);
        // máscara parada em volta da linha (espaço da camada: a origem é a linha de base)
        t.mascara(&nome, [0.0, -tam * 0.36], [W, tam * 1.05]);
        t.por_parte(&nome, k as f64 * 6.0, &cfg(Unidade::Linha, Efeito::Subir, Partes { y: 1.1, ..Partes::NADA }, 0.0, 14.0, Ordem::Esquerda, CurvaParte::Chegada));
        t.anim(&nome, "opac", &[(TOTAL - 10.0 + k as f64 * 2.0 - 4.0, V::S(100.0)), (TOTAL - 2.0 + k as f64 * 2.0 - 4.0, V::S(0.0))], C::Suave);
    }
    t.fim()
}

/// Linhas deslizam da esquerda, em degraus de 6 quadros, alinhadas à esquerda.
fn linhas_deslizando() -> String {
    let mut t = Tx::novo();
    let tam = 90.0;
    let x0 = W * 0.16;
    let linhas = ["Primeira linha", "a segunda vem depois", "e a terceira fecha"];
    for (k, txt) in linhas.iter().enumerate() {
        let y = base(H / 2.0 + (k as f64 - 1.0) * tam * 1.25, tam);
        let nome = format!("Linha {}", k + 1);
        t.texto(&nome, txt, tam, if k == 0 { BRANCO } else { CINZA }, if k == 0 { "Bold" } else { "Medium" }, Alinhamento::Esquerda, x0, y);
        t.sombra(&nome);
        let de = k as f64 * 6.0;
        t.anim(&nome, "pos", &[(de, V::P(x0 - 160.0, y)), (de + 16.0, V::P(x0, y)), (TOTAL - 14.0 + k as f64 * 2.0, V::P(x0, y)), (TOTAL - 4.0 + k as f64 * 2.0, V::P(x0 + 120.0, y))], C::Suave);
        t.anim(&nome, "opac", &[(de, V::S(0.0)), (de + 10.0, V::S(100.0)), (TOTAL - 12.0 + k as f64 * 2.0, V::S(100.0)), (TOTAL - 4.0 + k as f64 * 2.0, V::S(0.0))], C::Suave);
    }
    t.fim()
}

// ------------------------------------------------------------------ impacto

/// As letras se afastam devagar enquanto o título aparece (tracking abrindo).
fn tracking_abrindo() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "HORIZONTE", 120.0, "Medium");
    t.tracking("Título", &[(0.0, -60.0), (TOTAL, 380.0)]);
    t.anim("Título", "opac", &[(0.0, V::S(0.0)), (18.0, V::S(100.0)), (TOTAL - 14.0, V::S(100.0)), (TOTAL, V::S(0.0))], C::Suave);
    let b = t.efeito("Título", "ec.blur.gaussian");
    t.param_anim("Título", b, "blurriness", &[(0.0, V::S(30.0)), (18.0, V::S(0.0))], C::Suave);
    t.fim()
}

/// Título com glitch digital: entra e sai com picos de distorção e aberração de cor.
fn titulo_glitch() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "GLITCH", 170.0, "Black");
    let g = t.efeito("Título", "ec.vr.digitalglitch");
    t.param_anim("Título", g, "masterAmplitude", &[(0.0, V::S(100.0)), (8.0, V::S(70.0)), (12.0, V::S(0.0)), (50.0, V::S(0.0)), (52.0, V::S(60.0)), (55.0, V::S(0.0)), (TOTAL - 12.0, V::S(0.0)), (TOTAL - 6.0, V::S(90.0))], C::Seco);
    t.param_anim("Título", g, "distortionEvolution", &[(0.0, V::S(0.0)), (TOTAL, V::S(1440.0))], C::Linear);
    let c = t.efeito("Título", "ec.vr.chromaticaberrations");
    t.param_anim("Título", c, "aberrationRed", &[(0.0, V::S(30.0)), (12.0, V::S(4.0)), (TOTAL - 12.0, V::S(4.0)), (TOTAL - 6.0, V::S(30.0))], C::Seco);
    t.param_anim("Título", c, "aberrationBlue", &[(0.0, V::S(-30.0)), (12.0, V::S(-4.0)), (TOTAL - 12.0, V::S(-4.0)), (TOTAL - 6.0, V::S(-30.0))], C::Seco);
    t.anim("Título", "opac", &[(0.0, V::S(0.0)), (2.0, V::S(100.0)), (4.0, V::S(30.0)), (6.0, V::S(100.0)), (TOTAL - 6.0, V::S(100.0)), (TOTAL - 4.0, V::S(20.0)), (TOTAL - 2.0, V::S(80.0)), (TOTAL - 1.0, V::S(0.0))], C::Seco);
    t.fim()
}

/// Só o contorno aparece primeiro; depois o preenchimento enche a letra.
fn contorno_que_enche() -> String {
    let mut t = Tx::novo();
    let tam = 170.0;
    let y = base(H / 2.0, tam);
    t.texto("Preenchimento", "CONTORNO", tam, BRANCO, "Black", Alinhamento::Centro, W / 2.0, y);
    t.texto("Contorno", "CONTORNO", tam, [1.0, 1.0, 1.0, 0.0], "Black", Alinhamento::Centro, W / 2.0, y);
    t.mudar_texto("Contorno", |x| {
        x.contorno = 4.0;
        x.cor_contorno = BRANCO;
    });
    t.por_parte("Contorno", 0.0, &cfg(Unidade::Letra, Efeito::Aparecer, Partes { opacidade: 0.0, ..Partes::NADA }, 2.0, 8.0, Ordem::Esquerda, CurvaParte::Suave));
    // o preenchimento sobe de baixo para cima por dentro de uma máscara animada
    t.mascara("Preenchimento", [0.0, -tam * 0.36], [W, tam * 1.2]);
    let i = t.i("Preenchimento");
    let mapa = oz_ponte::timeline_motion::MapaTempo { inicio_clipe: filmcraft_time::Tick(0), corte_inicio: filmcraft_time::Tick(0), duracao: filmcraft_time::Tick(tick(TOTAL).0) };
    let ft = |q: f64| filmcraft_time::Tick(tick(q).0);
    mascaras::animar(&mut t.p, t.comp, i, 0, None, &mapa, ft(26.0), true);
    let baixo = effectcraft_project::keyframe::ShapePath::rect([0.0, tam * 0.3], W, 2.0);
    mascaras::escrever_caminho(&mut t.p, t.comp, i, 0, &mapa, ft(26.0), baixo);
    mascaras::escrever_caminho(&mut t.p, t.comp, i, 0, &mapa, ft(56.0), effectcraft_project::keyframe::ShapePath::rect([0.0, -tam * 0.36], W, tam * 1.2));
    mascaras::escrever_numero(&mut t.p, t.comp, i, 0, mascaras::NumeroMascara::Suavizar, &mapa, ft(0.0), 12.0);
    t.anim("Contorno", "opac", &[(TOTAL - 10.0, V::S(100.0)), (TOTAL, V::S(0.0))], C::Suave);
    t.anim("Preenchimento", "opac", &[(TOTAL - 10.0, V::S(100.0)), (TOTAL, V::S(0.0))], C::Suave);
    t.fim()
}

/// Letreiro de neon: brilho forte, acende piscando e falha antes de apagar.
fn neon_piscando() -> String {
    let mut t = Tx::novo();
    let tam = 150.0;
    t.texto("Neon", "neon", tam, [1.0, 0.55, 0.85, 1.0], "SemiBold", Alinhamento::Centro, W / 2.0, base(H / 2.0, tam));
    t.mudar_texto("Neon", |x| x.espacamento = 40.0);
    let g = t.efeito("Neon", "ec.stylize.glow");
    t.param_fixo("Neon", g, "threshold", V::S(20.0));
    t.param_fixo("Neon", g, "radius", V::S(60.0));
    t.param_anim("Neon", g, "intensity", &[(0.0, V::S(2.5)), (60.0, V::S(1.6)), (75.0, V::S(2.5))], C::Suave);
    t.anim(
        "Neon",
        "opac",
        &[(0.0, V::S(0.0)), (6.0, V::S(100.0)), (8.0, V::S(10.0)), (12.0, V::S(100.0)), (14.0, V::S(30.0)), (17.0, V::S(100.0)), (70.0, V::S(100.0)), (72.0, V::S(40.0)), (74.0, V::S(100.0)), (TOTAL - 10.0, V::S(100.0)), (TOTAL - 8.0, V::S(20.0)), (TOTAL - 6.0, V::S(90.0)), (TOTAL - 3.0, V::S(0.0))],
        C::Seco,
    );
    t.fim()
}

// ------------------------------------------------------------------ estilo Reels (curtos e diretos)

/// Glitch curto (picos de distorção e aberração de cor) na entrada e na saída.
fn glitch_curto(t: &mut Tx, nome: &str, ate: f64) {
    let g = t.efeito(nome, "ec.vr.digitalglitch");
    t.param_anim(nome, g, "masterAmplitude", &[(0.0, V::S(90.0)), (ate * 0.5, V::S(60.0)), (ate, V::S(0.0)), (TOTAL - 10.0, V::S(0.0)), (TOTAL - 5.0, V::S(80.0))], C::Seco);
    t.param_anim(nome, g, "distortionEvolution", &[(0.0, V::S(0.0)), (TOTAL, V::S(1440.0))], C::Linear);
    let c = t.efeito(nome, "ec.vr.chromaticaberrations");
    t.param_anim(nome, c, "aberrationRed", &[(0.0, V::S(24.0)), (ate, V::S(0.0)), (TOTAL - 10.0, V::S(0.0)), (TOTAL - 5.0, V::S(24.0))], C::Seco);
    t.param_anim(nome, c, "aberrationBlue", &[(0.0, V::S(-24.0)), (ate, V::S(0.0)), (TOTAL - 10.0, V::S(0.0)), (TOTAL - 5.0, V::S(-24.0))], C::Seco);
}

/// A frase inteira desliza da esquerda e assenta.
fn da_esquerda() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Vem da esquerda", 120.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Linha, Efeito::Aparecer, Partes { opacidade: 0.0, x: -4.0, ..Partes::NADA }, 0.0, 14.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Cada palavra chega da esquerda, uma depois da outra.
fn palavras_da_esquerda() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Uma palavra por vez", 110.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Aparecer, Partes { opacidade: 0.0, x: -1.2, ..Partes::NADA }, 5.0, 10.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Cada palavra sobe de baixo.
fn palavras_de_baixo() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Sobe palavra por palavra", 105.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Subir, Partes { opacidade: 0.0, y: 0.9, ..Partes::NADA }, 5.0, 10.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, -30.0);
    t.fim()
}

/// Letras surgem rápidas e fora de ordem, como um código sendo decifrado.
fn decodificar() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "DECIFRANDO", 140.0, "Bold");
    t.mudar_texto("Título", |x| x.espacamento = 15.0);
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Aparecer, Partes { opacidade: 0.0, escala: 160.0, ..Partes::NADA }, 1.5, 2.0, Ordem::Aleatoria, CurvaParte::Linear));
    let c = t.efeito("Título", "ec.vr.chromaticaberrations");
    t.param_anim("Título", c, "aberrationRed", &[(0.0, V::S(14.0)), (20.0, V::S(0.0))], C::Seco);
    t.saida("Título", 8.0, 0.0);
    t.fim()
}

/// Cada palavra sai do desfoque.
fn desfoque_por_palavra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Sai do desfoque", 115.0, "SemiBold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Desfocar, Partes { opacidade: 0.0, desfoque: 0.4, ..Partes::NADA }, 5.0, 12.0, Ordem::Esquerda, CurvaParte::Suave));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Cada letra chega grande e encolhe até o lugar.
fn escala_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "IMPACTO", 150.0, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Escalar, Partes { opacidade: 0.0, escala: 260.0, ..Partes::NADA }, 2.0, 8.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Letras aparecem fora de ordem com glitch.
fn glitch_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "GLITCH", 160.0, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Aparecer, Partes { opacidade: 0.0, x: 0.3, ..Partes::NADA }, 2.0, 1.0, Ordem::Aleatoria, CurvaParte::Linear));
    glitch_curto(&mut t, "Título", 16.0);
    t.saida("Título", 6.0, 0.0);
    t.fim()
}

/// Palavras entram uma a uma com glitch.
fn glitch_por_palavra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Erro no sistema", 120.0, "Bold");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Aparecer, Partes { opacidade: 0.0, x: -0.3, ..Partes::NADA }, 5.0, 1.0, Ordem::Esquerda, CurvaParte::Linear));
    glitch_curto(&mut t, "Título", 18.0);
    t.saida("Título", 6.0, 0.0);
    t.fim()
}

/// Letras acendem uma a uma, só na opacidade.
fn opacidade_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Acendendo", 140.0, "Medium");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Aparecer, Partes { opacidade: 0.0, ..Partes::NADA }, 2.0, 8.0, Ordem::Esquerda, CurvaParte::Suave));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Letras chegam esticadas na horizontal e encolhem até a forma certa.
fn esticar_por_letra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "ESTICA", 150.0, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Letra, Efeito::Escalar, Partes { opacidade: 0.0, largura: 450.0, ..Partes::NADA }, 2.0, 10.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Palavras chegam esticadas e se ajustam.
fn esticar_por_palavra() -> String {
    let mut t = Tx::novo();
    titulo(&mut t, "Estica cada palavra", 110.0, "Black");
    t.por_parte("Título", 0.0, &cfg(Unidade::Palavra, Efeito::Escalar, Partes { opacidade: 0.0, largura: 350.0, ..Partes::NADA }, 5.0, 10.0, Ordem::Esquerda, CurvaParte::Chegada));
    t.saida("Título", 10.0, 0.0);
    t.fim()
}

/// Os presets do pack, por letra, por palavra, por linha e de impacto.
pub fn presets() -> Vec<(&'static str, String)> {
    vec![
        ("Cascata Subindo", cascata_subindo()),
        ("Máquina de Escrever", maquina_de_escrever()),
        ("Letras Caindo", letras_caindo()),
        ("Letras Girando", letras_girando()),
        ("Foco por Letra", foco_por_letra()),
        ("Mola por Letra", mola_por_letra()),
        ("Do Centro", do_centro()),
        ("Embaralhar", embaralhar()),
        ("Palavra Pop", palavra_pop()),
        ("Palavras Alternadas", palavras_alternadas()),
        ("Caixa no Destaque", caixa_no_destaque()),
        ("Palavras em Mola", palavras_em_mola()),
        ("Linhas na Máscara", linhas_na_mascara()),
        ("Linhas Deslizando", linhas_deslizando()),
        ("Tracking Abrindo", tracking_abrindo()),
        ("Título Glitch", titulo_glitch()),
        ("Contorno que Enche", contorno_que_enche()),
        ("Neon Piscando", neon_piscando()),
        ("Da Esquerda", da_esquerda()),
        ("Palavras da Esquerda", palavras_da_esquerda()),
        ("Palavras de Baixo", palavras_de_baixo()),
        ("Decodificar", decodificar()),
        ("Desfoque por Palavra", desfoque_por_palavra()),
        ("Escala por Letra", escala_por_letra()),
        ("Glitch por Letra", glitch_por_letra()),
        ("Glitch por Palavra", glitch_por_palavra()),
        ("Opacidade por Letra", opacidade_por_letra()),
        ("Esticar por Letra", esticar_por_letra()),
        ("Esticar por Palavra", esticar_por_palavra()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn alfa(f: &oz_ponte::FonteMotion, q: f64) -> f32 {
        pixels(&quadro(f, q, 0.25)).chunks(4).map(|p| p[3]).sum()
    }

    #[test]
    fn pack_tem_16_ou_mais_e_cada_um_entra_fica_e_sai() {
        let todos = presets();
        assert!(todos.len() >= 16);
        let mut nomes: Vec<&str> = todos.iter().map(|(n, _)| *n).collect();
        nomes.dedup();
        assert_eq!(nomes.len(), todos.len(), "nomes únicos");
        for (nome, arq) in &todos {
            let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap();
            let c = p.comp(comp).unwrap();
            assert_eq!((c.width, c.height), (1920, 1080), "{nome}");
            assert!(c.layers.iter().any(|l| matches!(l.source, effectcraft_project::LayerSource::Text)), "{nome}: tem texto editável");
            let f = fonte(arq);
            let (cedo, meio, fim) = (alfa(&f, 0.0), alfa(&f, 75.0), alfa(&f, TOTAL - 0.5));
            assert!(meio > 50.0, "{nome}: aparece no meio ({meio})");
            assert!(cedo < meio * 0.7, "{nome}: tem entrada ({cedo} × {meio})");
            assert!(fim < meio * 0.5, "{nome}: tem saída ({fim} × {meio})");
        }
    }

    #[test]
    fn letras_aparecem_em_tempos_diferentes() {
        for nome in ["Cascata Subindo", "Máquina de Escrever", "Foco por Letra", "Mola por Letra"] {
            let arq = presets().into_iter().find(|(n, _)| *n == nome).unwrap().1;
            let f = fonte(&arq);
            let lado = |q: f64| {
                let fr = quadro(&f, q, 0.25);
                let w = fr.width as usize;
                let (mut e, mut d) = (0.0f32, 0.0f32);
                for (k, p) in pixels(&fr).chunks(4).enumerate() {
                    if (k % w) < w / 2 { e += p[3] } else { d += p[3] }
                }
                (e, d)
            };
            let (e, d) = lado(8.0);
            assert!(e > d * 1.5 + 1.0, "{nome}: a esquerda chega antes ({e} × {d})");
        }
    }

    #[test]
    fn linhas_na_mascara_ficam_presas_na_faixa() {
        let arq = presets().into_iter().find(|(n, _)| *n == "Linhas na Máscara").unwrap().1;
        let (p, comp) = oz_ponte::ler_arquivo(arq.as_bytes()).unwrap();
        for k in 0..3 {
            assert_eq!(mascaras::quantas(&p, comp, k), 1);
        }
        let f = fonte(&arq);
        // no quadro 2, a 1ª linha está subindo por dentro da máscara: nada abaixo da faixa
        assert!(alfa(&f, 2.0) < alfa(&f, 40.0) * 0.5);
    }

    #[test]
    fn pack_registrado_depois_do_oz_looks() {
        let r = std::env::temp_dir().join(format!("oz-video-packs-oztextos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        crate::packs::garantir_embutido(&r);
        let packs = crate::packs::listar(&r);
        let nomes: Vec<&str> = packs.iter().map(|p| p.nome.as_str()).collect();
        let looks = nomes.iter().position(|n| *n == crate::presets_motion::NOME_PACK_LOOKS).unwrap();
        assert_eq!(nomes.get(looks + 1), Some(&NOME_PACK));
        let pack = packs.iter().find(|p| p.nome == NOME_PACK).unwrap();
        assert!(pack.embutido());
        assert_eq!(pack.presets.len(), presets().len());
        let _ = std::fs::remove_dir_all(&r);
    }

    /// Imagens de conferência em C:\jtmp\presets_texto (`cargo test -p oz-video presets_texto_png -- --ignored`).
    #[test]
    #[ignore]
    fn presets_texto_png() {
        let pasta = std::path::Path::new(r"C:\jtmp\presets_texto");
        std::fs::create_dir_all(pasta).unwrap();
        for (nome, arq) in presets() {
            let f = fonte(&arq);
            for q in [6.0, 14.0, 40.0, 75.0, TOTAL - 5.0] {
                let fr = quadro(&f, q, 0.5);
                png(&pasta.join(format!("{nome} - q{q}.png")), fr.width as usize, fr.height as usize, pixels(&fr));
            }
        }
    }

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
                let fundo = 0.03;
                let a = px[i + 3].clamp(0.0, 1.0);
                for k in 0..3 {
                    cru.push(srgb(px[i + k] + fundo * (1.0 - a)));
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
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mut bloco = |tipo: &[u8; 4], dados: &[u8]| {
            out.extend((dados.len() as u32).to_be_bytes());
            let mut c = tipo.to_vec();
            c.extend(dados);
            out.extend(&c);
            out.extend(crc(&c).to_be_bytes());
        };
        let mut ihdr = (w as u32).to_be_bytes().to_vec();
        ihdr.extend((h as u32).to_be_bytes());
        ihdr.extend([8, 2, 0, 0, 0]);
        bloco(b"IHDR", &ihdr);
        bloco(b"IDAT", &z);
        bloco(b"IEND", &[]);
        std::fs::write(caminho, out).unwrap();
    }
}
