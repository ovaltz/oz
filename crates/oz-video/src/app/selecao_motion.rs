//! Seleção de elementos do motion, na lógica do Illustrator e do After Effects:
//!
//! - **Prancheta (visor):** clique escolhe; Shift ou Ctrl soma/tira; arrastar no vazio desenha
//!   uma caixa de seleção (pega quem encosta); arrastar um escolhido move todos; as alças da
//!   caixa do grupo escalam e giram todos em volta do centro (Shift: giro de 15 em 15°).
//! - **Lista de elementos e timeline do motion:** clique escolhe; Ctrl soma/tira; Shift pega o
//!   intervalo.
//! - **Teclado:** Ctrl+A escolhe todos, Esc limpa, setas empurram 1 px (Shift: 10 px), Delete
//!   apaga todos os escolhidos, Ctrl+D duplica.
//!
//! O "elemento principal" (`camada_sel`) é o último escolhido: é o que os painéis mostram.

use oz_ponte::camadas;
use oz_ponte::selecao::{self, Alinhar, Base};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ModoSel {
    /// Só este.
    Unico,
    /// Soma ou tira este (Ctrl, ou Shift na prancheta).
    Alternar,
    /// Do principal até este (Shift na lista e na timeline).
    Faixa,
}

pub(super) enum ArrasteSel {
    /// Move todos; `aplicado`: quanto já andou neste gesto.
    Mover { camadas: Vec<usize>, aplicado: [f64; 2], de: [f64; 2], primeiro: bool },
    /// Puxar uma das 8 alças (Illustrator): `ret` é a caixa no começo do gesto.
    Redim { bases: Vec<oz_ponte::redimensionar::BaseTamanho>, ret: selecao::Ret, alca: oz_ponte::redimensionar::Alca, de: [f64; 2], primeiro: bool },
    Girar { bases: Vec<Base>, centro: [f64; 2], de: [f64; 2], primeiro: bool },
    /// Caixa de seleção (em pixels da composição); `somar`: com Shift/Ctrl soma à seleção.
    Caixa { de: [f64; 2], ate: [f64; 2], somar: bool },
}

impl OzVideo {
    fn quantas_camadas(&self) -> usize {
        self.motion.as_ref().map_or(0, |m| m.faixas.len())
    }

    /// Os elementos escolhidos, de cima para baixo.
    pub(super) fn selecao(&self) -> Vec<usize> {
        let n = self.quantas_camadas();
        let Some(p) = self.camada_sel.filter(|p| *p < n) else { return Vec::new() };
        if self.sel_motion.contains(&p) {
            let mut v: Vec<usize> = self.sel_motion.iter().copied().filter(|i| *i < n).collect();
            v.sort_unstable();
            v.dedup();
            v
        } else {
            vec![p]
        }
    }

    pub(super) fn selecionar_camada(&mut self, i: usize, modo: ModoSel) {
        let atual = self.selecao();
        match modo {
            ModoSel::Unico => {
                self.camada_sel = Some(i);
                self.sel_motion = vec![i];
            }
            ModoSel::Alternar => {
                let mut s = atual;
                if let Some(k) = s.iter().position(|x| *x == i) {
                    s.remove(k);
                    if self.camada_sel == Some(i) {
                        self.camada_sel = s.last().copied();
                    }
                } else {
                    s.push(i);
                    self.camada_sel = Some(i);
                }
                self.sel_motion = s;
            }
            ModoSel::Faixa => {
                let de = self.camada_sel.unwrap_or(i);
                let (a, b) = (de.min(i), de.max(i));
                self.sel_motion = (a..=b).collect();
                self.camada_sel = Some(i);
            }
        }
    }

    pub(super) fn limpar_selecao(&mut self) {
        self.camada_sel = None;
        self.sel_motion.clear();
    }

    pub(super) fn selecionar_todas(&mut self) {
        let n = self.quantas_camadas();
        if n == 0 {
            return;
        }
        self.sel_motion = (0..n).collect();
        self.camada_sel = Some(self.camada_sel.filter(|i| *i < n).unwrap_or(0));
    }

    /// O modo pelo teclado: Ctrl soma/tira; Shift soma/tira na prancheta e pega o intervalo nas
    /// listas.
    pub(super) fn modo_pelo_teclado(ui: &Ui, lista: bool) -> ModoSel {
        let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
        match (ctrl, shift) {
            (true, _) => ModoSel::Alternar,
            (false, true) if lista => ModoSel::Faixa,
            (false, true) => ModoSel::Alternar,
            _ => ModoSel::Unico,
        }
    }

    /// Apaga todos os escolhidos (o motion fica com pelo menos um elemento).
    pub(super) fn apagar_selecao(&mut self) {
        let mut sel = self.selecao();
        let n = self.quantas_camadas();
        if sel.is_empty() {
            return;
        }
        if sel.len() >= n {
            sel.pop();
            if sel.is_empty() {
                self.aviso = Some("O motion precisa de pelo menos um elemento.".into());
                return;
            }
        }
        let apagar = sel.clone();
        self.editar_motion(true, move |p, c, _| {
            let mut ok = false;
            for i in apagar.iter().rev() {
                ok |= oz_ponte::criar::apagar_camada(p, c, *i);
            }
            camadas::limpar_referencias(p, c);
            ok
        });
        self.keys_sel.clear();
        let resta = self.quantas_camadas();
        self.sel_motion.clear();
        self.camada_sel = (resta > 0).then(|| sel[0].min(resta - 1));
    }

