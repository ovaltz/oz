//! Painéis do motion aberto, na lógica do After Effects:
//!
//! - **Efeitos** (esquerda): o catálogo inteiro, com busca e categorias; dois cliques ou "+" põem
//!   o efeito no elemento escolhido.
//! - **Efeitos** (direita, os "controles de efeito"): cada efeito do elemento com liga/desliga,
//!   ordem, duplicar, restaurar, remover, e todos os parâmetros com cronômetro e keyframe.
//! - **Camada** (direita): modo de mesclagem, pai, recorte por outra camada, chaves da camada e
//!   as configurações do motion (fundo, desfoque de movimento).
//! - **Novo elemento**: sólido, camada de ajuste, nulo e duplicar.
//! - **Criar com IA**: a pessoa descreve a animação; o Claude devolve um roteiro de motion que
//!   vira elementos, keyframes e efeitos editáveis (com a chave, direto; sem ela, pelo site).

use std::collections::HashSet;

use effectcraft_project::Value;
use oz_ponte::camadas;
use oz_ponte::efeitos::{self, Efeito, Info, Param, Tipo as TipoParam};
use oz_ponte::roteiro_motion;

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum AbaDireita {
    #[default]
    Propriedades,
    Efeitos,
    Camada,
    Global,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum AbaElementos {
    #[default]
    Elementos,
    Efeitos,
}

#[derive(Default)]
pub(super) struct PainelMotion {
    pub direita: AbaDireita,
    pub esquerda: AbaElementos,
    pub busca: String,
    catalogo: Vec<Info>,
    /// Efeitos recolhidos no painel (pelo identificador).
    fechados: HashSet<u64>,
    /// Parâmetro que está sendo mudado num mesmo gesto (um passo só no Ctrl+Z).
    gesto: Option<u64>,
    /// Janela "Criar com IA".
    pub ia: Option<JanelaIaMotion>,
}

pub(super) enum EstadoIaMotion {
    Escrevendo,
    Pedindo(std::sync::mpsc::Receiver<Result<String, String>>),
}

pub(super) struct JanelaIaMotion {
    pub pedido: String,
    /// A resposta colada do site (caminho sem chave).
    pub resposta: String,
    pub estado: EstadoIaMotion,
    pub erro: Option<String>,
    /// O que foi criado da última vez, e os avisos.
    pub feito: Option<(usize, Vec<String>)>,
}

/// A chave do Claude. Nos testes nunca há chave (nada de chamar a API de verdade).
fn chave_da_ia() -> Option<String> {
    if cfg!(test) { None } else { ia::chave_salva() }
}

enum AcaoFx {
    Ligar(u64, bool),
    Mover(u64, i32),
    Duplicar(u64),
    Restaurar(u64),
    Remover(u64),
    Valor(u64, Value, bool),
    Animar(u64, bool),
    Key(u64),
}

impl OzVideo {
    /// Painel da direita com um motion aberto: Propriedades · Efeitos · Camada.
    pub(super) fn painel_motion_direito(&mut self, ui: &mut Ui) {
        let mut a = self.pm.direita;
        ui.scope(|ui| {
            ui.set_width(ui.available_width());
            segmentado_largo(ui, &mut a, &[(AbaDireita::Propriedades, "Aparência"), (AbaDireita::Efeitos, "Efeitos"), (AbaDireita::Global, "Global")]);
        });
        self.pm.direita = a;
        ui.add_space(12.0);
        match a {
            AbaDireita::Propriedades => {
                cartao(ui, |ui| self.painel_alinhar(ui));
                self.painel_propriedades_motion(ui);
            }
            AbaDireita::Efeitos => self.painel_controles_de_efeito(ui),
            AbaDireita::Camada => self.painel_camada(ui),
            AbaDireita::Global => self.painel_global_motion(ui),
        }
    }

    /// Painel da esquerda com um motion aberto: Elementos · Efeitos.
    pub(super) fn painel_motion_esquerdo(&mut self, ui: &mut Ui) {
        let mut a = self.pm.esquerda;
        ui.scope(|ui| {
            ui.set_width(ui.available_width());
            segmentado_largo(ui, &mut a, &[(AbaElementos::Elementos, "Elementos"), (AbaElementos::Efeitos, "Efeitos")]);
        });
        self.pm.esquerda = a;
        ui.add_space(12.0);
        match a {
            AbaElementos::Elementos => {
                ui.horizontal(|ui| {
                    self.menu_novo_elemento(ui);
                    if ui.button("Criar com IA").on_hover_text("Descreva a animação; ela chega pronta em elementos editáveis").clicked() {
                        self.abrir_ia_motion();
                    }
                });
                self.janela_ia_motion(ui.ctx());
                ui.add_space(10.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.painel_esquerdo(ui));
            }
            AbaElementos::Efeitos => self.painel_catalogo_de_efeitos(ui),
        }
    }

    pub(super) fn abrir_ia_motion(&mut self) {
        if self.pm.ia.is_none() {
            self.pm.ia = Some(JanelaIaMotion { pedido: String::new(), resposta: String::new(), estado: EstadoIaMotion::Escrevendo, erro: None, feito: None });
        }
    }

    /// As instruções para o Claude, com os dados do motion aberto.
    fn instrucoes_ia_motion(&self) -> Option<String> {
        let m = self.motion.as_ref()?;
        let cfg = camadas::ler_motion(m.fonte.projeto(), m.fonte.comp())?;
        let nomes: Vec<String> = m.faixas.iter().map(|f| f.nome.clone()).collect();
        Some(roteiro_motion::instrucoes(cfg.largura, cfg.altura, cfg.fps, cfg.duracao_seg, &nomes))
    }

    /// Aplica o roteiro (o JSON que o Claude devolveu) no motion aberto, como um passo do Ctrl+Z.
    pub(super) fn ia_motion_aplicar(&mut self, resposta: &str) -> Result<roteiro_motion::Resumo, String> {
        let json_texto = ia::achar_json(resposta).ok_or("Não achei o roteiro na resposta. Copie a resposta inteira do Claude.")?;
        let roteiro = roteiro_motion::ler(json_texto)?;
        let mut saida = Err("Nenhum motion aberto.".to_string());
        self.editar_motion(true, |p, c, _| {
            saida = roteiro_motion::aplicar(p, c, &roteiro);
            saida.is_ok()
        });
        if saida.is_ok() {
            self.camada_sel = Some(0);
            self.keys_sel.clear();
        }
        saida
    }

    fn janela_ia_motion(&mut self, ctx: &egui::Context) {
        if self.pm.ia.is_none() {
            return;
        }
        let instrucoes = self.instrucoes_ia_motion();
        let esquema = roteiro_motion::esquema();
        let tem_chave = chave_da_ia().is_some();
        let mut aberta = true;
        let mut aplicar: Option<String> = None;
        // resposta do pedido direto
        if let Some(j) = &mut self.pm.ia
            && let EstadoIaMotion::Pedindo(rx) = &j.estado
        {
            match rx.try_recv() {
                Ok(Ok(texto)) => {
                    j.estado = EstadoIaMotion::Escrevendo;
                    aplicar = Some(texto);
                }
                Ok(Err(e)) => {
                    j.estado = EstadoIaMotion::Escrevendo;
                    j.erro = Some(e);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(120)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    j.estado = EstadoIaMotion::Escrevendo;
                    j.erro = Some("O pedido parou no meio. Tente de novo.".into());
                }
            }
        }
        let Some(j) = &mut self.pm.ia else { return };
        egui::Window::new("Criar com IA").open(&mut aberta).collapsible(false).resizable(false).default_width(460.0).default_pos([330.0, 96.0]).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(egui::RichText::new("Descreva o que você quer ver. O resultado chega em elementos, keyframes e efeitos que você edita como qualquer outro.").size(12.0).color(TEXTO_FRACO));
            ui.add_space(8.0);
            let pedindo = matches!(j.estado, EstadoIaMotion::Pedindo(_));
            ui.add_enabled(!pedindo, egui::TextEdit::multiline(&mut j.pedido).desired_rows(4).desired_width(f32::INFINITY).hint_text("Ex.: tarja de nome com fundo roxo em pílula entrando da esquerda, nome em branco e a função menor embaixo; some no fim"));
            ui.add_space(10.0);
            let vazio = j.pedido.trim().is_empty();
            if pedindo {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(egui::RichText::new("O Claude está desenhando a animação…").color(TEXTO_2));
                    if ui.button("Cancelar").clicked() {
                        j.estado = EstadoIaMotion::Escrevendo;
                    }
                });
            } else if tem_chave {
                if ui.add_enabled(!vazio && instrucoes.is_some(), egui::Button::new("Criar")).clicked()
                    && let (Some(chave), Some(sistema)) = (chave_da_ia(), instrucoes.clone())
                {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let (texto, esquema) = (j.pedido.clone(), esquema.clone());
                    std::thread::spawn(move || {
                        let _ = tx.send(ia::pedir_json(&chave, &sistema, &texto, &esquema));
                    });
                    j.estado = EstadoIaMotion::Pedindo(rx);
                    j.erro = None;
                    j.feito = None;
                }
            } else {
                rotulo(ui, "PELO SITE (SEM CHAVE)");
                ui.add_space(6.0);
                ui.label(egui::RichText::new("1. Copie o pedido e cole numa conversa nova em claude.ai.  2. Copie a resposta inteira e cole aqui embaixo.").size(11.5).color(ROTULO));
                ui.add_space(6.0);
                if ui.add_enabled(!vazio && instrucoes.is_some(), egui::Button::new("Copiar pedido")).clicked()
                    && let Some(sistema) = &instrucoes
                {
                    ui.ctx().copy_text(ia::pedido_site(sistema, &j.pedido, &esquema));
                }
                ui.add_space(6.0);
                ui.add(egui::TextEdit::multiline(&mut j.resposta).desired_rows(3).desired_width(f32::INFINITY).hint_text("Cole aqui a resposta do Claude"));
                ui.add_space(6.0);
                if ui.add_enabled(!j.resposta.trim().is_empty(), egui::Button::new("Usar resposta")).clicked() {
                    aplicar = Some(j.resposta.clone());
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Com a chave do Claude salva (botão IA no topo do editor) isto vira um clique só.").size(11.0).color(ROTULO));
            }
            if let Some(e) = &j.erro {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(e).size(12.0).color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
            }
            if let Some((n, avisos)) = &j.feito {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(format!("{n} elemento(s) criado(s). Ctrl+Z desfaz tudo de uma vez.")).size(12.0).color(TEXTO));
                for a in avisos {
                    ui.label(egui::RichText::new(format!("· {a}")).size(11.0).color(ROTULO));
                }
            }
        });
        if let Some(resposta) = aplicar {
            let r = self.ia_motion_aplicar(&resposta);
            if let Some(j) = &mut self.pm.ia {
                match r {
                    Ok(resumo) => {
                        j.erro = None;
                        j.feito = Some((resumo.criados, resumo.avisos));
                        j.resposta.clear();
                    }
                    Err(e) => j.erro = Some(e),
                }
            }
        }
        if !aberta {
            self.pm.ia = None;
        }
    }

    fn menu_novo_elemento(&mut self, ui: &mut Ui) {
        let mut novo: Option<u8> = None;
        ui.menu_button("+ Novo elemento", |ui| {
            for (k, nome, dica) in [
                (0u8, "Texto", "Um texto por cima (tecla T)"),
                (1, "Forma", "Um retângulo; mude para elipse no painel"),
                (2, "Sólido", "Uma cor chapada do tamanho do vídeo: fundo, tarja ou base para efeitos"),
                (3, "Camada de ajuste", "Os efeitos dela valem para tudo o que está embaixo"),
                (4, "Nulo", "Não aparece no vídeo; serve de pai para mover vários elementos juntos"),
                (5, "Duplicar o escolhido", "Uma cópia do elemento escolhido, com a animação e os efeitos"),
            ] {
                if ui.button(nome).on_hover_text(dica).clicked() {
                    novo = Some(k);
                    ui.close();
                }
            }
        });
        let Some(k) = novo else { return };
        let sel = self.camada_sel;
        match k {
            0 => self.criar_texto(),
            1 => self.criar_forma(oz_ponte::formas::TipoForma::Retangulo),
            2 => self.novo_elemento(|p, c| camadas::adicionar_solido(p, c, "Sólido", [0.12, 0.12, 0.12])),
            3 => self.novo_elemento(camadas::adicionar_ajuste),
            4 => self.novo_elemento(camadas::adicionar_nulo),
            _ => {
                if let Some(i) = sel {
                    self.novo_elemento(move |p, c| camadas::duplicar(p, c, i));
                }
            }
        }
    }

    /// Cria um elemento no motion aberto e deixa ele escolhido.
    pub(super) fn novo_elemento(&mut self, criar: impl FnOnce(&mut EcProject, EcItemId) -> Option<usize>) {
        let mut indice = None;
        self.editar_motion(true, |p, c, _| {
            indice = criar(p, c);
            indice.is_some()
        });
        if indice.is_some() {
            self.camada_sel = indice;
            self.keys_sel.clear();
        }
    }

    /// Põe um efeito do catálogo no elemento escolhido e mostra os controles dele.
    pub(super) fn aplicar_efeito(&mut self, id: &str) {
        let Some(i) = self.camada_sel else {
            self.aviso = Some("Escolha um elemento para receber o efeito.".into());
            return;
        };
        let id = id.to_string();
        self.editar_motion(true, move |p, c, _| efeitos::adicionar(p, c, i, &id).is_some());
        self.pm.direita = AbaDireita::Efeitos;
    }

    fn painel_catalogo_de_efeitos(&mut self, ui: &mut Ui) {
        if self.pm.catalogo.is_empty() {
            self.pm.catalogo = efeitos::catalogo();
        }
        egui::Frame::new().fill(SUPERFICIE_2).stroke(Stroke::new(1.0, DIVISOR)).corner_radius(14).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
            sem_moldura(ui);
            ui.add(egui::TextEdit::singleline(&mut self.pm.busca).hint_text("Buscar efeito").desired_width(f32::INFINITY).frame(egui::Frame::NONE));
        });
        ui.add_space(8.0);
        let alvo = self.camada_sel.and_then(|i| self.motion.as_ref().and_then(|m| m.faixas.get(i)).map(|f| f.nome.clone()));
        match &alvo {
            Some(n) => ui.label(egui::RichText::new(format!("Dois cliques aplicam em: {}", cortar(n, 26))).size(11.0).color(ROTULO)),
            None => ui.label(egui::RichText::new("Escolha um elemento para receber o efeito.").size(11.0).color(ROTULO)),
        };
        ui.add_space(6.0);
        let q = self.pm.busca.trim().to_lowercase();
        let mut aplicar: Option<&'static str> = None;
        let lista: Vec<Info> = if q.is_empty() { self.pm.catalogo.clone() } else { efeitos::buscar(&q) };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if lista.is_empty() {
                ui.label(egui::RichText::new("Nenhum efeito com esse nome.").color(TEXTO_FRACO));
            }
            let mut k = 0;
            while k < lista.len() {
                let cat = lista[k].categoria;
                let fim = lista[k..].iter().position(|i| i.categoria != cat).map_or(lista.len(), |n| k + n);
                let grupo = &lista[k..fim];
                let cab = egui::CollapsingHeader::new(egui::RichText::new(format!("{cat} · {}", grupo.len())).size(12.0).color(TEXTO_2)).id_salt(("cat-fx", cat));
                let cab = if q.is_empty() { cab.default_open(false) } else { cab.open(Some(true)) };
                cab.show(ui, |ui| {
                    for inf in grupo {
                        if linha_efeito_catalogo(ui, inf) {
                            aplicar = Some(inf.id);
                        }
                    }
                });
                k = fim;
            }
        });
        if let Some(id) = aplicar {
            self.aplicar_efeito(id);
        }
    }

    /// Os "controles de efeito" do elemento escolhido.
    fn painel_controles_de_efeito(&mut self, ui: &mut Ui) {
        let Some(m) = &self.motion else { return };
        let Some(i) = self.camada_sel.filter(|i| *i < m.faixas.len()) else {
            ui.label(egui::RichText::new("Escolha um elemento à esquerda ou na timeline.").color(TEXTO_FRACO));
            return;
        };
        let t = self.cursor;
        let lista: Vec<Efeito> = efeitos::listar(m.fonte.projeto(), m.fonte.comp(), i, &m.mapa, t);
        let camadas_do_motion: Vec<(u64, String)> = m.fonte.projeto().comp(m.fonte.comp()).map(|c| c.layers.iter().map(|l| (l.id.0, l.name.clone())).collect()).unwrap_or_default();
        ui.horizontal(|ui| {
            rotulo(ui, &format!("EFEITOS · {}", lista.len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("+ Efeito").on_hover_text("Abre a lista de efeitos à esquerda").clicked() {
                    self.pm.esquerda = AbaElementos::Efeitos;
                }
            });
        });
        ui.add_space(8.0);
        if lista.is_empty() {
            ui.label(egui::RichText::new("Este elemento ainda não tem efeitos. Abra \"Efeitos\" à esquerda e dê dois cliques num deles: desfoque, brilho, cor, distorção e mais de 300 outros.").size(11.5).color(ROTULO));
            return;
        }
        if !ui.ctx().input(|i| i.pointer.any_down()) {
            self.pm.gesto = None;
        }
        let mut acoes: Vec<AcaoFx> = Vec::new();
        let n = lista.len();
        for (k, fx) in lista.iter().enumerate() {
            let aberto = !self.pm.fechados.contains(&fx.uid);
            let mut alternar = false;
            egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, DIVISOR)).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut ligado = fx.ligado;
                    if chave_nomeada(ui, &format!("Ligar {}", fx.nome), &mut ligado) {
                        acoes.push(AcaoFx::Ligar(fx.uid, ligado));
                    }
                    let nome = egui::RichText::new(cortar(&fx.nome, ((ui.available_width() - 44.0) / 7.2).max(8.0) as usize)).size(12.5).color(if fx.ligado { TEXTO } else { ROTULO });
                    let (desc, after) = (fx.descricao, fx.nome_after.clone());
                    if ui.add(egui::Label::new(nome).sense(Sense::click())).on_hover_ui(|ui| dica_efeito(ui, &fx.nome, desc, &after)).clicked() {
                        alternar = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("···", |ui| {
                            if ui.add_enabled(k > 0, egui::Button::new("Subir")).clicked() {
                                acoes.push(AcaoFx::Mover(fx.uid, -1));
                                ui.close();
                            }
                            if ui.add_enabled(k + 1 < n, egui::Button::new("Descer")).clicked() {
                                acoes.push(AcaoFx::Mover(fx.uid, 1));
                                ui.close();
                            }
                            if ui.button("Duplicar").clicked() {
                                acoes.push(AcaoFx::Duplicar(fx.uid));
                                ui.close();
                            }
                            if ui.button("Voltar ao padrão").clicked() {
                                acoes.push(AcaoFx::Restaurar(fx.uid));
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Remover efeito").clicked() {
                                acoes.push(AcaoFx::Remover(fx.uid));
                                ui.close();
                            }
                        })
                        .response
                        .on_hover_text("Ordem, duplicar, voltar ao padrão e remover");
                    });
                });
                if aberto {
                    ui.add_space(6.0);
                    for p in &fx.params {
                        linha_parametro(ui, p, &camadas_do_motion, &mut self.pm.gesto, &mut acoes);
                    }
                }
            });
            if alternar {
                if aberto {
                    self.pm.fechados.insert(fx.uid);
                } else {
                    self.pm.fechados.remove(&fx.uid);
                }
            }
            ui.add_space(8.0);
        }
        for a in acoes {
            match a {
                AcaoFx::Ligar(u, on) => self.editar_motion(true, move |p, c, _| efeitos::ligar(p, c, i, u, on)),
                AcaoFx::Mover(u, d) => self.editar_motion(true, move |p, c, _| efeitos::mover(p, c, i, u, d)),
                AcaoFx::Duplicar(u) => self.editar_motion(true, move |p, c, _| efeitos::duplicar(p, c, i, u)),
                AcaoFx::Restaurar(u) => self.editar_motion(true, move |p, c, _| efeitos::restaurar(p, c, i, u)),
                AcaoFx::Remover(u) => self.editar_motion(true, move |p, c, _| efeitos::remover(p, c, i, u)),
                AcaoFx::Valor(u, v, passo) => self.editar_motion(passo, move |p, c, mp| efeitos::escrever(p, c, i, u, mp, t, v)),
                AcaoFx::Animar(u, on) => self.editar_motion(true, move |p, c, mp| efeitos::animar(p, c, i, u, mp, t, on)),
                AcaoFx::Key(u) => self.editar_motion(true, move |p, c, mp| efeitos::alternar_key(p, c, i, u, mp, t)),
            }
        }
    }

    /// Configurações do elemento escolhido e do motion inteiro.
    fn painel_camada(&mut self, ui: &mut Ui) {
        let Some(m) = &self.motion else { return };
        let (projeto, comp) = (m.fonte.projeto(), m.fonte.comp());
        let nomes: Vec<String> = m.faixas.iter().map(|f| f.nome.clone()).collect();
        let sel = self.camada_sel.filter(|i| *i < nomes.len());
        let cfg = sel.and_then(|i| camadas::ler(projeto, comp, i));
        let pais = sel.map(|i| camadas::pais_possiveis(projeto, comp, i)).unwrap_or_default();
        let motion_cfg = camadas::ler_motion(projeto, comp);
        let largura = ui.available_width();

        if let (Some(i), Some(atual)) = (sel, cfg) {
            let mut nova = atual.clone();
            rotulo(ui, &format!("ELEMENTO · {}", cortar(&nomes[i], 24).to_uppercase()));
            ui.add_space(8.0);
            campo_caixa(ui, "Modo de mesclagem", largura, |ui| {
                egui::ComboBox::from_id_salt("modo-mescla").width(largura - 30.0).selected_text(camadas::nome_do_modo(nova.modo)).show_ui(ui, |ui| {
                    for (modo, nome) in camadas::MODOS {
                        ui.selectable_value(&mut nova.modo, modo, nome);
                    }
                });
            });
            ui.add_space(6.0);
            campo_caixa(ui, "Pai (segue posição, escala e rotação)", largura, |ui| {
                let texto = nova.pai.and_then(|k| nomes.get(k)).map_or("Nenhum".to_string(), |n| cortar(n, 30));
                egui::ComboBox::from_id_salt("pai-camada").width(largura - 30.0).selected_text(texto).show_ui(ui, |ui| {
                    ui.selectable_value(&mut nova.pai, None, "Nenhum");
                    for k in &pais {
                        ui.selectable_value(&mut nova.pai, Some(*k), cortar(&nomes[*k], 30));
                    }
                });
            });
            ui.add_space(6.0);
            campo_caixa(ui, "Recortar por outro elemento", largura, |ui| {
                let texto = nova.recorte.and_then(|(k, _)| nomes.get(k)).map_or("Nenhum".to_string(), |n| cortar(n, 30));
                egui::ComboBox::from_id_salt("recorte-camada").width(largura - 30.0).selected_text(texto).show_ui(ui, |ui| {
                    if ui.selectable_label(nova.recorte.is_none(), "Nenhum").clicked() {
                        nova.recorte = None;
                    }
                    for (k, n) in nomes.iter().enumerate().filter(|(k, _)| *k != i) {
                        if ui.selectable_label(nova.recorte.is_some_and(|(r, _)| r == k), cortar(n, 30)).clicked() {
                            nova.recorte = Some((k, nova.recorte.map_or(effectcraft_project::MatteKind::Alpha, |(_, t)| t)));
                        }
                    }
                });
            });
            if let Some((k, tipo)) = nova.recorte {
                ui.add_space(6.0);
                campo_caixa(ui, "Como recortar", largura, |ui| {
                    let mut t = tipo;
                    let nome = camadas::RECORTES.iter().find(|(x, _)| *x == t).map_or("", |(_, n)| *n);
                    egui::ComboBox::from_id_salt("tipo-recorte").width(largura - 30.0).selected_text(nome).show_ui(ui, |ui| {
                        for (x, n) in camadas::RECORTES {
                            ui.selectable_value(&mut t, x, n);
                        }
                    });
                    nova.recorte = Some((k, t));
                });
            }
            ui.add_space(10.0);
            linha_chave(ui, "Desfoque de movimento", "Borra o elemento quando ele se move rápido", &mut nova.desfoque_movimento);
            linha_chave(ui, "Efeitos ligados", "Desliga todos os efeitos deste elemento de uma vez", &mut nova.efeitos_ligados);
            linha_chave(ui, "Camada de ajuste", "Os efeitos deste elemento passam a valer para tudo o que está embaixo", &mut nova.ajuste);
            linha_chave(ui, "Só este (solo)", "Mostra só os elementos marcados", &mut nova.solo);
            linha_chave(ui, "Guia (não sai no vídeo)", "Aparece na edição para servir de referência; fica fora da exportação", &mut nova.guia);
            if nova != atual {
                self.editar_motion(true, move |p, c, _| camadas::escrever(p, c, i, &nova));
            }
            ui.add_space(14.0);
            let r = ui.available_rect_before_wrap();
            ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, DIVISOR));
            ui.add_space(14.0);
        } else {
            ui.label(egui::RichText::new("Escolha um elemento para ver as configurações dele.").color(TEXTO_FRACO));
            ui.add_space(14.0);
        }

        let _ = motion_cfg;
        self.painel_motion_inteiro(ui);
    }

    /// MOTION INTEIRO: tamanho, taxa e o desfoque de movimento geral.
    pub(super) fn painel_motion_inteiro(&mut self, ui: &mut Ui) {
        let Some(m) = &self.motion else { return };
        let motion_cfg = camadas::ler_motion(m.fonte.projeto(), m.fonte.comp());
        let largura = ui.available_width();
        let Some(atual) = motion_cfg else { return };
        let mut nova = atual.clone();
        rotulo(ui, "MOTION INTEIRO");
        ui.add_space(8.0);
        ui.label(egui::RichText::new(format!("{}×{} · {:.0} FPS · {:.1} s", atual.largura, atual.altura, atual.fps, atual.duracao_seg)).font(tema::mono(10.5)).color(ROTULO)).on_hover_text("Tamanho e taxa seguem o projeto; a duração segue o clipe na timeline");
        ui.add_space(8.0);
        linha_chave(ui, "Desfoque de movimento no motion", "Chave geral: sem ela nenhum elemento borra", &mut nova.desfoque_movimento);
        let mut passo_novo = true;
        if nova.desfoque_movimento {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let meia = (largura - 10.0) / 2.0;
                campo_caixa(ui, "Obturador", meia, |ui| {
                    let r = ui.add(egui::DragValue::new(&mut nova.obturador).speed(1.0).range(0.0..=720.0).suffix("°").fixed_decimals(0));
                    if r.changed() {
                        passo_novo = comeco_de_gesto(&r);
                    }
                });
                campo_caixa(ui, "Amostras", meia, |ui| {
                    let mut a = nova.amostras as f64;
                    let r = ui.add(egui::DragValue::new(&mut a).speed(0.2).range(2.0..=64.0).fixed_decimals(0));
                    if r.changed() {
                        nova.amostras = a.round() as u32;
                        passo_novo = comeco_de_gesto(&r);
                    }
                });
            });
        }
        if nova != atual {
            self.editar_motion(passo_novo, move |p, c, _| camadas::escrever_motion(p, c, &nova));
        }
    }
}

