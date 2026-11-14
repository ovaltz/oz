//! Cartão BATIDA no painel do clipe de música: analisa o ritmo numa thread (com progresso),
//! mostra o BPM, marca as batidas na timeline (todas, a cada 2 ou a cada 4), corta o clipe de
//! vídeo escolhido nas batidas e liga o ímã nas batidas. O trabalho fica em `crate::batidas`.

use super::*;
use crate::batidas;

/// Estado do ritmo e dos movimentos (guardado no app).
pub(super) struct EstadoRitmo {
    tarefa: Option<batidas::Tarefa>,
    /// Último resultado: clipe de música analisado e os tempos (s desde o começo dele).
    pub resultado: Option<(ClipId, batidas::Resultado)>,
    /// Marcar só uma a cada N batidas (1, 2, 4).
    pub a_cada: usize,
    /// O ímã da timeline gruda nas batidas.
    pub ima: bool,
    /// Clipe de vídeo para "Cortar na batida".
    pub video_corte: Option<ClipId>,
    // movimentos (ver movimentos_ui)
    pub movimento: crate::movimentos::Movimento,
    pub intensidade: f64,
    pub sincronizar: bool,
}

impl Default for EstadoRitmo {
    fn default() -> Self {
        EstadoRitmo {
            tarefa: None,
            resultado: None,
            a_cada: 1,
            ima: false,
            video_corte: None,
            movimento: crate::movimentos::Movimento::ZoomLento,
            intensidade: 100.0,
            sincronizar: false,
        }
    }
}

impl OzVideo {
    /// Vê se a análise terminou (chamado a cada quadro pelo trilho).
    pub(super) fn atualizar_batidas(&mut self) {
        let Some(t) = &self.ritmo.tarefa else { return };
        if let batidas::Estado::Pronto(r) = t.estado() {
            let clipe = t.clipe;
            self.ritmo.tarefa = None;
            match r {
                Ok(r) if r.batidas.is_empty() => self.aviso = Some("Não achei um ritmo claro nesse som.".into()),
                Ok(r) => self.ritmo.resultado = Some((clipe, r)),
                Err(e) => self.aviso = Some(e),
            }
        }
    }

    fn analisar_batidas(&mut self, clipe: ClipId) {
        if let Some(t) = self.ritmo.tarefa.take() {
            t.cancelar();
        }
        match batidas::Tarefa::comecar(&self.sessao, clipe, Some(self.ctx_ultimo.clone())) {
            Ok(t) => self.ritmo.tarefa = Some(t),
            Err(e) => self.aviso = Some(e),
        }
    }

    /// Botão "Batida" do trilho: escolhe a música (a selecionada, ou a primeira) e analisa.
    pub(super) fn acao_batida(&mut self) {
        let sel = self.selecionado.and_then(|id| self.clipe(id)).filter(|c| c.tipo == Tipo::Audio).map(|c| c.id);
        let musica = sel.or_else(|| self.trilhas.iter().flat_map(|t| &t.clipes).find(|c| self.cor_do_clipe(c) == COR_MUSICA).map(|c| c.id));
        match musica {
            Some(id) => {
                self.selecionar(id);
                self.analisar_batidas(id);
            }
            None => self.aviso = Some("Coloque uma música na timeline para achar as batidas.".into()),
        }
    }

    /// Batidas na timeline (da última música analisada), já filtradas pelo "a cada N".
    pub(super) fn batidas_na_timeline(&self) -> Vec<Tick> {
        let Some((clipe, r)) = &self.ritmo.resultado else { return Vec::new() };
        batidas::na_timeline(&self.sessao, *clipe, &batidas::a_cada(&r.batidas, self.ritmo.a_cada))
    }

    /// Alvos extras do ímã quando "Ímã nas batidas" está ligado.
    pub(super) fn alvos_batida(&self) -> Vec<Tick> {
        if self.ritmo.ima { self.batidas_na_timeline() } else { Vec::new() }
    }