    /// Duplica todos os escolhidos; as cópias ficam escolhidas.
    pub(super) fn duplicar_selecao(&mut self) {
        let sel = self.selecao();
        if sel.is_empty() {
            return;
        }
        let copias = sel.clone();
        self.editar_motion(true, move |p, c, _| {
            // de baixo para cima: cada cópia entra logo acima do original sem mudar os índices
            // dos que ainda faltam
            let mut ok = false;
            for i in copias.iter().rev() {
                ok |= camadas::duplicar(p, c, *i).is_some();
            }
            ok
        });
        // depois de duplicar, o original k vira k + (quantos vinham antes dele) + 1 e a cópia
        // fica logo acima
        let novas: Vec<usize> = sel.iter().enumerate().map(|(k, i)| i + k).collect();
        self.sel_motion = novas.clone();
        self.camada_sel = novas.last().copied();
    }

    /// Empurra os escolhidos (setas).
    pub(super) fn empurrar_selecao(&mut self, dx: f64, dy: f64) {
        let sel = self.selecao();
        if sel.is_empty() {
            return;
        }
        self.editar_motion(true, move |p, c, _| selecao::deslocar(p, c, &sel, dx, dy));
    }

    /// Escalona os escolhidos, de cima para baixo na lista.
    pub(super) fn escalonar_selecao(&mut self) {
        let sel = self.selecao();
        let Some(m) = &self.motion else { return };
        if sel.len() < 2 {
            return;
        }
        let fps = camadas::ler_motion(m.fonte.projeto(), m.fonte.comp()).map_or(30.0, |c| c.fps).max(1.0);
        let passo = Tick((filmcraft_time::TICKS_PER_SECOND as f64 * f64::from(self.escalonar_quadros) / fps).round() as i64);
        self.editar_motion(true, move |p, c, _| oz_ponte::barras::escalonar(p, c, &sel, passo));
    }

    /// Alinha ou distribui os escolhidos. `ao_video`: em relação ao quadro do vídeo.
    pub(super) fn alinhar_selecao(&mut self, modo: Option<Alinhar>, distribuir_h: Option<bool>, ao_video: bool) {
        let Some(m) = &self.motion else { return };
        let sel = self.selecao();
        let t = effectcraft_time::Tick(m.mapa.video_para_motion(self.cursor).0);
        let caixas: Vec<(usize, selecao::Cantos)> = oz_ponte::timeline_motion::caixas_para_selecao(m.fonte.projeto(), m.fonte.comp(), t).into_iter().filter(|(i, _)| sel.contains(i)).collect();
        let quadro = m.fonte.projeto().comp(m.fonte.comp()).map(|c| (f64::from(c.width), f64::from(c.height)));
        let d = match (modo, distribuir_h) {
            (Some(a), _) => selecao::alinhar(&caixas, a, if ao_video || caixas.len() < 2 { quadro } else { None }),
            (None, Some(h)) => selecao::distribuir(&caixas, h),
            _ => return,
        };
        if d.is_empty() {
            return;
        }
        self.editar_motion(true, move |p, c, _| selecao::aplicar_deslocamentos(p, c, &d));
    }