/// A explicação de um efeito ao passar o mouse: nome, o que faz e o nome no After.
fn dica_efeito(ui: &mut Ui, nome: &str, descricao: &str, nome_after: &str) {
    ui.set_max_width(260.0);
    ui.label(egui::RichText::new(nome).font(tema::forte(13.0)).color(TEXTO));
    if !descricao.is_empty() {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(descricao).size(12.0).color(TEXTO_2));
    }
    if nome_after != nome {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(format!("No After: {nome_after}")).font(tema::mono(10.0)).color(ROTULO));
    }
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Dois cliques aplicam no elemento escolhido.").size(10.5).color(ROTULO));
}

/// Uma linha do catálogo: nome e "+". Devolve se é para aplicar.
fn linha_efeito_catalogo(ui: &mut Ui, inf: &Info) -> bool {
    let nome = inf.nome;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, SELECIONADO);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, cortar(nome, 30), egui::FontId::proportional(12.0), TEXTO_2);
    let mais = Rect::from_center_size(r.right_center() - vec2(12.0, 0.0), vec2(20.0, 20.0));
    let no_mais = resp.hovered() && ui.ctx().pointer_latest_pos().is_some_and(|p| mais.contains(p));
    ui.painter().text(mais.center(), Align2::CENTER_CENTER, "+", egui::FontId::proportional(14.0), if no_mais { Color32::WHITE } else { ROTULO });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    let resp = resp.on_hover_ui(|ui| {
        // prévia animada do efeito numa amostra da OZ (feita fora da tela)
        super::previa_hover::previa_efeito(ui, inf);
        dica_efeito(ui, inf.nome, inf.descricao, inf.nome_after);
    });
    resp.double_clicked() || (resp.clicked() && no_mais)
}