    pub(super) fn painel_batidas(&mut self, ui: &mut Ui, c: &Clipe) {
        self.atualizar_batidas();
        rotulo(ui, "BATIDA");
        ui.add_space(8.0);
        if let Some(t) = &self.ritmo.tarefa {
            let mut cancelar = false;
            if let batidas::Estado::Andando(f) = t.estado() {
                ui.add(egui::ProgressBar::new(f).show_percentage().text("Ouvindo o ritmo…"));
                cancelar = ui.button("Cancelar").clicked();
            }
            if cancelar {
                if let Some(t) = self.ritmo.tarefa.take() {
                    t.cancelar();
                }
            }
            return;
        }
        let deste = self.ritmo.resultado.as_ref().filter(|(id, _)| *id == c.id).map(|(_, r)| (r.bpm, r.batidas.len()));
        let Some((bpm, n)) = deste else {
            if ui.button("Achar as batidas").on_hover_text("Ouve a música e acha o BPM e cada batida (no seu PC, sem internet)").clicked() {
                self.analisar_batidas(c.id);
            }
            return;
        };
        ui.label(egui::RichText::new(format!("{bpm:.0} BPM · {n} batidas")).font(tema::mono(12.0)).color(TEXTO));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("A cada").size(12.5));
            segmentado(ui, &mut self.ritmo.a_cada, &[(1, "1"), (2, "2"), (4, "4")]);
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Marcar batidas").on_hover_text("Põe um marcador na timeline em cada batida (Ctrl+Z desfaz tudo)").clicked() {
                let ts = self.batidas_na_timeline();
                match batidas::marcar(&mut self.sessao, &ts) {
                    Ok(_) => self.depois_de_editar(Ok(())),
                    Err(e) => self.depois_de_editar(Err(e)),
                }
            }
            if ui.button("De novo").on_hover_text("Analisa outra vez (depois de aparar a música)").clicked() {
                self.analisar_batidas(c.id);
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            chave(ui, &mut self.ritmo.ima).on_hover_text("Ao arrastar clipes, eles grudam nas batidas");
            ui.label(egui::RichText::new("Ímã nas batidas").size(12.5));
        });
        ui.add_space(8.0);
        // cortar um clipe de vídeo nas batidas
        let videos: Vec<(ClipId, String)> = self.trilhas.iter().flat_map(|t| &t.clipes).filter(|v| v.tipo == Tipo::Video && v.inicio < c.fim && v.fim > c.inicio).map(|v| (v.id, v.nome.clone())).collect();
        if videos.is_empty() {
            ui.label(egui::RichText::new("Nenhum vídeo embaixo da música para cortar.").small().color(TEXTO_FRACO));
            return;
        }
        if !self.ritmo.video_corte.is_some_and(|v| videos.iter().any(|(id, _)| *id == v)) {
            self.ritmo.video_corte = Some(videos[0].0);
        }
        let atual = videos.iter().find(|(id, _)| Some(*id) == self.ritmo.video_corte).map(|(_, n)| n.clone()).unwrap_or_default();
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt(("video-corte", c.id.0)).selected_text(atual).width(130.0).show_ui(ui, |ui| {
                for (id, nome) in &videos {
                    ui.selectable_value(&mut self.ritmo.video_corte, Some(*id), nome);
                }
            });
            if ui.button("Cortar na batida").on_hover_text("Corta o vídeo escolhido em cada batida (a cada N) que cai dentro dele; Ctrl+Z desfaz tudo").clicked() {
                if let Some(v) = self.ritmo.video_corte {
                    let ts = self.batidas_na_timeline();
                    let r = batidas::cortar(&mut self.sessao, v, &ts).and_then(|n| if n == 0 { Err("Nenhuma batida cai dentro desse vídeo.".to_string()) } else { Ok(()) });
                    self.depois_de_editar(r);
                }
            }
        });
    }
}