    /// A prancheta com o motion aberto: escolher, mover, escalar e girar um ou vários elementos.
    pub(super) fn alcas_no_motion(&mut self, ui: &mut Ui, r: Rect) {
        let Some((mapa, _, _)) = self.mapa_tela_motion(r) else { return };
        let Some(inversa) = mapa.inverse() else { return };
        let para_tela = |p: [f64; 2]| {
            let v = mapa.apply(filmcraft_geom::Vec2::new(p[0], p[1]));
            Pos2::new(v.x as f32, v.y as f32)
        };
        let da_tela = |p: Pos2| {
            let v = inversa.apply(filmcraft_geom::Vec2::new(f64::from(p.x), f64::from(p.y)));
            [v.x, v.y]
        };
        let Some(m) = &self.motion else { return };
        if !m.mapa.visivel_em(self.cursor) {
            return;
        }
        let t_motion = effectcraft_time::Tick(m.mapa.video_para_motion(self.cursor).0);
        let travadas: Vec<bool> = m.fonte.projeto().comp(m.fonte.comp()).map(|c| c.layers.iter().map(|l| l.switches.locked).collect()).unwrap_or_default();
        // elementos travados ficam de fora da prancheta (só se escolhe pela lista)
        let caixas: Vec<(usize, selecao::Cantos)> = oz_ponte::timeline_motion::caixas_para_selecao(m.fonte.projeto(), m.fonte.comp(), t_motion).into_iter().filter(|(i, _)| !travadas.get(*i).copied().unwrap_or(false)).collect();
        let clip = m.clip;
        let sob = |p: [f64; 2]| caixas.iter().find(|(_, c)| alcas::Caixa { clip: clip, cantos: *c }.contem(p)).map(|(i, _)| *i);
        let sel = self.selecao();
        // a caixa com alças: a do elemento (girada junto) ou a do grupo
        let caixa_alcas: Option<selecao::Cantos> = match sel.len() {
            0 => None,
            1 => caixas.iter().find(|(i, _)| *i == sel[0]).map(|(_, c)| *c),
            _ => selecao::ret_do_grupo(caixas.iter().filter(|(i, _)| sel.contains(i)).map(|(_, c)| c)).map(selecao::cantos_de),
        };
        let alca_sob = |p: Pos2, c: &selecao::Cantos| -> Option<oz_ponte::redimensionar::Alca> {
            let pts = oito_alcas(&afastar(&c.map(para_tela)));
            oz_ponte::redimensionar::Alca::TODAS.iter().zip(pts).filter(|(_, q)| q.distance(p) <= PEGA_ALCA).min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p))).map(|(a, _)| *a)
        };
        let girar_sob = |p: Pos2, c: &selecao::Cantos| alca_de_girar(&afastar(&c.map(para_tela))).is_some_and(|a| a.distance(p) <= PEGA_ALCA);

        let resp = ui.interact(r.expand(PEGA_ALCA + 30.0), ui.id().with("visor-motion"), Sense::click_and_drag());
        if resp.drag_started() || resp.clicked() {
            soltar_foco(ui.ctx());
        }
        if let Some(p) = resp.hover_pos() {
            let icone = match (&self.arraste_sel, &caixa_alcas) {
                (Some(ArrasteSel::Redim { alca, .. }), _) => Some(cursor_da_alca(*alca)),
                (Some(ArrasteSel::Mover { .. }), _) => Some(egui::CursorIcon::Move),
                (Some(ArrasteSel::Girar { .. }), _) => Some(egui::CursorIcon::Alias),
                (Some(ArrasteSel::Caixa { .. }), _) => Some(egui::CursorIcon::Crosshair),
                (_, Some(c)) if girar_sob(p, c) => Some(egui::CursorIcon::Alias),
                (_, Some(c)) if alca_sob(p, c).is_some() => alca_sob(p, c).map(cursor_da_alca),
                _ => sob(da_tela(p)).map(|_| egui::CursorIcon::Move),
            };
            if let Some(i) = icone {
                ui.ctx().set_cursor_icon(i);
            }
        }
        let modo = Self::modo_pelo_teclado(ui, false);
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
        {
            match sob(da_tela(p)) {
                Some(i) => self.selecionar_camada(i, modo),
                None if modo == ModoSel::Unico => self.limpar_selecao(),
                None => {}
            }
        }
        let t = self.cursor;
        if resp.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
        {
            let de = da_tela(o);
            let bases_e_centro = |s: &Self, c: &selecao::Cantos| {
                let m = s.motion.as_ref()?;
                let b = selecao::bases(m.fonte.projeto(), m.fonte.comp(), &s.selecao(), &m.mapa, t);
                Some((b, selecao::centro(selecao::ret_de(c))))
            };
            self.arraste_sel = match &caixa_alcas {
                Some(c) if girar_sob(o, c) => bases_e_centro(self, c).map(|(bases, centro)| ArrasteSel::Girar { bases, centro, de, primeiro: true }),
                Some(c) if alca_sob(o, c).is_some() => {
                    let alca = alca_sob(o, c).unwrap_or(oz_ponte::redimensionar::Alca { h: 1, v: 1 });
                    self.motion.as_ref().map(|m| ArrasteSel::Redim { bases: oz_ponte::redimensionar::bases(m.fonte.projeto(), m.fonte.comp(), &self.selecao(), &m.mapa, t), ret: selecao::ret_de(c), alca, de, primeiro: true })
                }
                _ => match sob(de) {
                    Some(i) => {
                        if !sel.contains(&i) {
                            self.selecionar_camada(i, if modo == ModoSel::Unico { ModoSel::Unico } else { ModoSel::Alternar });
                        }
                        Some(ArrasteSel::Mover { camadas: self.selecao(), aplicado: [0.0, 0.0], de, primeiro: true })
                    }
                    None => Some(ArrasteSel::Caixa { de, ate: de, somar: modo != ModoSel::Unico }),
                },
            };
        }
        if resp.dragged()
            && let Some(p) = resp.interact_pointer_pos()
        {
            let agora = da_tela(p);
            let shift = ui.input(|i| i.modifiers.shift);
            enum Passo {
                Deslocar(Vec<usize>, f64, f64, bool),
                Redim(Vec<oz_ponte::redimensionar::BaseTamanho>, selecao::Ret, selecao::Ret, bool),
                Girar(Vec<Base>, [f64; 2], f64, bool),
            }
            let passo = match &mut self.arraste_sel {
                Some(ArrasteSel::Mover { camadas, aplicado, de, primeiro }) => {
                    let total = [(agora[0] - de[0]).round(), (agora[1] - de[1]).round()];
                    let (dx, dy) = (total[0] - aplicado[0], total[1] - aplicado[1]);
                    *aplicado = total;
                    (dx != 0.0 || dy != 0.0).then(|| Passo::Deslocar(camadas.clone(), dx, dy, std::mem::replace(primeiro, false)))
                }
                Some(ArrasteSel::Redim { bases, ret, alca, de, primeiro }) => {
                    let alt = ui.input(|i| i.modifiers.alt);
                    let nova = oz_ponte::redimensionar::nova_caixa(*ret, *alca, *de, agora, shift, alt);
                    Some(Passo::Redim(bases.clone(), *ret, nova, std::mem::replace(primeiro, false)))
                }
                Some(ArrasteSel::Girar { bases, centro, de, primeiro }) => Some(Passo::Girar(bases.clone(), *centro, alcas::angulo_girado(0.0, alcas::giro(*centro, *de, agora), shift), std::mem::replace(primeiro, false))),
                Some(ArrasteSel::Caixa { ate, .. }) => {
                    *ate = agora;
                    None
                }
                None => None,
            };
            match passo {
                Some(Passo::Deslocar(c, dx, dy, novo)) => self.editar_motion(novo, move |p, co, _| selecao::deslocar(p, co, &c, dx, dy)),
                Some(Passo::Redim(b, de_r, para_r, novo)) => self.editar_motion(novo, move |p, co, mp| oz_ponte::redimensionar::aplicar(p, co, &b, mp, t, de_r, para_r)),
                Some(Passo::Girar(b, centro, g, novo)) => self.editar_motion(novo, move |p, co, mp| selecao::girar(p, co, &b, mp, t, centro, g)),
                None => {}
            }
        }
        if resp.drag_stopped() {
            if let Some(ArrasteSel::Caixa { de, ate, somar }) = self.arraste_sel.take() {
                let pegos = selecao::dentro_da_caixa(&caixas, de, ate);
                if !somar {
                    self.limpar_selecao();
                }
                for i in pegos {
                    if !self.selecao().contains(&i) {
                        self.selecionar_camada(i, ModoSel::Alternar);
                    }
                }
            }
            self.arraste_sel = None;
        }

        // desenho (depois da edição deste quadro: caixas atualizadas)
        let pintor = ui.painter_at(r.expand(PEGA_ALCA + 30.0));
        let Some(m) = &self.motion else { return };
        let caixas: Vec<(usize, selecao::Cantos)> = oz_ponte::timeline_motion::caixas_para_selecao(m.fonte.projeto(), m.fonte.comp(), t_motion);
        let sel = self.selecao();
        if let Some(h) = resp.hover_pos().and_then(|h| caixas.iter().find(|(i, c)| !travadas.get(*i).copied().unwrap_or(false) && alcas::Caixa { clip: m.clip, cantos: *c }.contem(da_tela(h))))
            && !sel.contains(&h.0)
        {
            pintor.add(egui::Shape::closed_line(h.1.iter().map(|k| para_tela(*k)).collect(), Stroke::new(1.0, Color32::from_white_alpha(120))));
        }
        let fino = Stroke::new(1.0, COR_MOTION);
        for (_, c) in caixas.iter().filter(|(i, _)| sel.contains(i)) {
            pintor.add(egui::Shape::closed_line(c.iter().map(|k| para_tela(*k)).collect(), fino));
        }
        let alcas_agora: Option<selecao::Cantos> = match sel.len() {
            0 => None,
            1 => caixas.iter().find(|(i, _)| *i == sel[0]).map(|(_, c)| *c),
            _ => selecao::ret_do_grupo(caixas.iter().filter(|(i, _)| sel.contains(i)).map(|(_, c)| c)).map(selecao::cantos_de),
        };
        if let Some(c) = alcas_agora {
            let pts: Vec<Pos2> = afastar(&c.map(para_tela)).to_vec();
            if sel.len() > 1 {
                pintor.add(egui::Shape::dashed_line(&[pts[0], pts[1], pts[2], pts[3], pts[0]], Stroke::new(1.2, COR_MOTION), 5.0, 3.0));
            } else {
                pintor.add(egui::Shape::closed_line(pts.clone(), Stroke::new(1.5, COR_MOTION)));
            }
            desenhar_alca_de_girar(&pintor, &pts, COR_MOTION);
            for k in oito_alcas(&[pts[0], pts[1], pts[2], pts[3]]) {
                pintor.rect(Rect::from_center_size(k, vec2(8.0, 8.0)), 1.5, DESTAQUE, Stroke::new(1.0, COR_MOTION), StrokeKind::Outside);
            }
        }
        if let Some(ArrasteSel::Caixa { de, ate, .. }) = &self.arraste_sel {
            let caixa = Rect::from_two_pos(para_tela(*de), para_tela(*ate));
            pintor.rect(caixa, 0.0, Color32::from_rgba_unmultiplied(0x9A, 0x6C, 0xC4, 28), Stroke::new(1.0, COR_MOTION), StrokeKind::Inside);
        }
    }

    /// ALINHAR (como no Illustrator): aparece com um ou mais elementos escolhidos.
    pub(super) fn painel_alinhar(&mut self, ui: &mut Ui) {
        let sel = self.selecao();
        if sel.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            rotulo(ui, "ALINHAR");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut v = self.alinhar_ao_video || sel.len() < 2;
                ui.add_enabled_ui(sel.len() > 1, |ui| {
                    if ui.selectable_label(v, egui::RichText::new("Vídeo").size(11.0)).on_hover_text("Alinhar ao quadro do vídeo").clicked() {
                        v = true;
                    }
                    if ui.selectable_label(!v, egui::RichText::new("Seleção").size(11.0)).on_hover_text("Alinhar uns aos outros").clicked() {
                        v = false;
                    }
                });
                if sel.len() > 1 {
                    self.alinhar_ao_video = v;
                }
            });
        });
        ui.add_space(6.0);
        let mut pedido: Option<(Option<Alinhar>, Option<bool>)> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            for a in Alinhar::TODOS {
                if botao_alinhar_icone(ui, Some(a), None, a.nome(), true) {
                    pedido = Some((Some(a), None));
                }
            }
            ui.add_space(3.0);
            for (h, nome) in [(true, "Distribuir na horizontal"), (false, "Distribuir na vertical")] {
                if botao_alinhar_icone(ui, None, Some(h), nome, sel.len() >= 3) {
                    pedido = Some((None, Some(h)));
                }
            }
        });
        if let Some((a, d)) = pedido {
            let video = self.alinhar_ao_video;
            self.alinhar_selecao(a, d, video);
        }
        if sel.len() > 1 {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                rotulo(ui, "ESCALONAR");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Escalonar").on_hover_text("Cada elemento começa alguns quadros depois do de cima (o de cima fica onde está)").clicked() {
                        self.escalonar_selecao();
                    }
                    let mut q = self.escalonar_quadros as f64;
                    if ui.add(egui::DragValue::new(&mut q).range(0.0..=60.0).speed(0.2).fixed_decimals(0).suffix(" quadros")).changed() {
                        self.escalonar_quadros = q.round() as u32;
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("{} elementos escolhidos · escala, rotação e opacidade valem para todos", sel.len())).size(11.0).color(ROTULO));
        }
        ui.add_space(12.0);
    }
}

