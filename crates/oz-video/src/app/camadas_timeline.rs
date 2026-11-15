//! Timeline do motion como no After (protótipo v3): cada camada tem uma setinha que abre embaixo
//! Transformar (com o cronômetro), Camada (3D, desfoque, ajuste, guia, recorte) e Efeitos.
//! Mesclagem e Pai ficam fixos na linha da camada. O painel ao lado fica para a aparência.

use super::*;
use oz_ponte::camadas;

const ALT_SUB: f32 = 24.0;

pub(super) enum AcaoCamada {
    Abrir(usize),
    Modo(usize, effectcraft_color::BlendMode),
    Pai(usize, Option<usize>),
    Key(usize, Prop),
    Config(usize, camadas::Config),
    Efeito(usize, u64, bool),
    /// Clique no trecho entre dois keyframes: cursor no primeiro e editor da curva à mostra.
    Trecho(usize, Tick),
}

fn id_abertas() -> egui::Id {
    egui::Id::new("camadas-abertas-timeline")
}

pub(super) fn aberta(ui: &Ui, i: usize) -> bool {
    // `--abrir-camada`: a primeira camada já vem aberta (para conferir a tela)
    if i == 0 && ui.data(|d| d.get_temp::<Vec<usize>>(id_abertas()).is_none()) && std::env::args().any(|a| a == "--abrir-camada") {
        ui.data_mut(|d| d.insert_temp(id_abertas(), vec![0usize]));
    }
    ui.data(|d| d.get_temp::<Vec<usize>>(id_abertas())).is_some_and(|v| v.contains(&i))
}

/// Botãozinho de texto na cabeça da timeline. Devolve se foi clicado.
fn chip(ui: &mut Ui, r: Rect, id: egui::Id, texto: &str, ligado: bool, dica: &str) -> bool {
    let resp = ui.interact(r, id, Sense::click());
    let p = ui.painter();
    p.rect(r, 4.0, if ligado { SELECIONADO } else if resp.hovered() { SUPERFICIE_2 } else { SUPERFICIE }, Stroke::new(1.0, if ligado { TEXTO_FRACO } else { DIVISOR }), StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, texto, egui::FontId::proportional(11.0), if ligado { TEXTO } else { TEXTO_FRACO });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, ligado, texto));
    resp.on_hover_text(dica).clicked()
}

/// Lista suspensa compacta presa num retângulo.
fn lista(ui: &mut Ui, r: Rect, id: egui::Id, atual: &str, dica: &str, opcoes: impl FnOnce(&mut Ui)) {
    let mut filho = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    filho.style_mut().spacing.interact_size.y = r.height();
    filho.style_mut().spacing.button_padding = vec2(4.0, 1.0);
    filho.style_mut().override_font_id = Some(egui::FontId::proportional(11.0));
    egui::ComboBox::from_id_salt(id).selected_text(atual).width(r.width() - 4.0).height(320.0).show_ui(&mut filho, opcoes).response.on_hover_text(dica);
}

impl OzVideo {
    /// Setinha, Mesclagem e Pai na linha da camada `i`.
    pub(super) fn cabeca_da_camada(&self, ui: &mut Ui, linha: Rect, i: usize, nomes: &[String], acoes: &mut Vec<AcaoCamada>) {
        let Some(m) = &self.motion else { return };
        let (proj, comp) = (m.fonte.projeto(), m.fonte.comp());
        let seta = Rect::from_center_size(Pos2::new(linha.left() + 8.0, linha.center().y), vec2(14.0, 14.0));
        let resp = ui.interact(seta, egui::Id::new(("seta-camada", i)), Sense::click());
        let abre = aberta(ui, i);
        let c = if resp.hovered() { TEXTO } else { TEXTO_FRACO };
        let pts = if abre {
            vec![seta.center() + vec2(-3.5, -2.0), seta.center() + vec2(3.5, -2.0), seta.center() + vec2(0.0, 2.5)]
        } else {
            vec![seta.center() + vec2(-2.0, -3.5), seta.center() + vec2(2.5, 0.0), seta.center() + vec2(-2.0, 3.5)]
        };
        ui.painter().add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Abrir propriedades da camada"));
        if resp.on_hover_text("Abrir as propriedades da camada").clicked() {
            acoes.push(AcaoCamada::Abrir(i));
        }
        if linha.width() < 250.0 {
            return;
        }
        let Some(cfg) = camadas::ler(proj, comp, i) else { return };
        // longe da borda da coluna (a lista abre para dentro e não fica cortada)
        let pai_r = Rect::from_min_size(Pos2::new(linha.right() - 82.0, linha.center().y - 10.0), vec2(70.0, 20.0));
        let modo_r = Rect::from_min_size(Pos2::new(pai_r.left() - 80.0, pai_r.top()), vec2(76.0, 20.0));
        lista(ui, modo_r, egui::Id::new(("mescla-tl", i)), camadas::nome_do_modo(cfg.modo), "Modo de mesclagem", |ui| {
            for (modo, nome) in camadas::MODOS {
                if ui.selectable_label(cfg.modo == modo, nome).clicked() {
                    acoes.push(AcaoCamada::Modo(i, modo));
                }
            }
        });
        let nome_pai = cfg.pai.and_then(|p| nomes.get(p)).map_or("◎ Nenhum".to_string(), |n| format!("◎ {n}"));
        lista(ui, pai_r, egui::Id::new(("pai-tl", i)), &nome_pai, "Pai: a camada segue posição, escala e rotação de outra", |ui| {
            if ui.selectable_label(cfg.pai.is_none(), "Nenhum").clicked() {
                acoes.push(AcaoCamada::Pai(i, None));
            }
            for p in camadas::pais_possiveis(proj, comp, i) {
                if ui.selectable_label(cfg.pai == Some(p), nomes.get(p).map_or("?", |s| s.as_str())).clicked() {
                    acoes.push(AcaoCamada::Pai(i, Some(p)));
                }
            }
        });
    }

