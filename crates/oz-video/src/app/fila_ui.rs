//! Fila de exportação na tela: o botão "Pôr na fila" da janela Exportar, o botão "Fila" no topo
//! (com quantos faltam) e a janela com o andamento. O trabalho de verdade fica em
//! `crate::fila_export` (outro processo renderiza enquanto se edita).

use super::*;
use crate::fila_export::{self, Estado, Trabalho};

const ABERTA: &str = "fila-aberta";

fn lista(ctx: &egui::Context) -> Vec<Trabalho> {
    // relida a cada segundo (quem escreve é o outro processo)
    let id = egui::Id::new("fila-lista");
    let agora = ctx.input(|i| i.time);
    let (lido, v): (f64, Vec<Trabalho>) = ctx.data(|d| d.get_temp(id)).unwrap_or((-10.0, Vec::new()));
    if agora - lido < 1.0 {
        return v;
    }
    let v = fila_export::listar();
    ctx.data_mut(|d| d.insert_temp(id, (agora, v.clone())));
    v
}

fn esquecer_lista(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<(f64, Vec<Trabalho>)>(egui::Id::new("fila-lista")));
}

impl OzVideo {
    /// Nome do projeto aberto (para a fila).
    fn nome_para_fila(&self) -> String {
        self.caminho.as_ref().and_then(|c| c.file_stem()).map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Sem título".into())
    }

    /// "Pôr na fila": guarda a cópia do projeto e volta a editar na hora.
    pub(super) fn por_na_fila(&mut self, ctx: &egui::Context, pedido: Result<exportar::Pedido, String>) {
        let r = pedido.and_then(|p| {
            let nome = self.nome_para_fila();
            fila_export::enfileirar(&mut self.sessao, &p, &nome)
        });
        match r {
            Ok(_) => {
                self.aviso = Some("Na fila: vai renderizar em segundo plano. Pode continuar editando ou abrir outro projeto.".into());
                esquecer_lista(ctx);
            }
            Err(e) => self.aviso = Some(format!("Não consegui pôr na fila: {e}")),
        }
    }

    /// Botão "Fila" no topo (só aparece quando há algo na fila).
    pub(super) fn botao_fila(&mut self, ui: &mut Ui) {
        let v = lista(ui.ctx());
        if v.is_empty() {
            return;
        }
        let ativos = v.iter().filter(|t| matches!(t.estado, Estado::Esperando | Estado::Renderizando)).count();
        let rotulo = if ativos > 0 {
            let andando = v.iter().find(|t| t.estado == Estado::Renderizando).map(|t| format!(" · {:.0}%", t.progresso * 100.0)).unwrap_or_default();
            format!("Fila {ativos}{andando}")
        } else {
            "Fila ✓".to_string()
        };
        if botao_pilula(ui, &rotulo, false, None).on_hover_text("Exportações em segundo plano").clicked() {
            let id = egui::Id::new(ABERTA);
            let aberta: bool = ui.ctx().data(|d| d.get_temp(id)).unwrap_or(false);
            ui.ctx().data_mut(|d| d.insert_temp(id, !aberta));
        }
        if ativos > 0 {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        }
    }

    pub(super) fn janela_fila(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new(ABERTA);
        let mut aberta: bool = ctx.data(|d| d.get_temp(id)).unwrap_or(false);
        if !aberta {
            return;
        }
        let v = lista(ctx);
        egui::Window::new("Fila de exportação").open(&mut aberta).collapsible(false).resizable(true).default_width(460.0).show(ctx, |ui| {
            ui.label(egui::RichText::new("Renderiza uma de cada vez, em segundo plano. Pode editar, abrir outro projeto ou fechar o OZ Vídeo.").small().color(TEXTO_FRACO));
            ui.add_space(8.0);
            if v.is_empty() {
                ui.label("Nada na fila.");
            }
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for t in v.iter().rev() {
                    cartao(ui, |ui| {
                        let arq = std::path::Path::new(&t.saida).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&t.nome).strong());
                            ui.label(egui::RichText::new(format!("→ {arq}")).small().color(TEXTO_FRACO));
                        });
                        match t.estado {
                            Estado::Esperando => {
                                ui.label(egui::RichText::new("Esperando a vez").small().color(TEXTO_FRACO));
                            }
                            Estado::Renderizando => {
                                ui.add(egui::ProgressBar::new(t.progresso).show_percentage());
                            }
                            Estado::Pronto => {
                                ui.label(egui::RichText::new(format!("Pronto em {:.0} s", t.segundos)).small().color(DESTAQUE));
                            }
                            Estado::Falhou => {
                                ui.label(egui::RichText::new(format!("Falhou: {}", t.erro.clone().unwrap_or_default())).small().color(Color32::from_rgb(230, 90, 80)));
                            }
                            Estado::Cancelado => {
                                ui.label(egui::RichText::new("Cancelado").small().color(TEXTO_FRACO));
                            }
                        }
                        ui.horizontal(|ui| {
                            if matches!(t.estado, Estado::Esperando | Estado::Renderizando) && ui.small_button("Cancelar").clicked() {
                                fila_export::cancelar(&t.id);
                                esquecer_lista(ctx);
                            }
                            if t.estado == Estado::Pronto && ui.small_button("Mostrar na pasta").clicked() {
                                let _ = std::process::Command::new("explorer").arg(format!("/select,{}", t.saida)).spawn();
                            }
                        });
                    });
                    ui.add_space(6.0);
                }
            });
            if v.iter().any(|t| matches!(t.estado, Estado::Pronto | Estado::Falhou | Estado::Cancelado)) {
                ui.add_space(4.0);
                if ui.button("Limpar os terminados").clicked() {
                    fila_export::limpar_terminados();
                    esquecer_lista(ctx);
                }
            }
        });
        ctx.data_mut(|d| d.insert_temp(id, aberta));
    }
}
