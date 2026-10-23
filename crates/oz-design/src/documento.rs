//! O documento aberto: a sessão do VectorCraft (aba Vetor) e o que a tela lê dela.
//!
//! Toda mudança passa pelos comandos do motor (`Session::execute`), os mesmos que entram no
//! desfazer. A árvore de camadas e a seleção vêm de `document.inspect`, guardadas por revisão
//! para não perguntar de novo a cada quadro.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{Value, json};
use vectorcraft_engine::Session;

pub type Resultado<T> = Result<T, String>;

/// Um objeto na árvore de camadas (camada, grupo ou forma).
#[derive(Clone, Debug, PartialEq)]
pub struct No {
    pub id: u64,
    pub nome: String,
    /// Tipo como o motor chama ("Rectangle", "Group", "Layer"...).
    pub tipo: String,
    pub visivel: bool,
    pub travado: bool,
    pub filhos: Vec<No>,
}

impl No {
    fn de(v: &Value) -> Option<No> {
        Some(No {
            id: v["id"].as_u64()?,
            nome: v["name"].as_str().unwrap_or_default().to_string(),
            tipo: v["kind"].as_str().unwrap_or_default().to_string(),
            visivel: v["visible"].as_bool().unwrap_or(true),
            travado: v["locked"].as_bool().unwrap_or(false),
            filhos: v["children"].as_array().map(|f| f.iter().filter_map(No::de).collect()).unwrap_or_default(),
        })
    }

    /// Nome para mostrar: o nome dado pela pessoa, ou o tipo em português.
    pub fn rotulo(&self) -> String {
        if self.nome.is_empty() || (self.nome.starts_with('<') && self.nome.ends_with('>')) {
            tipo_pt(&self.tipo).to_string()
        } else {
            self.nome.clone()
        }
    }
}

/// O tipo de objeto em português.
pub fn tipo_pt(tipo: &str) -> &str {
    match tipo {
        "Layer" => "Camada",
        "Group" => "Grupo",
        "Clip Group" => "Grupo com máscara",
        "Path" => "Caminho",
        "Compound Path" => "Caminho composto",
        "Rectangle" => "Retângulo",
        "Rounded Rectangle" => "Retângulo arredondado",
        "Ellipse" => "Elipse",
        "Polygon" => "Polígono",
        "Star" => "Estrela",
        "Line" => "Linha",
        "Type" | "Point Type" | "Area Type" => "Texto",
        "Image" => "Imagem",
        "Symbol" => "Símbolo",
        outro => outro,
    }
}

/// O que o painel de propriedades mostra do que está selecionado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selecao {
    pub ids: Vec<u64>,
    /// Caixa de tudo que está selecionado: x, y, largura, altura (pontos).
    pub caixa: Option<[f64; 4]>,
    /// Do primeiro objeto selecionado (ou das cores padrão de arte nova, sem seleção).
    pub preenchimento: Option<String>,
    pub contorno: Option<String>,
    /// As mesmas cores em CMYK (0 a 100), e se a cor foi feita em CMYK (senão é RGB convertida).
    pub preenchimento_cmyk: Option<([f64; 4], bool)>,
    pub contorno_cmyk: Option<([f64; 4], bool)>,
    pub espessura: f64,
    pub opacidade: f64,
    pub tipo: String,
    /// Modo de mesclagem ("Normal", "Multiply"...).
    pub mesclagem: String,
    /// Pontas, cantos, posição e tracejado do contorno (o `strokeOptions` do motor).
    pub contorno_opcoes: Value,
    /// Preenchimento em gradiente do primeiro selecionado.
    pub gradiente: Option<Gradiente>,
    /// Cantos do primeiro selecionado (raio em pontos, tipo: "round", "invertedRound" ou
    /// "chamfer"), quando ele tem cantos que se arredondam.
    pub cantos: Option<(f64, String)>,
    /// Efeitos ao vivo do primeiro selecionado, na ordem em que são aplicados.
    pub efeitos: Vec<crate::efeitos::Efeito>,
    /// Estilo do texto, quando o primeiro selecionado é texto.
    pub texto: Option<EstiloTexto>,
}