    /// Linhas abertas embaixo da camada `i`. Devolve a altura usada.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn linhas_abertas(&self, ui: &mut Ui, p: &egui::Painter, cab: &egui::Painter, linhas_h: &egui::Painter, cabecas: Rect, pista: Rect, corpo_x: egui::Rangef, y0: f32, i: usize, nomes: &[String], acoes: &mut Vec<AcaoCamada>) -> f32 {
        let Some(m) = &self.motion else { return 0.0 };
        let (proj, comp, mapa) = (m.fonte.projeto(), m.fonte.comp(), &m.mapa);
        let mut y = y0;
        let fundo = Color32::from_gray(0x1A);
        let linha = |y: f32| {
            let r = Rect::from_min_size(Pos2::new(cabecas.left(), y), vec2(cabecas.width(), ALT_SUB));
            cab.rect_filled(r, 0.0, fundo);
            linhas_h.hline(corpo_x, y, Stroke::new(1.0, DIVISOR_FRACO));
            r
        };
        let titulo = |cab: &egui::Painter, r: Rect, t: &str| {
            cab.text(Pos2::new(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, t, tema::forte(11.5), TEXTO_2);
        };

        // TRANSFORMAR
        let r = linha(y);
        titulo(cab, r, "Transformar");
        y += ALT_SUB;
        for prop in Prop::TODAS {
            let Some(e) = propriedades::ler(proj, comp, i, prop, mapa, self.cursor) else { continue };
            let r = linha(y);
            let rel = Rect::from_center_size(Pos2::new(r.left() + 34.0, r.center().y), vec2(14.0, 14.0));
            let resp = ui.interact(rel, egui::Id::new(("relogio-tl", i, prop.nome())), Sense::click());
            let cor = if e.animada { DESTAQUE } else if resp.hovered() { TEXTO } else { TEXTO_FRACO };
            let c = rel.center();
            let pts = vec![c + vec2(0.0, -4.5), c + vec2(4.5, 0.0), c + vec2(0.0, 4.5), c + vec2(-4.5, 0.0)];
            if e.key_no_cursor {
                cab.add(egui::Shape::convex_polygon(pts, cor, Stroke::NONE));
            } else {
                cab.add(egui::Shape::closed_line(pts, Stroke::new(1.2, cor)));
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Keyframe de {}", prop.nome())));
            if resp.on_hover_text("Keyframe no cursor (liga a animação)").clicked() {
                acoes.push(AcaoCamada::Key(i, prop));
            }
            cab.text(Pos2::new(r.left() + 48.0, r.center().y), Align2::LEFT_CENTER, prop.nome(), egui::FontId::proportional(11.5), TEXTO_FRACO);
            let valor = match e.valor {
                Valor::XY(a, b) => format!("{a:.0}, {b:.0}"),
                Valor::Um(v) => match prop {
                    Prop::Rotacao => format!("{v:.1}°"),
                    _ => format!("{v:.0}%"),
                },
            };
            cab.text(Pos2::new(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, valor.replace('.', ","), tema::mono(10.5), TEXTO_2);
            let ks = propriedades::keys(proj, comp, i, prop, mapa);
            // a curva do valor entre os keyframes, desenhada na própria linha (Graph Editor simples)
            let linha_tl = Rect::from_x_y_ranges(pista.x_range(), (r.top() + 3.0)..=(r.bottom() - 3.0));
            // valor medido como "quanto já andou" desde o 1º keyframe (posição: distância percorrida),
            // na mesma escala para a propriedade inteira (um trecho parado fica reto, não cai a zero)
            let base_v = ks.first().and_then(|k| propriedades::ler(proj, comp, i, prop, mapa, *k)).map(|e| e.valor);
            let medida = |t: Tick| {
                propriedades::ler(proj, comp, i, prop, mapa, t).map(|e| match (e.valor, base_v) {
                    (Valor::Um(v), _) => v,
                    (Valor::XY(x, y), Some(Valor::XY(x0, y0))) => ((x - x0).powi(2) + (y - y0).powi(2)).sqrt(),
                    (Valor::XY(x, y), _) => (x * x + y * y).sqrt(),
                })
            };
            let n = 24;
            let trechos: Vec<(Tick, Tick, Vec<f64>)> = ks
                .windows(2)
                .filter(|par| {
                    let (xa, xb) = (self.regua.x(par[0]), self.regua.x(par[1]));
                    xb - xa >= 8.0 && xb >= pista.left() && xa <= pista.right()
                })
                .map(|par| (par[0], par[1], (0..=n).filter_map(|k| medida(Tick(par[0].0 + (par[1].0 - par[0].0) * k / n))).collect()))
                .collect();
            let (mn, mx) = trechos.iter().flat_map(|t| t.2.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            let alt = (mx - mn).max(1e-9);
            for (a, b, vals) in trechos {
                if vals.len() < 2 {
                    continue;
                }
                let (xa, xb) = (self.regua.x(a), self.regua.x(b));
                let pts: Vec<Pos2> = vals.iter().enumerate().map(|(k, v)| Pos2::new(xa + (xb - xa) * k as f32 / (vals.len() - 1) as f32, linha_tl.bottom() - ((v - mn) / alt) as f32 * linha_tl.height())).collect();
                let trecho = Rect::from_x_y_ranges(xa..=xb, linha_tl.y_range());
                let resp = ui.interact(trecho.shrink2(vec2(5.0, 0.0)), egui::Id::new(("trecho-curva", i, prop.nome(), a.0)), Sense::click());
                let escolhido = self.keys_sel.contains(&(i, a));
                let cor = if resp.hovered() || escolhido { TEXTO } else { Color32::from_white_alpha(150) };
                p.add(egui::Shape::line(pts, Stroke::new(if resp.hovered() || escolhido { 1.8 } else { 1.4 }, cor)));
                if resp.on_hover_text("Curva do movimento: clique para editar (F9 suaviza)").clicked() {
                    acoes.push(AcaoCamada::Trecho(i, a));
                }
            }
            for k in ks {
                losango_pequeno(p, Pos2::new(self.regua.x(k), r.center().y));
            }
            y += ALT_SUB;
        }

        // CAMADA
        if let Some(cfg) = camadas::ler(proj, comp, i) {
            let r = linha(y);
            titulo(cab, r, "Camada");
            y += ALT_SUB;
            let r = linha(y);
            let opcoes: [(&str, &str, bool, fn(&mut camadas::Config)); 4] = [
                ("3D", "Camada 3D", cfg.tres_d, |c| c.tres_d = !c.tres_d),
                ("Desf.", "Desfoque de movimento", cfg.desfoque_movimento, |c| c.desfoque_movimento = !c.desfoque_movimento),
                ("Ajuste", "Camada de ajuste: os efeitos valem para tudo embaixo", cfg.ajuste, |c| c.ajuste = !c.ajuste),
                ("Guia", "Guia: aparece na edição, não sai no vídeo", cfg.guia, |c| c.guia = !c.guia),
            ];
            let mut x = r.left() + 26.0;
            for (k, (txt, dica, ligado, mudar)) in opcoes.into_iter().enumerate() {
                let w = if txt.len() > 3 { 46.0 } else { 30.0 };
                let cr = Rect::from_min_size(Pos2::new(x, r.top() + 3.0), vec2(w, ALT_SUB - 6.0));
                if cr.right() > r.right() - 4.0 {
                    break;
                }
                if chip(ui, cr, egui::Id::new(("opcao-tl", i, k)), txt, ligado, dica) {
                    let mut nova = cfg.clone();
                    mudar(&mut nova);
                    acoes.push(AcaoCamada::Config(i, nova));
                }
                x = cr.right() + 4.0;
            }
            y += ALT_SUB;
            let r = linha(y);
            cab.text(Pos2::new(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, "Recorte", egui::FontId::proportional(11.5), TEXTO_FRACO);
            let atual = cfg.recorte.and_then(|(c, _)| nomes.get(c)).map_or("Nenhum".to_string(), |n| format!("por {n}"));
            let lr = Rect::from_min_max(Pos2::new(r.left() + 80.0, r.top() + 2.0), Pos2::new(r.right() - 6.0, r.bottom() - 2.0));
            if lr.width() > 50.0 {
                lista(ui, lr, egui::Id::new(("recorte-tl", i)), &atual, "Recortar esta camada pelo formato de outra", |ui| {
                    if ui.selectable_label(cfg.recorte.is_none(), "Nenhum").clicked() {
                        let mut n = cfg.clone();
                        n.recorte = None;
                        acoes.push(AcaoCamada::Config(i, n));
                    }
                    for (j, nome) in nomes.iter().enumerate().filter(|(j, _)| *j != i) {
                        for (kind, como) in camadas::RECORTES {
                            let marcado = cfg.recorte == Some((j, kind));
                            if ui.selectable_label(marcado, format!("{nome} · {como}")).clicked() {
                                let mut n = cfg.clone();
                                n.recorte = Some((j, kind));
                                acoes.push(AcaoCamada::Config(i, n));
                            }
                        }
                    }
                });
            }
            y += ALT_SUB;
        }

        // EFEITOS
        let efeitos = oz_ponte::efeitos::listar(proj, comp, i, mapa, self.cursor);
        if !efeitos.is_empty() {
            let r = linha(y);
            titulo(cab, r, "Efeitos");
            y += ALT_SUB;
            for ef in efeitos {
                let r = linha(y);
                let cr = Rect::from_min_size(Pos2::new(r.left() + 26.0, r.top() + 4.0), vec2(16.0, ALT_SUB - 8.0));
                if chip(ui, cr, egui::Id::new(("efeito-tl", i, ef.uid)), if ef.ligado { "✓" } else { "" }, ef.ligado, "Liga/desliga o efeito") {
                    acoes.push(AcaoCamada::Efeito(i, ef.uid, !ef.ligado));
                }
                cab.text(Pos2::new(cr.right() + 8.0, r.center().y), Align2::LEFT_CENTER, &ef.nome, egui::FontId::proportional(11.5), if ef.ligado { TEXTO_2 } else { TEXTO_FRACO });
                y += ALT_SUB;
            }
        }
        let _ = pista;
        y - y0
    }

    /// Aplica o que foi clicado nas linhas das camadas.
    pub(super) fn aplicar_acoes_camadas(&mut self, ui: &Ui, acoes: Vec<AcaoCamada>) {
        let t = self.cursor;
        for a in acoes {
            match a {
                AcaoCamada::Abrir(i) => ui.data_mut(|d| {
                    let v: &mut Vec<usize> = d.get_temp_mut_or_default(id_abertas());
                    if let Some(k) = v.iter().position(|x| *x == i) {
                        v.remove(k);
                    } else {
                        v.push(i);
                    }
                }),
                AcaoCamada::Modo(i, modo) => self.editar_motion(true, move |pj, c, _| {
                    camadas::ler(pj, c, i).is_some_and(|mut cfg| {
                        cfg.modo = modo;
                        camadas::escrever(pj, c, i, &cfg)
                    })
                }),
                AcaoCamada::Pai(i, pai) => self.editar_motion(true, move |pj, c, _| {
                    camadas::ler(pj, c, i).is_some_and(|mut cfg| {
                        cfg.pai = pai;
                        camadas::escrever(pj, c, i, &cfg)
                    })
                }),
                AcaoCamada::Config(i, cfg) => self.editar_motion(true, move |pj, c, _| camadas::escrever(pj, c, i, &cfg)),
                AcaoCamada::Key(i, prop) => self.editar_motion(true, move |pj, c, mp| propriedades::alternar_key(pj, c, i, prop, mp, t)),
                AcaoCamada::Efeito(i, uid, ligado) => self.editar_motion(true, move |pj, c, _| oz_ponte::efeitos::ligar(pj, c, i, uid, ligado)),
                AcaoCamada::Trecho(i, t) => {
                    self.cursor = t;
                    self.camada_sel = Some(i);
                    self.keys_sel = vec![(i, t)];
                    // o editor de curva fica em Aparência (painel ao lado)
                    self.pm.direita = super::painel_motion::AbaDireita::Propriedades;
                }
            }
        }
    }
}