/// A caixa das alças um pouco para fora do conteúdo (8 px na tela), para os quadradinhos não
/// cobrirem as letras.
/// As 8 alças (4 cantos e os meios dos lados) na ordem de `redimensionar::Alca::TODAS`.
fn oito_alcas(c: &[Pos2; 4]) -> [Pos2; 8] {
    let m = |a: Pos2, b: Pos2| Pos2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    [c[0], c[1], c[2], c[3], m(c[0], c[1]), m(c[1], c[2]), m(c[2], c[3]), m(c[3], c[0])]
}

/// Cursor de redimensionar certo para cada alça.
fn cursor_da_alca(a: oz_ponte::redimensionar::Alca) -> egui::CursorIcon {
    match (a.h, a.v) {
        (0, _) => egui::CursorIcon::ResizeVertical,
        (_, 0) => egui::CursorIcon::ResizeHorizontal,
        (h, v) if h == v => egui::CursorIcon::ResizeNwSe,
        _ => egui::CursorIcon::ResizeNeSw,
    }
}

fn afastar(c: &[Pos2; 4]) -> [Pos2; 4] {
    let centro = Pos2::new(c.iter().map(|p| p.x).sum::<f32>() / 4.0, c.iter().map(|p| p.y).sum::<f32>() / 4.0);
    c.map(|p| {
        let d = p - centro;
        let n = d.length();
        if n < 0.5 { p } else { p + d / n * 8.0 * std::f32::consts::SQRT_2 }
    })
}