/// Chave com nome para leitores de tela e testes. Devolve se mudou.
fn chave_nomeada(ui: &mut Ui, nome: &str, ligado: &mut bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 14.0), Sense::click());
    let mudou = resp.clicked();
    if mudou {
        *ligado = !*ligado;
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *ligado);
    ui.painter().rect_filled(r, 7.0, if *ligado { DESTAQUE } else { BORDA_FORTE });
    let x = egui::lerp((r.left() + 7.0)..=(r.right() - 7.0), t);
    ui.painter().circle_filled(Pos2::new(x, r.center().y), 5.0, if *ligado { FUNDO } else { TEXTO_FRACO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let l = *ligado;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, l, nome));
    mudou
}

/// Linha "nome ........ chave", com dica. Devolve se mudou.
fn linha_chave(ui: &mut Ui, nome: &str, dica: &str, ligado: &mut bool) -> bool {
    let mut mudou = false;
    ui.horizontal(|ui| {
        ui.set_height(24.0);
        ui.label(egui::RichText::new(nome).size(12.0).color(TEXTO_2)).on_hover_text(dica);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            mudou = chave_nomeada(ui, nome, ligado);
        });
    });
    mudou
}

/// Guarda a mudança de valor; passo novo no Ctrl+Z só no começo de cada gesto.
fn mudar(uid: u64, acoes: &mut Vec<AcaoFx>, gesto: &mut Option<u64>, v: Value) {
    let passo = *gesto != Some(uid);
    *gesto = Some(uid);
    acoes.push(AcaoFx::Valor(uid, v, passo));
}

