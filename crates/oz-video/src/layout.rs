//! Painéis em abas que a pessoa reorganiza (arrastar a aba para outro canto, juntar abas,
//! redimensionar pelas divisórias), como no Premiere e no After. O layout fica salvo em
//! `%APPDATA%/oz-video/layout.json` e volta ao padrão pelo menu da aba (botão direito).

use std::path::PathBuf;

use egui_dock::{DockState, NodeIndex, Style};
use serde::{Deserialize, Serialize};

use egui::Color32;

use crate::tema::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Painel {
    /// Camadas · Mídia · Presets (o seletor fica dentro do painel, como no protótipo).
    Esquerda,
    /// Ferramentas + visor.
    Visor,
    Propriedades,
    Timeline,
}

impl Painel {
    pub const TODOS: [Painel; 4] = [Painel::Esquerda, Painel::Visor, Painel::Propriedades, Painel::Timeline];
}

/// O layout do protótipo: painel da esquerda, ferramentas + visor no meio, propriedades à
/// direita e a timeline embaixo, sem barras de aba.
pub fn padrao() -> DockState<Painel> {
    let mut d = DockState::new(vec![Painel::Visor]);
    d.translations.tab_context_menu.show_tab_bar_button = "Mostrar barra de abas".into();
    let s = d.main_surface_mut();
    let [cima, _timeline] = s.split_below(NodeIndex::root(), 0.70, vec![Painel::Timeline]);
    let [visor, _esq] = s.split_left(cima, 0.20, vec![Painel::Esquerda]);
    let [_visor, _dir] = s.split_right(visor, 0.735, vec![Painel::Propriedades]);
    ajustar_barras(&mut d);
    d
}

/// Barra de abas só aparece quando um lugar tem mais de um painel (a pessoa juntou dois);
/// com um painel só ela fica escondida, como no protótipo (arrasta-se pela borda de cima).
pub fn ajustar_barras(d: &mut DockState<Painel>) {
    for (_, no) in d.iter_all_nodes_mut() {
        if let egui_dock::Node::Leaf(folha) = no {
            folha.tab_bar_hidden = folha.tabs.len() <= 1;
        }
    }
}

fn arquivo() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("layout.json"))
}

/// O layout salvo, se estiver inteiro (todos os painéis, nenhum repetido); senão o padrão.
pub fn carregar() -> DockState<Painel> {
    arquivo().and_then(|a| std::fs::read_to_string(a).ok()).and_then(|t| de_texto(&t)).unwrap_or_else(padrao)
}

pub fn de_texto(t: &str) -> Option<DockState<Painel>> {
    let mut d: DockState<Painel> = serde_json::from_str(t).ok()?;
    ajustar_barras(&mut d);
    let abas: Vec<Painel> = d.iter_all_tabs().map(|(_, p)| *p).collect();
    let inteiro = Painel::TODOS.iter().all(|p| abas.iter().filter(|a| *a == p).count() == 1) && abas.len() == Painel::TODOS.len();
    inteiro.then_some(d)
}

pub fn para_texto(d: &DockState<Painel>) -> String {
    // retângulos ainda não medidos são infinitos e viram `null`, que não volta na leitura: zero
    // (o dock mede de novo ao desenhar)
    let mut v = serde_json::to_value(d).unwrap_or_default();
    zerar_nulos(&mut v);
    v.to_string()
}

fn zerar_nulos(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                if (k == "x" || k == "y") && x.is_null() {
                    *x = serde_json::json!(0.0);
                } else {
                    zerar_nulos(x);
                }
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(zerar_nulos),
        _ => {}
    }
}

pub fn salvar(texto: &str) {
    let Some(a) = arquivo() else { return };
    if let Some(p) = a.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let tmp = a.with_extension("json.tmp");
    if std::fs::write(&tmp, texto).is_ok() {
        let _ = std::fs::rename(tmp, a);
    }
}

/// Raio normal nos widgets (o egui_dock soma no raio e o de pílula, 255, estoura).
pub fn raio_seguro(b: &mut egui::Style) {
    for w in [&mut b.visuals.widgets.noninteractive, &mut b.visuals.widgets.inactive, &mut b.visuals.widgets.hovered, &mut b.visuals.widgets.active, &mut b.visuals.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(RAIO);
    }
}

/// Visual das abas e divisórias no tema do OZ.
pub fn estilo(base: &egui::Style) -> Style {
    // o tema usa raio de pílula (255) e o egui_dock soma em cima: estoura; uma cópia com raio normal
    let mut b = base.clone();
    raio_seguro(&mut b);
    let mut s = Style::from_egui(&b);
    s.dock_area_padding = None;
    s.main_surface_border_stroke = egui::Stroke::NONE;
    // o espaço entre os painéis é a própria divisória (some no fundo; aparece ao passar o mouse)
    s.separator.width = 10.0;
    // área de pegar maior que o espaço visível: a divisória entre painéis é fácil de pegar
    s.separator.extra_interact_width = 6.0;
    s.separator.color_idle = FUNDO;
    s.separator.color_hovered = BORDA_FORTE;
    s.separator.color_dragged = DESTAQUE;
    s.tab_bar.bg_fill = FUNDO;
    s.tab_bar.height = 30.0;
    s.tab_bar.hline_color = DIVISOR;
    s.tab_bar.corner_radius = egui::CornerRadius::ZERO;
    s.tab.tab_body.inner_margin = egui::Margin::ZERO;
    s.tab.tab_body.bg_fill = PAINEL;
    s.tab.tab_body.stroke = egui::Stroke::new(1.0, DIVISOR_FRACO);
    s.tab.tab_body.corner_radius = egui::CornerRadius::same(RAIO_PAINEL);
    // sem barra de abas: a faixa de cima do painel serve para arrastá-lo
    s.tab.tab_body.hidden_tab_bar_drag_height = Some(6.0);
    s.buttons.show_tab_bar_color = Color32::TRANSPARENT;
    s.buttons.show_tab_bar_active_color = Color32::TRANSPARENT;
    for (estado, fundo, texto) in [
        (&mut s.tab.active, FUNDO, TEXTO),
        (&mut s.tab.focused, FUNDO, TEXTO),
        (&mut s.tab.inactive, FUNDO, ROTULO),
        (&mut s.tab.hovered, SUPERFICIE, TEXTO_FRACO),
    ] {
        estado.bg_fill = fundo;
        estado.text_color = texto;
        estado.outline_color = DIVISOR;
        estado.corner_radius = egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 };
    }
    s.tab.minimum_width = Some(84.0);
    s.overlay.selection_color = DESTAQUE.gamma_multiply(0.25);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padrao_tem_os_cinco_paineis_e_volta_pelo_texto() {
        let d = padrao();
        let t = para_texto(&d);
        let volta = de_texto(&t).expect("o padrão é válido");
        let abas: Vec<Painel> = volta.iter_all_tabs().map(|(_, p)| *p).collect();
        assert_eq!(abas.len(), 4);
        for p in Painel::TODOS {
            assert!(abas.contains(&p), "{p:?}");
        }
        // layout estragado ou sem painel: não é aceito (fica o padrão)
        assert!(de_texto("{}").is_none());
        let so_visor = para_texto(&DockState::new(vec![Painel::Visor]));
        assert!(de_texto(&so_visor).is_none());
    }
}
