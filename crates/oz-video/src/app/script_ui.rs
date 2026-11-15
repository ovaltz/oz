//! Janela "Script": pede ao Claude (pelo site ou pela chave) um script com o que a pessoa quer,
//! cola a resposta, confere os passos e roda tudo num passo só do Ctrl+Z.

use super::*;
use crate::script_oz;

#[derive(Default)]
pub(super) struct JanelaScript {
    pub aberta: bool,
    pub pedido: String,
    pub colado: String,
    pub resultado: Option<(bool, String)>,
    pub pedindo: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
}

impl OzVideo {
    pub(super) fn abrir_script(&mut self) {
        self.script.aberta = true;
    }

    pub(super) fn janela_script(&mut self, ctx: &egui::Context) {
        if !self.script.aberta {
            return;
        }
        if let Some(rx) = &self.script.pedindo {
            match rx.try_recv() {
                Ok(Ok(t)) => {
                    self.script.colado = t;
                    self.script.pedindo = None;
                }
                Ok(Err(e)) => {
                    self.script.resultado = Some((false, e));
                    self.script.pedindo = None;
                }
                Err(_) => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
            }
        }
        let mut aberta = true;
        let mut rodar = false;
        egui::Window::new("Script").open(&mut aberta).default_width(560.0).resizable(true).collapsible(false).show(ctx, |ui| {
            ui.label(egui::RichText::new("Peça ao Claude o que quer fazer no projeto; ele devolve um script que o OZ Vídeo executa. Tudo vira um passo só do Ctrl+Z.").small().color(TEXTO_FRACO));
            ui.add_space(10.0);
            ui.label(egui::RichText::new("1. O QUE VOCÊ QUER").font(tema::mono(10.5)).color(ROTULO));
            ui.add(egui::TextEdit::multiline(&mut self.script.pedido).hint_text("Ex.: corte o vídeo a cada 3 segundos e ponha um marcador em cada corte").desired_rows(3).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                if ui.button("Copiar pedido para o Claude").on_hover_text("Cole numa conversa nova em claude.ai e traga a resposta para o campo 2").clicked() {
                    let texto = script_oz::pedido(&self.sessao, &self.script.pedido);
                    ui.ctx().copy_text(texto);
                    self.script.resultado = Some((true, "Pedido copiado. Cole no claude.ai, copie a resposta e cole no campo 2.".into()));
                }
                let chave = if cfg!(test) { None } else { ia::chave_salva() };
                if let Some(chave) = chave {
                    if self.script.pedindo.is_some() {
                        ui.spinner();
                        ui.label("Pedindo ao Claude…");
                    } else if ui.add_enabled(!self.script.pedido.trim().is_empty(), egui::Button::new("Pedir ao Claude")).on_hover_text("Usa a chave salva no botão IA").clicked() {
                        let texto = script_oz::pedido(&self.sessao, &self.script.pedido);
                        let esquema = json!({"type": "object", "properties": {"resumo": {"type": "string"}, "passos": {"type": "array", "items": {"type": "object", "properties": {"cmd": {"type": "string"}, "params": {"type": "object"}, "nota": {"type": "string"}}, "required": ["cmd"]}}}, "required": ["passos"]});
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(ia::pedir_json(&chave, "Você escreve scripts para o editor OZ Vídeo.", &texto, &esquema));
                        });
                        self.script.pedindo = Some(rx);
                    }
                }
            });
            ui.add_space(12.0);
            ui.label(egui::RichText::new("2. O SCRIPT (COLE A RESPOSTA DO CLAUDE)").font(tema::mono(10.5)).color(ROTULO));
            egui::ScrollArea::vertical().id_salt("script-colado").max_height(160.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut self.script.colado).code_editor().desired_rows(6).desired_width(f32::INFINITY));
            });
            ui.add_space(8.0);
            // os passos lidos, com o que estiver errado em destaque
            if !self.script.colado.trim().is_empty() {
                match script_oz::ler(&self.script.colado) {
                    Ok(sc) => {
                        let erros = script_oz::conferir(&sc);
                        if let Some(r) = &sc.resumo {
                            ui.label(egui::RichText::new(r).font(tema::forte(13.0)));
                        }
                        egui::ScrollArea::vertical().id_salt("script-passos").max_height(150.0).show(ui, |ui| {
                            for (i, p) in sc.passos.iter().enumerate() {
                                let erro = erros.iter().find(|(k, _)| *k == i).map(|(_, e)| e.clone());
                                let texto = format!("{}. {}", i + 1, p.nota.clone().unwrap_or_else(|| p.cmd.clone()));
                                match erro {
                                    Some(e) => ui.label(egui::RichText::new(format!("{texto} — {e}")).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A))),
                                    None => ui.label(egui::RichText::new(texto).small().color(TEXTO_2)),
                                };
                            }
                        });
                        ui.add_space(8.0);
                        let botao = egui::Button::new(egui::RichText::new(format!("Executar {} passo{}", sc.passos.len(), if sc.passos.len() == 1 { "" } else { "s" })).color(FUNDO)).fill(DESTAQUE);
                        if ui.add_enabled(erros.is_empty(), botao).clicked() {
                            rodar = true;
                        }
                    }
                    Err(e) => {
                        ui.label(egui::RichText::new(e).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
                    }
                }
            }
            if let Some((ok, m)) = &self.script.resultado {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(m).small().color(if *ok { TEXTO_FRACO } else { Color32::from_rgb(0xE5, 0x8A, 0x6A) }));
            }
        });
        if rodar && let Ok(sc) = script_oz::ler(&self.script.colado) {
            match script_oz::executar(&mut self.sessao, &sc) {
                Ok(n) => {
                    self.script.resultado = Some((true, format!("Feito: {n} passo(s). Ctrl+Z desfaz o script inteiro.")));
                    self.depois_de_editar(Ok(()));
                }
                Err((i, e)) => self.script.resultado = Some((false, format!("Parou no passo {}: {e}. Nada foi mudado.", i + 1))),
            }
        }
        self.script.aberta = aberta;
    }
}