/// Botão de alinhar com o desenho do alinhamento (sem ícone de fora). Devolve se foi clicado.
fn botao_alinhar_icone(ui: &mut Ui, a: Option<Alinhar>, dist_h: Option<bool>, dica: &str, ativo: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 26.0), if ativo { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    if ativo && resp.hovered() {
        p.rect_filled(r, 6.0, SELECIONADO);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let cor = if ativo { TEXTO_2 } else { BORDA_FORTE };
    let c = r.center();
    let linha = Stroke::new(1.2, cor);
    let bloco = |p: &egui::Painter, x0: f32, y0: f32, w: f32, h: f32| {
        p.rect_filled(Rect::from_min_size(c + vec2(x0, y0), vec2(w, h)), 1.0, cor);
    };
    match (a, dist_h) {
        (Some(Alinhar::Esquerda), _) => {
            p.line_segment([c + vec2(-7.0, -8.0), c + vec2(-7.0, 8.0)], linha);
            bloco(p, -5.0, -6.0, 10.0, 4.0);
            bloco(p, -5.0, 2.0, 6.0, 4.0);
        }
        (Some(Alinhar::CentroH), _) => {
            p.line_segment([c + vec2(0.0, -8.0), c + vec2(0.0, 8.0)], linha);
            bloco(p, -5.0, -6.0, 10.0, 4.0);
            bloco(p, -3.0, 2.0, 6.0, 4.0);
        }
        (Some(Alinhar::Direita), _) => {
            p.line_segment([c + vec2(7.0, -8.0), c + vec2(7.0, 8.0)], linha);
            bloco(p, -5.0, -6.0, 10.0, 4.0);
            bloco(p, -1.0, 2.0, 6.0, 4.0);
        }
        (Some(Alinhar::Topo), _) => {
            p.line_segment([c + vec2(-8.0, -7.0), c + vec2(8.0, -7.0)], linha);
            bloco(p, -6.0, -5.0, 4.0, 10.0);
            bloco(p, 2.0, -5.0, 4.0, 6.0);
        }
        (Some(Alinhar::CentroV), _) => {
            p.line_segment([c + vec2(-8.0, 0.0), c + vec2(8.0, 0.0)], linha);
            bloco(p, -6.0, -5.0, 4.0, 10.0);
            bloco(p, 2.0, -3.0, 4.0, 6.0);
        }
        (Some(Alinhar::Base), _) => {
            p.line_segment([c + vec2(-8.0, 7.0), c + vec2(8.0, 7.0)], linha);
            bloco(p, -6.0, -5.0, 4.0, 10.0);
            bloco(p, 2.0, -1.0, 4.0, 6.0);
        }
        (None, Some(true)) => {
            for x in [-7.0, 0.0, 7.0] {
                bloco(p, x - 1.5, -5.0, 3.0, 10.0);
            }
        }
        _ => {
            for y in [-7.0, 0.0, 7.0] {
                bloco(p, -5.0, y - 1.5, 10.0, 3.0);
            }
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ativo, dica));
    let resp = resp.on_hover_text(dica);
    ativo && resp.clicked()
}

/// Uma linha da lista de elementos, no jeito do After: olho, solo e cadeado à esquerda, número,
/// ícone do tipo e nome. Devolve a linha e qual chave foi clicada.
pub(super) enum ChaveLinha {
    Olho,
    Solo,
    Cadeado,
}

pub(super) struct LinhaCamada<'a> {
    pub numero: usize,
    pub icone: IconeCamada,
    pub nome: &'a str,
    pub escolhida: bool,
    pub principal: bool,
    pub visivel: bool,
    pub solo: bool,
    pub travada: bool,
}

