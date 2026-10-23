//! Ponte do OZ Design entre os quatro motores (Fase 0, teste de junção).
//!
//! Um [`Documento`] guarda uma sessão de cada motor: Vetor (VectorCraft), Páginas
//! (DesignCraft), Apresentação (DeckCraft) e Telas (FigCraft). A peça desenhada no Vetor entra
//! nas outras abas como Smart Object: um arquivo SVG vinculado na pasta do documento. Quando a
//! peça muda, [`Documento::atualizar`] grava o SVG de novo e troca a peça em todo lugar onde
//! ela foi colocada, no mesmo lugar e tamanho. Na exportação ela continua vetor.
//!
//! Na Apresentação a peça vai em EMF, não em SVG: o DeckCraft ainda não desenha SVG (lacuna 4
//! do `docs/gaps.md` deles) e EMF é o vetor que o PowerPoint lê melhor. O comando de inserir
//! imagem do DeckCraft recusa EMF (só aceita o que vem dentro de um `.pptx`), então a ponte
//! insere a peça em PNG para criar a imagem no lugar certo e troca o conteúdo por EMF no modelo.
//!
//! Tudo passa pelos comandos dos motores (`Session::execute`), os mesmos que os botões deles
//! usam; os nomes dos comandos estão em `docs/arquitetura-design.md`.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde_json::{Value, json};

pub type Resultado<T> = Result<T, String>;

/// Tamanho do slide (pontos, 16:9 como o PowerPoint).
pub const SLIDE: [f64; 2] = [960.0, 540.0];

/// Uma das quatro abas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aba {
    Vetor,
    Paginas,
    Apresentacao,
    Telas,
}

/// Onde uma peça foi colocada (ids são os do motor daquela aba).
#[derive(Clone, Debug, PartialEq)]
enum Lugar {
    Paginas { id: Value, asset: Value },
    Apresentacao { id: Value },
    Telas { id: Value, x: f64, y: f64 },
}