/// Um gradiente do jeito que o painel edita: tipo, ângulo e as cores ao longo dele.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradiente {
    pub radial: bool,
    pub angulo: f64,
    /// (posição 0..1, cor `#rrggbb`)
    pub paradas: Vec<(f32, String)>,
}

impl Gradiente {
    /// Parâmetros de `paint.setFill {gradient}`.
    pub fn params(&self) -> Value {
        json!({
            "kind": if self.radial { "radial" } else { "linear" },
            "angle": self.angulo,
            "stops": self.paradas.iter().map(|(o, c)| json!({"offset": o, "color": c})).collect::<Vec<_>>(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EstiloTexto {
    pub fonte: String,
    pub estilo: String,
    pub tamanho: f64,
    /// Espaçamento entre letras (milésimos de em).
    pub espacamento: f64,
}

/// Uma amostra de cor do documento.
#[derive(Clone, Debug, PartialEq)]
pub struct Amostra {
    pub nome: String,
    /// Cor sólida (`#rrggbb`); nenhuma = gradiente ou padrão.
    pub cor: Option<String>,
}

/// Estado lido do motor numa revisão.
#[derive(Clone, Debug, Default)]
pub struct Estado {
    pub revisao: u64,
    pub camadas: Vec<No>,
    pub selecao: Selecao,
    pub titulo: String,
    pub objetos: u64,
    pub amostras: Vec<Amostra>,
    /// Símbolos do documento: (nome, quantas cópias estão no desenho).
    pub simbolos: Vec<(String, u64)>,
    /// Documento em CMYK (gráfica) em vez de RGB (tela).
    pub cmyk: bool,
    /// Sangria em volta das pranchetas (pontos): em cima, embaixo, esquerda, direita.
    pub sangria: [f64; 4],
}

/// Como criar um documento novo. Medidas em pontos (1 px = 1 pt; 1 mm = 72/25,4 pt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NovoDoc {
    pub largura: f64,
    pub altura: f64,
    /// CMYK (gráfica) ou RGB (tela).
    pub cmyk: bool,
    /// Sangria dos quatro lados (o motor aceita até 72 pt, 25,4 mm).
    pub sangria: f64,
    /// Margem de segurança: vira quatro guias dentro da prancheta.
    pub margem: f64,
}

impl NovoDoc {
    /// Documento de tela: RGB, sem sangria nem margem.
    pub fn tela(largura: f64, altura: f64) -> Self {
        Self { largura, altura, cmyk: false, sangria: 0.0, margem: 0.0 }
    }
}

/// Milímetros → pontos.
pub fn mm(v: f64) -> f64 {
    v * 72.0 / 25.4
}

pub struct Documento {
    pub sessao: Session,
    /// Onde o `.ozdesign` está salvo (nenhum: ainda não foi salvo).
    pub caminho: Option<PathBuf>,
    /// O que a leitura de um arquivo de fora deixou de lado (fonte faltando, efeito sem par...).
    pub avisos: Vec<String>,
    estado: Estado,
}

impl Documento {
    /// Documento novo com uma prancheta de `largura` × `altura` pixels.
    pub fn novo(nome: &str, largura: f64, altura: f64) -> Resultado<Self> {
        Self::novo_com(nome, NovoDoc::tela(largura, altura))
    }

    pub fn novo_com(nome: &str, c: NovoDoc) -> Resultado<Self> {
        let mut sessao = Session::new();
        let params = json!({
            "name": nome,
            "width": c.largura,
            "height": c.altura,
            "units": "Pixels",
            "colorMode": if c.cmyk { "cmyk" } else { "rgb" },
            "bleed": c.sangria.clamp(0.0, 72.0),
        });
        sessao.execute("file.new", &params).map_err(|e| e.to_string())?;
        let mut d = Self::de_sessao(sessao, None);
        // A primeira camada com nome em português; não entra no desfazer.
        let camada = d.camadas().first().map(|c| c.id);
        if let Some(id) = camada {
            d.executar("layer.setProps", json!({"ids": [id], "name": "Camada 1"}))?;
            d.executar("artboard.setProps", json!({"index": 0, "name": "Prancheta 1"}))?;
            if c.margem > 0.0 {
                d.margens(0, c.margem)?;
            }
            d.executar("edit.clearHistory", json!({}))?;
            d.marcar_salvo();
        }
        Ok(d)
    }

    pub fn de_sessao(sessao: Session, caminho: Option<PathBuf>) -> Self {
        let mut d = Documento { sessao, caminho, avisos: vec![], estado: Estado { revisao: u64::MAX, ..Default::default() } };
        d.atualizar_estado();
        d
    }

    /// Roda um comando do motor.
    pub fn executar(&mut self, comando: &str, params: Value) -> Resultado<Value> {
        let r = self.sessao.execute(comando, &params).map_err(|e| format!("{comando}: {e}"));
        self.atualizar_estado();
        r
    }

    /// O documento como está agora (cópia barata: as partes iguais são compartilhadas).
    pub fn doc(&self) -> Option<Arc<vectorcraft_doc::Document>> {
        self.sessao.doc().ok().map(|d| d.doc.clone())
    }

    /// Muda a cada mudança do documento ou da seleção.
    pub fn revisao(&self) -> u64 {
        self.sessao.doc().map(|d| d.revision).unwrap_or(0)
    }

    /// Tem mudança não salva.
    pub fn sujo(&self) -> bool {
        self.sessao.doc().map(|d| d.is_dirty()).unwrap_or(false)
    }

    pub fn marcar_salvo(&mut self) {
        if let Ok(d) = self.sessao.doc_mut() {
            d.mark_saved();
        }
    }

    /// Prancheta principal (x, y, largura, altura).
    #[cfg(test)]
    pub fn prancheta(&self) -> [f64; 4] {
        self.sessao
            .doc()
            .ok()
            .and_then(|d| d.doc.artboards.first().map(|a| [a.rect.x0, a.rect.y0, a.rect.width(), a.rect.height()]))
            .unwrap_or([0.0, 0.0, 1080.0, 1080.0])
    }

    /// Todas as pranchetas: (nome, [x, y, largura, altura]).
    pub fn pranchetas(&self) -> Vec<(String, [f64; 4])> {
        self.sessao
            .doc()
            .map(|d| d.doc.artboards.iter().map(|a| (a.name.clone(), [a.rect.x0, a.rect.y0, a.rect.width(), a.rect.height()])).collect())
            .unwrap_or_default()
    }

    /// Margens da prancheta `i`: quatro guias da prancheta, a `m` pontos das bordas.
    pub fn margens(&mut self, i: usize, m: f64) -> Resultado<()> {
        let Some((_, [x, y, l, a])) = self.pranchetas().get(i).cloned() else { return Err("Prancheta não existe".into()) };
        let m = m.min(l / 2.0).min(a / 2.0);
        for (vertical, pos) in [(true, x + m), (true, x + l - m), (false, y + m), (false, y + a - m)] {
            self.executar("guide.add", json!({"vertical": vertical, "pos": pos, "artboard": i}))?;
        }
        Ok(())
    }

    /// Relê a árvore e a seleção, se a revisão mudou.
    pub fn atualizar_estado(&mut self) {
        let rev = self.revisao();
        if rev == self.estado.revisao {
            return;
        }
        let Ok(v) = self.sessao.execute("document.inspect", &json!({})) else {
            self.estado = Estado { revisao: rev, ..Default::default() };
            return;
        };
        let camadas: Vec<No> = v["layers"].as_array().map(|l| l.iter().filter_map(No::de).collect()).unwrap_or_default();
        let ids: Vec<u64> = v["selection"].as_array().map(|s| s.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
        let caixa = v["selectionBounds"].as_object().map(|b| ["x", "y", "width", "height"].map(|k| b[k].as_f64().unwrap_or(0.0)));
        let mut selecao = Selecao { caixa, opacidade: 100.0, ..Default::default() };
        // Cores: do primeiro selecionado; sem seleção, as de arte nova.
        let primeiro = ids.first().and_then(|id| achar(&v["layers"], *id));
        let pintura = primeiro.unwrap_or(&v["paint"]);
        // "none" = sem cor
        let cor = |v: &Value| v.as_str().filter(|c| c.starts_with('#')).map(str::to_string);
        selecao.preenchimento = cor(&pintura["fill"]);
        selecao.contorno = cor(&pintura["stroke"]);
        selecao.preenchimento_cmyk = self.cmyk_de(ids.first().copied(), false, selecao.preenchimento.as_deref());
        selecao.contorno_cmyk = self.cmyk_de(ids.first().copied(), true, selecao.contorno.as_deref());
        selecao.espessura = pintura["strokeWidth"].as_f64().unwrap_or(1.0);
        if let Some(p) = primeiro {
            selecao.opacidade = p["opacity"].as_f64().map_or(100.0, |o| o * 100.0);
            selecao.mesclagem = p["blend"].as_str().unwrap_or("Normal").to_string();
            selecao.contorno_opcoes = p["strokeOptions"].clone();
            selecao.tipo = p["kind"].as_str().unwrap_or_default().to_string();
        }
        if let Some(id) = ids.first() {
            selecao.gradiente = self.gradiente_de(*id);
            selecao.cantos = self.cantos_de(*id);
            if let Ok(l) = self.sessao.execute("effect.list", &json!({"ids": [id]})) {
                selecao.efeitos = l["applied"][0]["effects"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|e| crate::efeitos::Efeito {
                                id: e["id"].as_str().unwrap_or_default().to_string(),
                                parametros: e["params"].clone(),
                                visivel: e["visible"].as_bool().unwrap_or(true),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
            if selecao.tipo == "Type"
                && let Ok(r) = self.sessao.execute("text.getRange", &json!({"id": id, "effective": true}))
            {
                let e = &r["runs"][0]["style"];
                selecao.texto = Some(EstiloTexto {
                    fonte: e["font_family"].as_str().unwrap_or_default().to_string(),
                    estilo: e["font_style"].as_str().unwrap_or("Regular").to_string(),
                    tamanho: e["size"].as_f64().unwrap_or(12.0),
                    espacamento: e["tracking"].as_f64().unwrap_or(0.0),
                });
            }
        }
        selecao.ids = ids;
        let amostras = self
            .sessao
            .execute("swatch.list", &json!({}))
            .ok()
            .and_then(|l| {
                l["swatches"].as_array().map(|a| {
                    a.iter()
                        .filter(|s| !s["name"].as_str().unwrap_or("[").starts_with('[') && matches!(s["kind"].as_str(), Some("color" | "gradient")))
                        .map(|s| Amostra { nome: s["name"].as_str().unwrap_or_default().to_string(), cor: s["hex"].as_str().map(str::to_string) })
                        .collect()
                })
            })
            .unwrap_or_default();
        let simbolos = self
            .sessao
            .execute("symbol.list", &json!({}))
            .ok()
            .and_then(|l| l["symbols"].as_array().map(|a| a.iter().map(|s| (s["name"].as_str().unwrap_or_default().to_string(), s["instances"].as_u64().unwrap_or(0))).collect()))
            .unwrap_or_default();
        self.estado = Estado {
            simbolos,
            amostras,
            revisao: rev,
            camadas,
            selecao,
            titulo: v["title"].as_str().unwrap_or("Sem título").to_string(),
            objetos: v["objects"].as_u64().unwrap_or(0),
            cmyk: self.em_cmyk(),
            sangria: self.sessao.doc().map(|st| st.doc.setup.bleed).unwrap_or_default(),
        };
    }

    /// A cor sólida do preenchimento (ou do contorno) de `id` em CMYK: a do objeto quando ela foi
    /// feita em CMYK; senão a conversão do motor (pelo perfil de cor ativo) da cor `hex`.
    fn cmyk_de(&mut self, id: Option<u64>, contorno: bool, hex: Option<&str>) -> Option<([f64; 4], bool)> {
        let hex = hex?;
        if let Some(st) = id.and_then(|_| self.sessao.doc().ok()) {
            let no = st.doc.node(vectorcraft_doc::NodeId(id?));
            let pintura = no.map(|n| if contorno { n.appearance.stroke_paint() } else { n.appearance.fill_paint() });
            if let Some(vectorcraft_color::Paint::Solid { color: vectorcraft_color::Color::Cmyk { c, m, y, k }, .. }) = pintura {
                return Some(([c, m, y, k].map(|v| (v as f64 * 100.0 * 10.0).round() / 10.0), true));
            }
        }
        let r = self.sessao.execute("color.convert", &json!({"color": hex, "to": "cmyk"})).ok()?;
        // o motor devolve as tintas de 0 a 1
        let v = |i: usize| r["values"][i].as_f64().map(|v| (v * 1000.0).round() / 10.0);
        Some(([v(0)?, v(1)?, v(2)?, v(3)?], false))
    }

    /// Documento em CMYK?
    fn em_cmyk(&self) -> bool {
        self.sessao.doc().is_ok_and(|st| st.doc.color_mode == vectorcraft_doc::ColorMode::Cmyk)
    }

    /// Raio e tipo do primeiro canto do objeto `id` (os Cantos dinâmicos do motor).
    fn cantos_de(&self, id: u64) -> Option<(f64, String)> {
        let st = self.sessao.doc().ok()?;
        let no = st.doc.node(vectorcraft_doc::NodeId(id))?;
        let c = vectorcraft_doc::corners::LiveCorners::of(no)?;
        let primeiro = c.corners.first()?.index;
        let tipo = match c.kind(primeiro) {
            vectorcraft_geom::shapes::CornerKind::InvertedRound => "invertedRound",
            vectorcraft_geom::shapes::CornerKind::Chamfer => "chamfer",
            _ => "round",
        };
        Some((c.drawn_radius(primeiro), tipo.to_string()))
    }

    /// O gradiente do preenchimento do objeto `id`, se ele tiver um (linear ou radial).
    fn gradiente_de(&self, id: u64) -> Option<Gradiente> {
        let st = self.sessao.doc().ok()?;
        let no = st.doc.node(vectorcraft_doc::NodeId(id))?;
        let vectorcraft_color::Paint::Gradient(g) = no.appearance.fill_paint() else { return None };
        let radial = match g.gradient.kind {
            vectorcraft_color::GradientKind::Linear => false,
            vectorcraft_color::GradientKind::Radial => true,
            vectorcraft_color::GradientKind::Freeform => return None,
        };
        let paradas = g.gradient.stops.iter().map(|p| (p.offset, p.color.to_hex().to_lowercase())).collect();
        Some(Gradiente { radial, angulo: g.angle, paradas })
    }

    /// Todos os efeitos que o motor tem: (id, nome em português, grupo em português).
    pub fn catalogo_efeitos(&mut self) -> Vec<(String, String, String)> {
        self.sessao
            .execute("effect.list", &json!({"ids": []}))
            .ok()
            .and_then(|l| {
                l["catalog"].as_array().map(|c| {
                    c.iter()
                        .map(|e| {
                            let id = e["id"].as_str().unwrap_or_default();
                            let menu = e["menu"].as_array().and_then(|m| m.last()).and_then(Value::as_str).unwrap_or("");
                            (id.to_string(), crate::efeitos::nome(id, e["label"].as_str().unwrap_or(id)), crate::efeitos::grupo(menu).to_string())
                        })
                        .collect()
                })
            })
            .unwrap_or_default()
    }

    /// As famílias de fonte que o motor conhece (as que vêm com ele e as do Windows).
    pub fn fontes(&mut self) -> Vec<String> {
        self.sessao
            .execute("text.fontList", &json!({}))
            .ok()
            .and_then(|r| r["families"].as_array().map(|f| f.iter().filter_map(|n| n.as_str().map(str::to_string)).collect()))
            .unwrap_or_default()
    }

    pub fn estado(&self) -> &Estado {
        &self.estado
    }

    pub fn camadas(&self) -> &[No] {
        &self.estado.camadas
    }

    pub fn selecao(&self) -> &Selecao {
        &self.estado.selecao
    }

    /// Nome do arquivo (ou o título do documento novo).
    pub fn nome(&self) -> String {
        self.caminho
            .as_ref()
            .and_then(|c| c.file_stem())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.estado.titulo.clone())
    }
}

/// O nó `id` na árvore devolvida por `document.inspect`.
fn achar(lista: &Value, id: u64) -> Option<&Value> {
    lista.as_array()?.iter().find_map(|n| if n["id"].as_u64() == Some(id) { Some(n) } else { achar(&n["children"], id) })
}