pub(super) fn linha_camada_motion(ui: &mut Ui, l: &LinhaCamada) -> (egui::Response, Option<ChaveLinha>) {
    let largura = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 26.0), Sense::click_and_drag());
    let p = ui.painter().clone();
    if l.escolhida {
        p.rect_filled(r, 5.0, if l.principal { BORDA } else { SELECIONADO });
    } else if resp.hovered() {
        p.rect_filled(r, 5.0, SUPERFICIE);
    }
    let mut chave = None;
    let mut x = r.left() + 4.0;
    for (k, ligado, dica) in [(0u8, l.visivel, "Mostrar/esconder (olho)"), (1, l.solo, "Solo: mostra só os marcados"), (2, l.travada, "Travar: não se escolhe nem se move na prancheta")] {
        let b = Rect::from_min_size(Pos2::new(x, r.top() + 4.0), vec2(18.0, 18.0));
        let rb = ui.interact(b, resp.id.with(("chave", k)), Sense::click());
        let cor = if ligado { TEXTO_2 } else { Color32::from_gray(0x3A) };
        let cor = if rb.hovered() { Color32::WHITE } else { cor };
        let c = b.center();
        match k {
            0 => {
                // olho
                p.add(egui::Shape::closed_line(vec![c + vec2(-6.0, 0.0), c + vec2(-2.5, -3.5), c + vec2(2.5, -3.5), c + vec2(6.0, 0.0), c + vec2(2.5, 3.5), c + vec2(-2.5, 3.5)], Stroke::new(1.1, cor)));
                if ligado {
                    p.circle_filled(c, 1.8, cor);
                } else {
                    p.line_segment([c + vec2(-6.0, 5.0), c + vec2(6.0, -5.0)], Stroke::new(1.1, cor));
                }
            }
            1 => {
                // solo: um ponto cheio
                if ligado {
                    p.circle_filled(c, 3.5, cor);
                } else {
                    p.circle_stroke(c, 3.5, Stroke::new(1.0, cor));
                }
            }
            _ => {
                // cadeado
                let corpo = Rect::from_center_size(c + vec2(0.0, 2.0), vec2(9.0, 7.0));
                if ligado {
                    p.rect_filled(corpo, 1.5, cor);
                } else {
                    p.rect_stroke(corpo, 1.5, Stroke::new(1.0, cor), StrokeKind::Middle);
                }
                p.add(egui::Shape::line(vec![c + vec2(-2.5, -1.5), c + vec2(-2.5, -4.0), c + vec2(0.0, -6.0), c + vec2(2.5, -4.0), c + vec2(2.5, -1.5)], Stroke::new(1.0, cor)));
            }
        }
        rb.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, ligado, format!("{dica} · {}", l.nome)));
        if rb.on_hover_text(dica).clicked() {
            chave = Some(match k {
                0 => ChaveLinha::Olho,
                1 => ChaveLinha::Solo,
                _ => ChaveLinha::Cadeado,
            });
        }
        x += 19.0;
    }
    p.text(Pos2::new(x + 6.0, r.center().y), Align2::LEFT_CENTER, format!("{}", l.numero), tema::mono(10.5), ROTULO);
    let ic = Pos2::new(x + 30.0, r.center().y);
    desenhar_icone_camada(&p, ic, l.icone, if l.escolhida { TEXTO } else { TEXTO_FRACO });
    let cor_nome = if !l.visivel { ROTULO } else if l.escolhida { Color32::WHITE } else { TEXTO_2 };
    p.text(Pos2::new(x + 44.0, r.center().y), Align2::LEFT_CENTER, cortar(l.nome, 22), egui::FontId::proportional(12.0), cor_nome);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, l.escolhida, l.nome));
    (resp, chave)
}