/// Uma linha de parâmetro de efeito: nome, cronômetro (se pode animar) e o controle do tipo dele.
fn linha_parametro(ui: &mut Ui, p: &Param, camadas_do_motion: &[(u64, String)], gesto: &mut Option<u64>, acoes: &mut Vec<AcaoFx>) {
    ui.horizontal(|ui| {
        ui.set_height(24.0);
        ui.add_space(p.nivel.saturating_sub(0) as f32 * 8.0);
        if p.animavel {
            match losango_animar(ui, &p.nome, p.animada, p.key_no_cursor) {
                AcaoProp::Animar => acoes.push(AcaoFx::Animar(p.uid, !p.animada)),
                AcaoProp::Key => acoes.push(AcaoFx::Key(p.uid)),
                _ => {}
            }
        } else {
            ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
        }
        // o nome usa o espaço que sobra ao lado do controle (sem cortar à toa)
        // metade para o nome, metade para o controle
        let cabe = ((ui.available_width() * 0.5) / 6.0).max(8.0) as usize;
        let dica = if p.nome == p.nome_after { p.nome.clone() } else { format!("{}\nNo After: {}", p.nome, p.nome_after) };
        ui.label(egui::RichText::new(cortar(&p.nome, cabe)).size(11.5).color(TEXTO_FRACO)).on_hover_text(dica);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match (&p.tipo, &p.valor) {
            (TipoParam::Numero { min, max, casas, sufixo }, Value::Scalar(v)) => {
                let mut x = *v;
                let vel = if min.is_finite() && max.is_finite() { ((max - min) / 200.0).max(0.01) } else { 1.0 };
                let mut d = egui::DragValue::new(&mut x).speed(vel).suffix(*sufixo).fixed_decimals(*casas as usize);
                if min.is_finite() && max.is_finite() {
                    // a faixa do controle é a do deslizador do After; digitar um valor fora vale
                    d = d.range(*min..=*max).clamp_existing_to_range(false);
                }
                if ui.add(d).changed() {
                    mudar(p.uid, acoes, gesto, Value::Scalar(x));
                }
            }
            (TipoParam::Ponto, Value::Vec2([x, y])) => {
                let (mut a, mut b) = (*x, *y);
                let rb = ui.add(egui::DragValue::new(&mut b).speed(1.0).fixed_decimals(0).prefix("Y "));
                let ra = ui.add(egui::DragValue::new(&mut a).speed(1.0).fixed_decimals(0).prefix("X "));
                if ra.changed() || rb.changed() {
                    mudar(p.uid, acoes, gesto, Value::Vec2([a, b]));
                }
            }
            (TipoParam::Cor, Value::Color(c)) => {
                let mut cor = [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32];
                if super::seletor_cor::botao_cor(ui, &mut cor, true).changed() {
                    mudar(p.uid, acoes, gesto, Value::Color([cor[0] as f64, cor[1] as f64, cor[2] as f64, cor[3] as f64]));
                }
            }
            (TipoParam::Chave, Value::Bool(b)) => {
                let mut on = *b;
                if chave_nomeada(ui, &p.nome, &mut on) {
                    acoes.push(AcaoFx::Valor(p.uid, Value::Bool(on), true));
                }
            }
            (TipoParam::Lista(opcoes), Value::Enum(e)) => {
                let mut k = *e as usize;
                let atual = opcoes.get(k).cloned().unwrap_or_default();
                egui::ComboBox::from_id_salt(("fx-lista", p.uid)).width(ui.available_width() - 22.0).selected_text(cortar(&atual, ((ui.available_width() - 30.0) / 6.5) as usize)).show_ui(ui, |ui| {
                    for (j, o) in opcoes.iter().enumerate() {
                        if ui.selectable_label(j == k, o).clicked() {
                            k = j;
                        }
                    }
                });
                if k != *e as usize {
                    acoes.push(AcaoFx::Valor(p.uid, Value::Enum(k as u32), true));
                }
            }
            (TipoParam::Camada, Value::Layer(l)) => {
                let mut escolha = *l;
                let atual = l.and_then(|id| camadas_do_motion.iter().find(|(x, _)| *x == id)).map_or("Nenhum".to_string(), |(_, n)| cortar(n, 18));
                egui::ComboBox::from_id_salt(("fx-camada", p.uid)).width(ui.available_width() - 22.0).selected_text(atual).show_ui(ui, |ui| {
                    ui.selectable_value(&mut escolha, None, "Nenhum");
                    for (id, n) in camadas_do_motion {
                        ui.selectable_value(&mut escolha, Some(*id), cortar(n, 24));
                    }
                });
                if escolha != *l {
                    acoes.push(AcaoFx::Valor(p.uid, Value::Layer(escolha), true));
                }
            }
            (TipoParam::Texto, Value::Str(s)) => {
                let mut t = s.clone();
                if ui.add(egui::TextEdit::singleline(&mut t).desired_width(ui.available_width() - 12.0)).changed() {
                    mudar(p.uid, acoes, gesto, Value::Str(t));
                }
            }
            _ => {
                ui.label(egui::RichText::new("—").color(ROTULO)).on_hover_text("Este parâmetro ainda não tem controle aqui");
            }
        });
    });
}

