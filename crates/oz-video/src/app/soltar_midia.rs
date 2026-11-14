//! Timeline principal: soltar um cartão da Mídia (ou um preset) na trilha e no tempo onde o
//! mouse soltou, com um "fantasma" do clipe durante o arraste (com ímã); e a caixa de seleção
//! (arrastar num espaço vazio das trilhas escolhe todos os clipes que ela encosta).

use super::*;

#[derive(Default)]
pub(super) struct EstadoSoltar {
    /// O fantasma do arraste: começo, fim, trilha e nome (também lido pelos testes).
    pub fantasma: Option<(Tick, Tick, String, String)>,
    /// Duração dos presets já lidos (não abre o arquivo a cada quadro).
    duracao_presets: HashMap<std::path::PathBuf, Tick>,
}

impl OzVideo {
    fn duracao_da_carga(&mut self, c: &Carga) -> (Tick, String, bool) {
        match c {
            Carga::Item(i) => {
                let it = self.sessao.project.item(*i);
                let imagem = self.sessao.project.source_streams(*i).0;
                (it.map(|x| x.duration()).unwrap_or(regua::tick(5.0)), it.map(|x| x.name.clone()).unwrap_or_default(), imagem)
            }
            Carga::Preset(p) => {
                let d = *self.soltar.duracao_presets.entry(p.arquivo.clone()).or_insert_with(|| {
                    std::fs::read(&p.arquivo)
                        .ok()
                        .and_then(|b| oz_ponte::FonteMotion::from_bytes("preset", &b).ok())
                        .and_then(|f| f.projeto().comp(f.comp()).map(|c| Tick(c.duration.0)))
                        .filter(|t| t.0 > 0)
                        .unwrap_or(regua::tick(5.0))
                });
                (d, p.nome.clone(), true)
            }
        }
    }

    /// Chamado pela timeline principal a cada quadro: desenha o fantasma e, ao soltar, põe o clipe.
    pub(super) fn soltar_na_timeline(&mut self, ui: &Ui, p: &egui::Painter, linhas: &[(String, Rect)], pista: Rect, tolerancia: Tick) {
        let Some(carga) = egui::DragAndDrop::payload::<Carga>(ui.ctx()) else {
            self.soltar.fantasma = None;
            return;
        };
        let ponto = ui.ctx().pointer_latest_pos();
        let Some(pt) = ponto.filter(|pt| pista.contains(*pt)) else {
            self.soltar.fantasma = None;
            return;
        };
        let (dur, nome, imagem) = self.duracao_da_carga(&carga);
        // o clipe começa onde está o mouse; gruda pelo começo ou pelo fim (ímã)
        let bruto = Tick(self.regua.tempo(pt.x).0.max(0));
        let alvos = self.alvos_ima(None);
        let ini = match edicao::imantar(bruto, &alvos, tolerancia) {
            (i, Some(_)) => i,
            _ => match edicao::imantar(Tick(bruto.0 + dur.0), &alvos, tolerancia) {
                (f, Some(_)) => Tick((f.0 - dur.0).max(0)),
                _ => bruto,
            },
        };
        let letra = if imagem { 'V' } else { 'A' };
        let sob = linhas.iter().find(|(_, r)| r.y_range().contains(pt.y)).map(|(s, _)| s.clone());
        // trilha do tipo certo onde soltou; senão a primeira do tipo na tela (o motor escolhe a livre)
        let sigla = sob.clone().filter(|s| s.starts_with(letra));
        let linha = sigla.as_ref().and_then(|s| linhas.iter().find(|(x, _)| x == s)).or_else(|| linhas.iter().rev().find(|(s, _)| s.starts_with(letra)).filter(|_| letra == 'V').or_else(|| linhas.iter().find(|(s, _)| s.starts_with(letra))));
        let fim = Tick(ini.0 + dur.0);
        if let Some((s, r)) = linha {
            let caixa = Rect::from_x_y_ranges(self.regua.x(ini)..=self.regua.x(fim).max(self.regua.x(ini) + 4.0), (r.top() + 6.0)..=(r.bottom() - 6.0));
            p.rect(caixa, 5.0, Color32::from_white_alpha(28), Stroke::new(1.5, DESTAQUE), StrokeKind::Inside);
            p.text(caixa.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, cortar(&nome, 40), egui::FontId::proportional(12.0), TEXTO);
            p.vline(self.regua.x(ini), pista.y_range(), Stroke::new(1.0, DESTAQUE));
            self.soltar.fantasma = Some((ini, fim, s.clone(), nome));
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if ui.input(|i| i.pointer.any_released())
            && let Some(c) = egui::DragAndDrop::take_payload::<Carga>(ui.ctx())
        {
            self.soltar.fantasma = None;
            match &*c {
                Carga::Item(item) => {
                    let r = edicao::colocar_item_em(&mut self.sessao, *item, ini, sigla.as_deref());
                    let clip = r.as_ref().ok().and_then(|v| v["clip"].as_u64()).map(ClipId);
                    self.depois_de_editar(r.map(|_| ()));
                    if let Some(id) = clip {
                        self.selecionar(id);
                    }
                }
                Carga::Preset(pr) => self.aplicar_preset_em(pr, ini),
            }
        }
    }

    /// Caixa de seleção da timeline principal: escolhe os clipes que ela encosta (`somar`: junta
    /// aos já escolhidos, com Shift ou Ctrl).
    pub(super) fn selecionar_caixa(&mut self, r: Rect, somar: bool) {
        let mut achados: Vec<ClipId> = Vec::new();
        for (tr, (_, linha)) in self.trilhas.iter().zip(&self.linhas_tela) {
            if !linha.y_range().intersects(r.y_range()) {
                continue;
            }
            for c in &tr.clipes {
                let x = egui::Rangef::new(self.regua.x(c.inicio), self.regua.x(c.fim));
                if x.intersects(r.x_range()) {
                    achados.extend(edicao::membros_do_grupo(&self.sessao, c.id));
                }
            }
        }
        if !somar {
            self.selecao.clear();
            self.selecionado = None;
        }
        for c in achados {
            if !self.selecao.contains(&c) {
                self.selecao.push(c);
            }
        }
        if self.selecionado.is_none() {
            self.selecionado = self.selecao.first().copied();
        }
        let todos = self.escolhidos();
        let _ = edicao::selecionar(&mut self.sessao, &todos);
    }
}