fn desenhar_icone_camada(p: &egui::Painter, c: Pos2, icone: IconeCamada, cor: Color32) {
    let traco = Stroke::new(1.2, cor);
    match icone {
        IconeCamada::Texto => {
            p.line_segment([c + vec2(-4.5, -5.0), c + vec2(4.5, -5.0)], traco);
            p.line_segment([c + vec2(0.0, -5.0), c + vec2(0.0, 5.5)], traco);
        }
        IconeCamada::Forma => {
            p.rect_stroke(Rect::from_center_size(c, vec2(11.0, 11.0)), 2.5, traco, StrokeKind::Middle);
        }
        IconeCamada::Imagem => {
            p.rect_stroke(Rect::from_center_size(c, vec2(12.0, 10.0)), 2.0, traco, StrokeKind::Middle);
            p.line_segment([c + vec2(-4.0, 3.0), c + vec2(0.0, -1.0)], traco);
            p.line_segment([c + vec2(0.0, -1.0), c + vec2(4.0, 3.0)], traco);
        }
        IconeCamada::Grupo => {
            p.rect_stroke(Rect::from_center_size(c, vec2(13.0, 8.0)), 4.0, traco, StrokeKind::Middle);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui::{Key, Modifiers};
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn com_motion_aberto() -> Harness<'static, OzVideo> {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 1400.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        h
    }

    fn posicao(h: &Harness<'_, OzVideo>, i: usize) -> Valor {
        let app = h.state();
        let m = app.motion.as_ref().unwrap();
        propriedades::ler(m.fonte.projeto(), m.fonte.comp(), i, Prop::Posicao, &m.mapa, app.cursor).unwrap().valor
    }

    #[test]
    fn ctrl_soma_shift_pega_o_intervalo_e_ctrl_a_escolhe_todos() {
        let mut h = com_motion_aberto();
        h.state_mut().novo_elemento(oz_ponte::camadas::adicionar_nulo);
        h.state_mut().novo_elemento(oz_ponte::camadas::adicionar_nulo);
        h.run_steps(2);
        let n = h.state().motion.as_ref().unwrap().faixas.len();
        assert!(n >= 4);
        let app = h.state_mut();
        app.selecionar_camada(0, ModoSel::Unico);
        app.selecionar_camada(2, ModoSel::Alternar);
        assert_eq!(app.selecao(), vec![0, 2]);
        assert_eq!(app.camada_sel, Some(2), "o último escolhido é o principal");
        app.selecionar_camada(0, ModoSel::Alternar);
        assert_eq!(app.selecao(), vec![2]);
        app.selecionar_camada(0, ModoSel::Faixa);
        assert_eq!(app.selecao(), vec![0, 1, 2]);
        app.limpar_selecao();
        assert!(app.selecao().is_empty());
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        assert_eq!(h.state().selecao().len(), n);
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert!(h.state().selecao().is_empty(), "Esc limpa a seleção antes de fechar o motion");
        assert!(h.state().motion.is_some());
    }

    #[test]
    fn setas_empurram_todos_e_ctrl_z_volta() {
        let mut h = com_motion_aberto();
        h.state_mut().novo_elemento(|p, c| oz_ponte::criar::adicionar_texto(p, c, "Outro"));
        h.run_steps(2);
        h.state_mut().selecionar_camada(0, ModoSel::Unico);
        h.state_mut().selecionar_camada(1, ModoSel::Alternar);
        let (a, b) = (posicao(&h, 0), posicao(&h, 1));
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        h.run_steps(2);
        let andou = |antes: Valor, depois: Valor| match (antes, depois) {
            (Valor::XY(x0, y0), Valor::XY(x1, y1)) => (x1 - x0, y1 - y0),
            _ => panic!(),
        };
        assert_eq!(andou(a, posicao(&h, 0)), (10.0, 0.0));
        assert_eq!(andou(b, posicao(&h, 1)), (10.0, 0.0));
        h.key_press(Key::ArrowUp);
        h.run_steps(2);
        assert_eq!(andou(a, posicao(&h, 0)), (10.0, -1.0));
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run_steps(2);
        assert_eq!(posicao(&h, 0), a);
    }

    #[test]
    fn delete_apaga_os_escolhidos_e_ctrl_d_duplica() {
        let mut h = com_motion_aberto();
        for _ in 0..2 {
            h.state_mut().novo_elemento(oz_ponte::camadas::adicionar_nulo);
        }
        h.run_steps(2);
        let n = h.state().motion.as_ref().unwrap().faixas.len();
        h.state_mut().selecionar_camada(0, ModoSel::Unico);
        h.state_mut().selecionar_camada(1, ModoSel::Alternar);
        h.key_press_modifiers(Modifiers::COMMAND, Key::D);
        h.run_steps(2);
        assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n + 2);
        assert_eq!(h.state().selecao().len(), 2, "as cópias ficam escolhidas");
        h.key_press(Key::Delete);
        h.run_steps(2);
        assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n);
    }

    #[test]
    fn alinhar_a_esquerda_pelo_painel() {
        let mut h = com_motion_aberto();
        h.state_mut().novo_elemento(|p, c| oz_ponte::criar::adicionar_texto(p, c, "Curto"));
        h.state_mut().novo_elemento(|p, c| oz_ponte::criar::adicionar_texto(p, c, "Um texto bem mais comprido"));
        h.run_steps(2);
        h.state_mut().selecionar_camada(0, ModoSel::Unico);
        h.state_mut().selecionar_camada(1, ModoSel::Alternar);
        h.state_mut().alinhar_ao_video = false;
        h.run_steps(2);
        h.get_by_label("Alinhar à esquerda").click();
        h.run_steps(3);
        let app = h.state();
        let m = app.motion.as_ref().unwrap();
        let t = effectcraft_time::Tick(m.mapa.video_para_motion(app.cursor).0);
        let cx = oz_ponte::timeline_motion::caixas_camadas(m.fonte.projeto(), m.fonte.comp(), t);
        let esq = |i: usize| selecao::ret_de(&cx.iter().find(|(j, _)| *j == i).unwrap().1)[0];
        assert!((esq(0) - esq(1)).abs() < 1.5, "{} × {}", esq(0), esq(1));
    }

    #[test]
    fn escalonar_e_alt_colchete_aparam_na_timeline_do_motion() {
        let mut h = com_motion_aberto();
        for t in ["B", "C"] {
            h.state_mut().novo_elemento(|p, c| oz_ponte::criar::adicionar_texto(p, c, t));
        }
        h.run_steps(2);
        // todos terminam no cursor (Alt+]) e depois escalonam de 3 em 3 quadros
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(1);
        let cursor = h.state().cursor;
        h.key_press_modifiers(Modifiers::ALT, Key::CloseBracket);
        h.run_steps(2);
        let fins: Vec<Tick> = h.state().motion.as_ref().unwrap().faixas.iter().map(|f| f.fim).collect();
        let q = regua::tick(1.0 / 30.0).0;
        assert!(fins.iter().all(|f| (f.0 - cursor.0).abs() <= q), "{fins:?} × {cursor:?}");
        h.state_mut().escalonar_selecao();
        h.run_steps(2);
        let ini: Vec<Tick> = h.state().motion.as_ref().unwrap().faixas.iter().map(|f| f.inicio).collect();
        assert!(ini[1].0 > ini[0].0 && ini[2].0 > ini[1].0, "cada um começa depois do de cima: {ini:?}");
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run_steps(2);
        let volta: Vec<Tick> = h.state().motion.as_ref().unwrap().faixas.iter().map(|f| f.inicio).collect();
        assert_eq!(volta[0], volta[1], "Ctrl+Z desfaz o escalonar de uma vez");
    }

    /// Puxar a alça do meio do lado direito de um retângulo muda só a largura da forma.
    #[test]
    fn alca_do_lado_muda_so_a_largura_da_forma_e_ctrl_z_volta() {
        let mut h = com_motion_aberto();
        h.state_mut().vista = Vista::SoMotion;
        h.state_mut().novo_elemento(|p, c| oz_ponte::formas::adicionar_forma(p, c, oz_ponte::formas::TipoForma::Retangulo));
        h.run_steps(3);
        let i = h.state().camada_sel.expect("a forma nova fica escolhida");
        let forma = |h: &Harness<'_, OzVideo>| {
            let m = h.state().motion.as_ref().unwrap();
            oz_ponte::formas::ler_forma(m.fonte.projeto(), m.fonte.comp(), i).unwrap()
        };
        let antes = forma(&h);
        let alca = {
            let app = h.state();
            let (mapa, _, _) = app.mapa_tela_motion(app.visor_tela.unwrap()).unwrap();
            let m = app.motion.as_ref().unwrap();
            let t = effectcraft_time::Tick(m.mapa.video_para_motion(app.cursor).0);
            let c = oz_ponte::timeline_motion::caixas_camadas(m.fonte.projeto(), m.fonte.comp(), t).into_iter().find(|(k, _)| *k == i).unwrap().1;
            let tela = c.map(|p| {
                let v = mapa.apply(filmcraft_geom::Vec2::new(p[0], p[1]));
                Pos2::new(v.x as f32, v.y as f32)
            });
            oito_alcas(&afastar(&tela))[5]
        };
        let para = alca + vec2(60.0, 25.0);
        h.event(egui::Event::PointerMoved(alca));
        h.run_steps(1);
        h.event(egui::Event::PointerButton { pos: alca, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.run_steps(1);
        for k in 1..=8 {
            h.event(egui::Event::PointerMoved(alca + (para - alca) * (k as f32 / 8.0)));
            h.run_steps(1);
        }
        h.event(egui::Event::PointerButton { pos: para, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        h.run_steps(2);
        let depois = forma(&h);
        assert!(depois.largura > antes.largura + 10.0, "a largura cresce: {} -> {}", antes.largura, depois.largura);
        assert!((depois.altura - antes.altura).abs() < 0.01, "a altura não muda (puxou o lado)");
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(3);
        assert!((forma(&h).largura - antes.largura).abs() < 0.01, "um Ctrl+Z volta o gesto inteiro");
    }

    #[test]
    fn caixa_de_selecao_na_prancheta_pega_varios() {
        let mut h = com_motion_aberto();
        h.state_mut().vista = Vista::SoMotion;
        h.state_mut().limpar_selecao();
        h.run_steps(3);
        // arrasta do canto de cima à esquerda até o de baixo à direita do visor
        let r = h.state().visor_tela.expect("visor desenhado");
        let (de, ate) = (r.min + vec2(2.0, 2.0), r.max - vec2(2.0, 2.0));
        h.event(egui::Event::PointerMoved(de));
        h.event(egui::Event::PointerButton { pos: de, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.run_steps(1);
        for k in 1..=8 {
            h.event(egui::Event::PointerMoved(de + (ate - de) * (k as f32 / 8.0)));
            h.run_steps(1);
        }
        h.event(egui::Event::PointerButton { pos: ate, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        h.run_steps(2);
        let visiveis = {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            let t = effectcraft_time::Tick(m.mapa.video_para_motion(app.cursor).0);
            oz_ponte::timeline_motion::caixas_camadas(m.fonte.projeto(), m.fonte.comp(), t).len()
        };
        assert!(visiveis >= 2);
        assert_eq!(h.state().selecao().len(), visiveis, "pegou todos os que aparecem");
    }
}