impl OzVideo {
    /// O modo de mesclagem das camadas só mistura com o que está **dentro** do motion; sobre o
    /// fundo transparente não muda nada no visor (BUG-0012). Para misturar com o vídeo de baixo,
    /// o clipe do motion na timeline recebe o modo (parâmetro "blend" do efeito Opacity do
    /// FilmCraft) quando todas as camadas visíveis usam o mesmo ([`camadas::modo_para_o_clipe`]).
    /// Chamado a cada versão gravada do motion (editar, desfazer).
    pub(super) fn sincronizar_mescla_do_clipe(&mut self) {
        let Some(m) = &self.motion else { return };
        let Some(alvo) = camadas::indice_mescla_filmcraft(camadas::modo_para_o_clipe(m.fonte.projeto(), m.fonte.comp())) else { return };
        let clip = m.clip;
        let atual = self.sessao.active_sequence().and_then(|s| s.find_item(clip)).and_then(|(_, c)| {
            let e = c.effects.iter().find(|e| e.effect == "opacity")?;
            match e.param("blend").map(|p| &p.value) {
                Some(filmcraft_project::keyframe::ParamValue::Choice(k)) => Some(*k),
                _ => Some(0),
            }
        });
        let Some(atual) = atual else { return };
        if atual == alvo {
            return;
        }
        let r = self.sessao.execute("effects.setParam", json!({"clip": clip.0, "effect": "opacity", "param": "blend", "value": alvo, "time": self.cursor.0, "begin": true, "merge": false, "mask": null}));
        if let Err(e) = r {
            self.aviso = Some(format!("Não consegui aplicar o modo de mesclagem no clipe: {e}"));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn com_motion_aberto() -> Harness<'static, OzVideo> {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 1400.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        // o cursor dentro do trecho do motion, para os painéis deixarem editar
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        h
    }

    fn efeitos_da_camada(h: &Harness<'_, OzVideo>) -> Vec<Efeito> {
        let app = h.state();
        let m = app.motion.as_ref().unwrap();
        efeitos::listar(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap(), &m.mapa, app.cursor)
    }

    #[test]
    fn global_poe_ajuste_no_topo_e_timeline_abre_a_camada() {
        let mut h = com_motion_aberto();
        let n = |h: &Harness<'_, OzVideo>| h.state().motion.as_ref().unwrap().faixas.len();
        let antes = n(&h);
        h.state_mut().pm.direita = AbaDireita::Global;
        h.run_steps(2);
        h.get_by_label("Cor (Lumetri)").click();
        h.run_steps(4);
        assert_eq!(n(&h), antes + 1, "camada de ajuste nova");
        assert!(h.state().pm.direita == AbaDireita::Efeitos);
        assert_eq!(efeitos_da_camada(&h).len(), 1, "com a Cor Lumetri");
        // a setinha da camada abre Transformar na timeline
        h.get_all_by_label("Abrir propriedades da camada").next().unwrap().click();
        h.run_steps(3);
        h.get_by_label("Keyframe de Posição");
    }

    #[test]
    fn catalogo_aplica_efeito_e_o_painel_mostra_os_controles() {
        let mut h = com_motion_aberto();
        let antes = efeitos_da_camada(&h).len();
        h.state_mut().pm.esquerda = AbaElementos::Efeitos;
        h.run_steps(2);
        let id = efeitos::buscar("gaussian blur")[0].id;
        h.state_mut().aplicar_efeito(id);
        h.run_steps(3);
        let lista = efeitos_da_camada(&h);
        assert_eq!(lista.len(), antes + 1);
        assert!(h.state().pm.direita == AbaDireita::Efeitos, "mostra os controles do efeito aplicado");
        let nome = lista.last().unwrap().nome.clone();
        // a chave do efeito desliga, e Ctrl+Z volta
        h.get_by_label(&format!("Ligar {nome}")).click();
        h.run_steps(3);
        assert!(!efeitos_da_camada(&h).last().unwrap().ligado);
        h.state_mut().desfazer();
        h.run_steps(3);
        assert!(efeitos_da_camada(&h).last().unwrap().ligado);
        h.state_mut().desfazer();
        h.run_steps(3);
        assert_eq!(efeitos_da_camada(&h).len(), antes, "Ctrl+Z tira o efeito");
    }

    #[test]
    fn aba_camada_muda_o_desfoque_de_movimento() {
        let mut h = com_motion_aberto();
        h.state_mut().pm.direita = AbaDireita::Camada;
        h.run_steps(3);
        let ler = |h: &Harness<'_, OzVideo>| {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            camadas::ler(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap()).unwrap()
        };
        assert!(!ler(&h).desfoque_movimento);
        h.get_by_role_and_label(egui::accesskit::Role::CheckBox, "Desfoque de movimento").click();
        h.run_steps(3);
        assert!(ler(&h).desfoque_movimento);
    }