pub struct Documento {
    pasta: PathBuf,
    pub vetor: vectorcraft_engine::Session,
    pub paginas: designcraft_engine::Session,
    pub apresentacao: deckcraft_engine::Session,
    pub telas: figcraft_engine::Session,
    /// O frame (tela de celular) da aba Telas.
    tela: Value,
    lugares: Vec<Lugar>,
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn de_b64(v: &Value, chave: &str) -> Resultado<Vec<u8>> {
    let s = v[chave].as_str().ok_or_else(|| format!("resposta sem `{chave}`: {v}"))?;
    base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(|e| e.to_string())
}

fn texto(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

impl Documento {
    /// Documento novo: peça de `largura` × `altura` pontos no Vetor, uma página (carta, o padrão do
    /// motor), um slide 16:9 em branco e uma tela de celular (390 × 844).
    /// `pasta` guarda os arquivos vinculados das peças.
    pub fn novo(pasta: &Path, largura: f64, altura: f64) -> Resultado<Self> {
        std::fs::create_dir_all(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
        let mut d = Documento {
            pasta: pasta.to_path_buf(),
            vetor: vectorcraft_engine::Session::new(),
            paginas: designcraft_engine::Session::new(),
            apresentacao: deckcraft_engine::Session::new(),
            telas: figcraft_engine::Session::new(),
            tela: Value::Null,
            lugares: vec![],
        };
        d.executar(Aba::Vetor, "file.new", json!({"width": largura, "height": altura}))?;
        d.executar(Aba::Paginas, "file.new", json!({"pages": 1}))?;
        d.executar(Aba::Apresentacao, "file.new", json!({"blank": true, "size": SLIDE}))?;
        d.executar(Aba::Apresentacao, "slide.new", json!({"layout": "blank"}))?;
        d.executar(Aba::Telas, "file.new", json!({"name": "Telas"}))?;
        d.tela =
            d.executar(Aba::Telas, "frame.create", json!({"x": 0, "y": 0, "width": 390, "height": 844, "name": "Tela"}))?["id"].clone();
        Ok(d)
    }

    /// Roda um comando do motor da aba.
    pub fn executar(&mut self, aba: Aba, comando: &str, params: Value) -> Resultado<Value> {
        let r = match aba {
            Aba::Vetor => self.vetor.execute(comando, &params).map_err(|e| format!("{e:?}")),
            Aba::Paginas => self.paginas.execute(comando, &params).map_err(|e| format!("{e:?}")),
            Aba::Apresentacao => self.apresentacao.execute(comando, &params).map_err(|e| format!("{e:?}")),
            Aba::Telas => self.telas.execute(comando, &params).map_err(|e| format!("{e:?}")),
        };
        r.map_err(|e| format!("{aba:?} {comando}: {e}"))
    }

    /// Arquivo vinculado da peça (o Smart Object em disco).
    pub fn arquivo_peca(&self) -> PathBuf {
        self.pasta.join("peca.svg")
    }

    /// Grava a peça do Vetor em SVG no arquivo vinculado e devolve os bytes.
    fn gravar_peca(&mut self) -> Resultado<Vec<u8>> {
        let caminho = self.arquivo_peca();
        let r = self.executar(Aba::Vetor, "document.export", json!({"format": "svg"}))?;
        let svg = de_b64(&r, "dataBase64")?;
        std::fs::write(&caminho, &svg).map_err(|e| format!("{}: {e}", caminho.display()))?;
        Ok(svg)
    }

    /// Coloca a peça numa página, vinculada ao arquivo (painel de vínculos do motor).
    pub fn colocar_em_paginas(&mut self, x: f64, y: f64, largura: f64) -> Resultado<()> {
        self.gravar_peca()?;
        let caminho = texto(&self.arquivo_peca());
        let r = self.executar(Aba::Paginas, "file.place", json!({"path": caminho, "x": x, "y": y, "width": largura, "link": true}))?;
        self.lugares.push(Lugar::Paginas { id: r["id"].clone(), asset: r["asset"].clone() });
        Ok(())
    }

    /// A peça em EMF, para a Apresentação.
    fn peca_emf(&mut self) -> Resultado<Vec<u8>> {
        de_b64(&self.executar(Aba::Vetor, "document.export", json!({"format": "emf"}))?, "dataBase64")
    }

    /// Coloca a peça no slide, em `[x, y, largura, altura]` (pontos), como imagem vetorial (EMF).
    pub fn colocar_na_apresentacao(&mut self, retangulo: [f64; 4]) -> Resultado<()> {
        self.gravar_peca()?;
        let png = self.png_vetor()?;
        let r = self.executar(Aba::Apresentacao, "insert.picture", json!({"data": b64(&png), "name": "peca.png", "rect": retangulo}))?;
        let id = r.get("id").cloned().or_else(|| r["ids"].get(0).cloned()).ok_or_else(|| format!("insert.picture sem id: {r}"))?;
        self.trocar_por_emf(&id)?;
        self.lugares.push(Lugar::Apresentacao { id });
        Ok(())
    }

    /// Troca o conteúdo da imagem `id` do slide pela peça em EMF (um passo do desfazer).
    fn trocar_por_emf(&mut self, id: &Value) -> Resultado<()> {
        let emf = self.peca_emf()?;
        let alvo = deckcraft_model::ShapeId(
            id.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| format!("id de imagem inválido: {id}"))?,
        );
        self.apresentacao
            .edit(|p, _| {
                let media = p
                    .add_media("peca.emf", "image/x-emf", emf)
                    .ok_or_else(|| deckcraft_engine::EngineError::Other("sem espaço para a mídia".into()))?;
                for slide in p.slides.iter_mut() {
                    if let Some(forma) = std::sync::Arc::make_mut(slide).shape_mut(alvo)
                        && let deckcraft_model::ShapeKind::Picture { fill } = &mut forma.kind
                    {
                        fill.media = media;
                        return Ok(());
                    }
                }
                Err(deckcraft_engine::EngineError::Other(format!("imagem {alvo} não está em nenhum slide")))
            })
            .map_err(|e| format!("Apresentacao trocar por EMF: {e}"))
    }

    /// Coloca a peça dentro da tela, em `x`, `y` (canto de cima à esquerda), como vetor.
    pub fn colocar_em_telas(&mut self, x: f64, y: f64) -> Resultado<()> {
        let svg = self.gravar_peca()?;
        let id = self.importar_em_telas(&svg, x, y)?;
        self.lugares.push(Lugar::Telas { id, x, y });
        Ok(())
    }

    fn importar_em_telas(&mut self, svg: &[u8], x: f64, y: f64) -> Resultado<Value> {
        let r = self.executar(Aba::Telas, "file.import", json!({"data": b64(svg), "name": "peca.svg", "x": x, "y": y}))?;
        let id = r["id"].clone();
        let tela = self.tela.clone();
        self.executar(Aba::Telas, "node.reparent", json!({"ids": [id], "parent": tela}))?;
        Ok(id)
    }

    /// A peça mudou no Vetor: grava o arquivo vinculado e troca a peça em todo lugar onde foi
    /// colocada, no mesmo lugar e tamanho. Devolve quantos lugares foram atualizados.
    pub fn atualizar(&mut self) -> Resultado<usize> {
        let svg = self.gravar_peca()?;
        let lugares = std::mem::take(&mut self.lugares);
        let mut novos = Vec::with_capacity(lugares.len());
        for lugar in lugares {
            match lugar {
                Lugar::Paginas { id, asset } => {
                    self.executar(Aba::Paginas, "links.update", json!({"asset": asset}))?;
                    novos.push(Lugar::Paginas { id, asset });
                }
                Lugar::Apresentacao { id } => {
                    self.trocar_por_emf(&id)?;
                    novos.push(Lugar::Apresentacao { id });
                }
                Lugar::Telas { id, x, y } => {
                    // O FigCraft importa SVG como camadas editáveis, sem vínculo: troca pela nova.
                    self.executar(Aba::Telas, "edit.delete", json!({"ids": [id]}))?;
                    let id = self.importar_em_telas(&svg, x, y)?;
                    novos.push(Lugar::Telas { id, x, y });
                }
            }
        }
        let n = novos.len();
        self.lugares = novos;
        Ok(n)
    }

    /// Peça do Vetor em PNG (1 px por ponto).
    pub fn png_vetor(&mut self) -> Resultado<Vec<u8>> {
        de_b64(&self.executar(Aba::Vetor, "document.export", json!({"format": "png"}))?, "dataBase64")
    }

    /// Páginas em PDF (para gráfica).
    pub fn pdf_paginas(&mut self) -> Resultado<Vec<u8>> {
        de_b64(&self.executar(Aba::Paginas, "file.exportPdf", json!({}))?, "base64")
    }

    /// Primeira página em PNG, a partir do PDF exportado (`lado` = maior lado em pixels).
    pub fn png_paginas(&mut self, lado: u32) -> Resultado<Vec<u8>> {
        let pdf = self.pdf_paginas()?;
        designcraft_render::pdf_page_png(&pdf, 0, lado, &[], None).ok_or_else(|| "PDF das páginas não virou imagem".to_string())
    }

    /// Apresentação em `.pptx`.
    pub fn pptx(&mut self) -> Resultado<Vec<u8>> {
        de_b64(&self.executar(Aba::Apresentacao, "file.saveBytes", json!({"format": "pptx"}))?, "data")
    }

    /// Primeiro slide em PNG (o motor grava em arquivo; fica na pasta do documento).
    pub fn png_slide(&mut self) -> Resultado<Vec<u8>> {
        let caminho = self.pasta.join("slide-1.png");
        self.executar(Aba::Apresentacao, "file.export", json!({"path": texto(&caminho), "format": "png", "slide": 0}))?;
        std::fs::read(&caminho).map_err(|e| format!("{}: {e}", caminho.display()))
    }

    /// A tela em PNG (1 px por ponto).
    pub fn png_tela(&mut self) -> Resultado<Vec<u8>> {
        let tela = self.tela.clone();
        de_b64(&self.executar(Aba::Telas, "file.export", json!({"ids": [tela], "format": "png", "scale": 1}))?, "data")
    }

    /// A tela em PDF.
    pub fn pdf_tela(&mut self) -> Resultado<Vec<u8>> {
        let tela = self.tela.clone();
        de_b64(&self.executar(Aba::Telas, "file.export", json!({"ids": [tela], "format": "pdf"}))?, "data")
    }
}

/// Imagem decodificada em RGBA 8 bits (para os testes conferirem cores).
pub struct Imagem {
    pub largura: u32,
    pub altura: u32,
    pub rgba: Vec<u8>,
}

impl Imagem {
    pub fn de_png(bytes: &[u8]) -> Resultado<Self> {
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
        let mut leitor = dec.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; leitor.output_buffer_size().ok_or("PNG grande demais")?];
        let info = leitor.next_frame(&mut buf).map_err(|e| e.to_string())?;
        buf.truncate(info.buffer_size());
        let canais = buf.len() / (info.width as usize * info.height as usize);
        let rgba = match canais {
            4 => buf,
            2 => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
            n => return Err(format!("PNG com {n} canais")),
        };
        Ok(Imagem { largura: info.width, altura: info.height, rgba })
    }

    /// Cor em `x`, `y` como frações (0..1) da largura e da altura.
    pub fn cor(&self, fx: f64, fy: f64) -> [u8; 4] {
        let x = ((fx * self.largura as f64) as u32).min(self.largura - 1) as usize;
        let y = ((fy * self.altura as f64) as u32).min(self.altura - 1) as usize;
        let i = (y * self.largura as usize + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }
}

#[cfg(test)]
mod tests;
