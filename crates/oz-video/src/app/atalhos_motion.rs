//! Atalhos do After dentro do motion: F9 suaviza os keyframes (easy ease, Shift+F9 entrada,
//! Ctrl+Shift+F9 saída) e U mostra/esconde as propriedades animadas de todas as camadas.

use super::*;

impl OzVideo {
    pub(super) fn atalhos_motion(&mut self, ctx: &egui::Context) {
        if self.motion.is_none() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let (f9, u, shift, ctrl) = ctx.input(|i| (i.key_pressed(egui::Key::F9), i.key_pressed(egui::Key::U) && !i.modifiers.any(), i.modifiers.shift, i.modifiers.command));
        if f9 {
            let s = match (ctrl, shift) {
                (true, true) => Suavizacao::Saida,
                (false, true) => Suavizacao::Entrada,
                _ => Suavizacao::EntradaESaida,
            };
            // os keyframes escolhidos; sem nenhum, os que estão no cursor na camada escolhida
            let alvos: Vec<(usize, Tick)> = if self.keys_sel.is_empty() { self.camada_sel.map(|i| vec![(i, self.cursor)]).unwrap_or_default() } else { self.keys_sel.clone() };
            if !alvos.is_empty() {
                self.editar_motion(true, move |p, c, mp| alvos.iter().map(|(i, t)| propriedades::suavizar(p, c, *i, mp, *t, s)).sum::<usize>() > 0);
            }
        }
        if u {
            let Some(m) = &self.motion else { return };
            let (proj, comp, mapa) = (m.fonte.projeto(), m.fonte.comp(), m.mapa);
            let animadas: Vec<usize> = (0..m.faixas.len()).filter(|i| Prop::TODAS.iter().any(|p| !propriedades::keys(proj, comp, *i, *p, &mapa).is_empty())).collect();
            let id = egui::Id::new("camadas-abertas-timeline");
            let escolhida = self.camada_sel;
            ctx.data_mut(|d| {
                let v: &mut Vec<usize> = d.get_temp_mut_or_default(id);
                match escolhida {
                    // como no After: U abre/fecha a camada escolhida
                    Some(i) => {
                        if let Some(k) = v.iter().position(|x| *x == i) {
                            v.remove(k);
                        } else {
                            v.push(i);
                        }
                    }
                    // sem camada escolhida: abre todas as animadas (ou fecha, se já estiverem)
                    None => {
                        if animadas.iter().all(|a| v.contains(a)) {
                            v.clear();
                        } else {
                            *v = animadas;
                        }
                    }
                }
            });
        }
    }
}