    #[test]
    fn criar_com_ia_pelo_site_aplica_o_roteiro_e_ctrl_z_desfaz_tudo() {
        let mut h = com_motion_aberto();
        let n = h.state().motion.as_ref().unwrap().faixas.len();
        h.get_by_label("Criar com IA").click();
        h.run_steps(3);
        assert!(h.state().pm.ia.is_some(), "a janela abre");
        // a resposta do site vem com texto em volta do JSON
        let resposta = r##"Aqui está: {"limpar": false, "elementos": [
            {"tipo": "retangulo", "nome": "Tarja IA", "largura": 0.4, "altura": 0.1, "cantos": 1, "cor": "#7A3CFF", "x": 0.3, "y": 0.8, "entrada": "deslizar"},
            {"tipo": "texto", "nome": "Nome IA", "texto": "Valter", "tamanho": 0.06, "x": 0.3, "y": 0.8, "efeitos": [{"nome": "Drop Shadow", "parametros": null}]}
        ]} Espero que goste."##;
        h.state_mut().pm.ia.as_mut().unwrap().resposta = resposta.into();
        h.run_steps(2);
        h.get_by_label("Usar resposta").click();
        h.run_steps(3);
        let app = h.state();
        let nomes: Vec<String> = app.motion.as_ref().unwrap().faixas.iter().map(|f| f.nome.clone()).collect();
        assert_eq!(nomes.len(), n + 2, "{nomes:?}");
        assert_eq!(&nomes[..2], ["Nome IA", "Tarja IA"]);
        assert_eq!(app.pm.ia.as_ref().unwrap().feito.as_ref().map(|f| f.0), Some(2));
        h.state_mut().desfazer();
        h.run_steps(2);
        assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n, "um Ctrl+Z tira tudo");
        // resposta sem roteiro: mensagem clara, nada muda
        assert!(h.state_mut().ia_motion_aplicar("não sei fazer isso").is_err());
    }

    #[test]
    fn novo_solido_nulo_e_ajuste_entram_no_topo_escolhidos() {
        let mut h = com_motion_aberto();
        let n = h.state().motion.as_ref().unwrap().faixas.len();
        h.state_mut().novo_elemento(|p, c| camadas::adicionar_solido(p, c, "Sólido", [0.1, 0.1, 0.1]));
        h.state_mut().novo_elemento(camadas::adicionar_nulo);
        h.state_mut().novo_elemento(camadas::adicionar_ajuste);
        h.run_steps(3);
        let app = h.state();
        assert_eq!(app.motion.as_ref().unwrap().faixas.len(), n + 3);
        assert_eq!(app.camada_sel, Some(0));
    }

    /// BUG-0012, pelo caminho do usuário: aba Camada → caixa "Modo de mesclagem" → Multiplicar. A
    /// camada muda, o clipe do motion na timeline ganha o modo (mistura com o vídeo) e o Ctrl+Z
    /// volta os dois.
    #[test]
    fn modo_de_mesclagem_pelo_menu_vai_para_o_clipe() {
        let mut h = com_motion_aberto();
        h.state_mut().pm.direita = AbaDireita::Camada;
        h.run_steps(3);
        let ler = |h: &Harness<'_, OzVideo>| {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            let modo = camadas::ler(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap()).unwrap().modo;
            let clipe = app.sessao.active_sequence().and_then(|s| s.find_item(m.clip)).and_then(|(_, c)| c.effects.iter().find(|e| e.effect == "opacity").and_then(|e| e.param("blend")).map(|p| p.value.clone()));
            let modo_motion = camadas::modo_para_o_clipe(m.fonte.projeto(), m.fonte.comp());
            (modo, clipe, modo_motion)
        };
        let (modo, _, _) = ler(&h);
        assert_eq!(camadas::nome_do_modo(modo), "Normal");
        h.get_all_by_value("Normal").next().expect("a caixa do modo de mesclagem").click();
        h.run_steps(3);
        h.get_by_label("Multiplicar").click();
        h.run_steps(3);
        let (modo, clipe, modo_motion) = ler(&h);
        assert_eq!(camadas::nome_do_modo(modo), "Multiplicar", "a camada mudou");
        // o exemplo tem mais de uma camada: com modos diferentes o clipe fica Normal
        assert_eq!(camadas::nome_do_modo(modo_motion), "Normal");
        assert_eq!(clipe, Some(filmcraft_project::keyframe::ParamValue::Choice(0)));
        // as outras camadas no mesmo modo: o clipe passa a misturar com o vídeo
        let (sel, n) = {
            let app = h.state();
            (app.camada_sel.unwrap(), app.motion.as_ref().unwrap().faixas.len())
        };
        for k in (0..n).filter(|k| *k != sel) {
            h.state_mut().editar_motion(true, move |p, c, _| {
                let Some(mut cfg) = camadas::ler(p, c, k) else { return false };
                cfg.modo = camadas::MODOS[2].0;
                camadas::escrever(p, c, k, &cfg)
            });
        }
        h.run_steps(3);
        let (_, clipe, modo_motion) = ler(&h);
        assert_eq!(camadas::nome_do_modo(modo_motion), "Multiplicar");
        assert_eq!(clipe, Some(filmcraft_project::keyframe::ParamValue::Choice(3)), "o clipe mistura com o vídeo em Multiplicar");
        for _ in 0..n {
            h.state_mut().desfazer();
        }
        h.run_steps(3);
        let (modo, clipe, _) = ler(&h);
        assert_eq!(camadas::nome_do_modo(modo), "Normal");
        assert_eq!(clipe, Some(filmcraft_project::keyframe::ParamValue::Choice(0)), "Ctrl+Z volta o clipe também");
    }
}
