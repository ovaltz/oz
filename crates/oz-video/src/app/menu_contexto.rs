//! Menu do botão direito na timeline: nos clipes (modo normal) e nas camadas (motion).

use super::*;

#[derive(Clone, Copy)]
enum Alvo {
    Clipe(ClipId),
    Camada(usize),
}

#[derive(Clone, Copy)]
struct Aberto {
    pos: Pos2,
    alvo: Alvo,
}

fn id_menu() -> egui::Id {
    egui::Id::new("menu-contexto-timeline")
}

#[derive(Clone, Copy)]
enum Item {
    Renomear,
    Dividir,
    Duplicar,
    Copiar,
    Recortar,
    Colar,
    Ocultar,
    Apagar,
    AbrirMotion,
    Agrupar,
    Desagrupar,
    CopiarEfeitos,
    ColarEfeitos,
    CopiarCor,
    ColarCor,
    CorEmTodos,
    // camadas
    Subir,
    Descer,
    AbrirPropriedades,
    Solo,
    Travar,
    Precompor,
    Tremor,
    Traco,
    Suavizar,
}

impl OzVideo {
    /// Abre (botão direito), desenha e executa o menu de contexto da timeline.
    pub(super) fn menu_de_contexto(&mut self, ui: &mut Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        // abrir
        let (direito, pos) = ctx.input(|i| (i.pointer.secondary_clicked() && !i.modifiers.shift, i.pointer.interact_pos()));
        if direito
            && let Some(p) = pos
            && area.contains(p)
        {
            let alvo = if self.motion.is_some() {
                self.camadas_tela.iter().position(|r| r.y_range().contains(p.y)).map(Alvo::Camada)
            } else {
                let linhas = self.linhas_tela.clone();
                self.clipe_em(p, &linhas).map(|(c, _)| Alvo::Clipe(c.id))
            };
            match alvo {
                Some(Alvo::Clipe(id)) => {
                    if !self.esta_selecionado(id) {
                        self.selecionado = Some(id);
                        let _ = edicao::selecionar(&mut self.sessao, &[id]);
                    }
                }
                Some(Alvo::Camada(i)) => {
                    if !self.selecao().contains(&i) {
                        self.selecionar_camada(i, selecao_motion::ModoSel::Unico);
                    }
                }
                None => {}
            }
            let novo = alvo.map(|alvo| Aberto { pos: p, alvo });
            ctx.data_mut(|d| match novo {
                Some(a) => {
                    d.insert_temp(id_menu(), a);
                }
                None => d.remove::<Aberto>(id_menu()),
            });
        }
        let Some(aberto) = ctx.data(|d| d.get_temp::<Aberto>(id_menu())) else { return };

        // itens
        let mut itens: Vec<(Item, &str, &str)> = Vec::new();
        match aberto.alvo {
            Alvo::Clipe(id) => {
                let Some(c) = self.clipe(id).cloned() else {
                    ctx.data_mut(|d| d.remove::<Aberto>(id_menu()));
                    return;
                };
                itens.push((Item::Renomear, "Renomear", "F2"));
                if c.tipo == Tipo::Motion {
                    itens.push((Item::AbrirMotion, "Abrir o motion", "2 cliques"));
                }
                itens.push((Item::Dividir, "Dividir no cursor", "Ctrl+B"));
                itens.push((Item::Duplicar, "Duplicar", "Ctrl+D"));
                itens.push((Item::Copiar, "Copiar", "Ctrl+C"));
                itens.push((Item::Recortar, "Recortar", "Ctrl+X"));
                itens.push((Item::Colar, "Colar no cursor", "Ctrl+V"));
                if self.escolhidos().len() > 1 {
                    itens.push((Item::Agrupar, "Agrupar", ""));
                }
                if c.agrupado {
                    itens.push((Item::Desagrupar, "Desagrupar", ""));
                }
                itens.push((Item::CopiarEfeitos, "Copiar efeitos e ajustes", ""));
                itens.push((Item::ColarEfeitos, "Colar efeitos e ajustes", ""));
                if c.tipo == Tipo::Video {
                    itens.push((Item::CopiarCor, "Copiar a cor", ""));
                    itens.push((Item::ColarCor, "Colar a cor", ""));
                    itens.push((Item::CorEmTodos, "Usar esta cor em todos os vídeos", ""));
                }
                itens.push((Item::Ocultar, if c.tipo == Tipo::Audio { "Silenciar / ativar" } else { "Ocultar / mostrar" }, ""));
                itens.push((Item::Apagar, "Apagar", "Delete"));
            }
            Alvo::Camada(_) => {
                itens.push((Item::Renomear, "Renomear", "F2"));
                itens.push((Item::AbrirPropriedades, "Abrir / fechar propriedades", ""));
                itens.push((Item::Duplicar, "Duplicar", "Ctrl+D"));
                itens.push((Item::Subir, "Subir uma camada", ""));
                itens.push((Item::Descer, "Descer uma camada", ""));
                let (tremor_on, forma, traco_on) = self.motion.as_ref().map_or((false, false, false), |m| {
                    let (pj, c) = (m.fonte.projeto(), m.fonte.comp());
                    let i = match aberto.alvo {
                        Alvo::Camada(i) => i,
                        _ => 0,
                    };
                    let forma = pj.comp(c).and_then(|x| x.layers.get(i)).is_some_and(|l| l.props.sub("contents").is_some());
                    (oz_ponte::extras_motion::tremor(pj, c, i).is_some(), forma, oz_ponte::extras_motion::tem_traco(pj, c, i))
                });
                itens.push((Item::Precompor, "Pré-compor", ""));
                itens.push((Item::Tremor, if tremor_on { "Tremor: desligar" } else { "Tremor (wiggle)" }, ""));
                if forma {
                    itens.push((Item::Traco, if traco_on { "Traço que se desenha: tirar" } else { "Traço que se desenha" }, ""));
                }
                itens.push((Item::Suavizar, "Suavizar keyframes", "F9"));
                itens.push((Item::Solo, "Só esta (solo)", ""));
                itens.push((Item::Travar, "Travar / destravar", ""));
                itens.push((Item::Apagar, "Apagar", "Delete"));
            }
        }

        let mut escolhido: Option<Item> = None;
        let resp = egui::Area::new(id_menu().with("area")).order(egui::Order::Foreground).fixed_pos(aberto.pos).constrain(true).show(&ctx, |ui| {
            egui::Frame::menu(ui.style()).fill(SUPERFICIE_2).stroke(Stroke::new(1.0, BORDA_FORTE)).corner_radius(8.0).inner_margin(egui::Margin::same(5)).show(ui, |ui| {
                ui.set_min_width(220.0);
                for (k, (item, nome, atalho)) in itens.iter().enumerate() {
                    let perigo = matches!(item, Item::Apagar);
                    if k > 0 && (perigo || matches!(item, Item::CopiarEfeitos | Item::Ocultar | Item::Subir | Item::Precompor | Item::Solo)) {
                        let r = ui.available_rect_before_wrap();
                        ui.painter().hline(r.x_range(), r.top() + 2.0, Stroke::new(1.0, DIVISOR));
                        ui.add_space(5.0);
                    }
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, SELECIONADO);
                    }
                    let cor = if perigo { Color32::from_rgb(0xE5, 0x8A, 0x6A) } else { TEXTO };
                    ui.painter().text(r.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, *nome, egui::FontId::proportional(12.5), cor);
                    if !atalho.is_empty() {
                        ui.painter().text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, *atalho, tema::mono(10.0), ROTULO);
                    }
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *nome));
                    if resp.clicked() {
                        escolhido = Some(*item);
                    }
                }
            });
        });
        // fecha com a escolha, Esc ou clique fora
        let fora = ctx.input(|i| i.pointer.primary_pressed()) && !ctx.pointer_interact_pos().is_some_and(|p| resp.response.rect.contains(p));
        if escolhido.is_some() || fora || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.data_mut(|d| d.remove::<Aberto>(id_menu()));
        }
        let Some(item) = escolhido else { return };
        match aberto.alvo {
            Alvo::Clipe(id) => self.acao_menu_clipe(id, item),
            Alvo::Camada(i) => self.acao_menu_camada(&ctx, i, item),
        }
    }

    fn acao_menu_clipe(&mut self, id: ClipId, item: Item) {
        let todos = if self.esta_selecionado(id) { self.escolhidos() } else { vec![id] };
        match item {
            Item::Renomear => {
                self.selecionado = Some(id);
                self.renomear_agora = true;
            }
            Item::AbrirMotion => self.abrir_motion(id),
            Item::Dividir => {
                let r = edicao::cortar(&mut self.sessao, self.cursor, Some(id));
                self.depois_de_editar(r);
            }
            Item::Duplicar => {
                let r = edicao::duplicar(&mut self.sessao, &todos);
                self.depois_de_colar(r);
            }
            Item::Copiar => {
                if let Err(e) = edicao::copiar(&mut self.sessao, &todos) {
                    self.aviso = Some(e);
                }
            }
            Item::Recortar => {
                let r = edicao::recortar(&mut self.sessao, &todos);
                self.depois_de_editar(r);
            }
            Item::Colar => {
                let r = edicao::colar(&mut self.sessao, self.cursor);
                self.depois_de_colar(r);
            }
            Item::Agrupar => {
                let r = edicao::agrupar(&mut self.sessao, &todos);
                self.depois_de_editar(r);
            }
            Item::Desagrupar => {
                let r = edicao::desagrupar(&mut self.sessao, &todos);
                self.depois_de_editar(r);
            }
            Item::Ocultar => {
                let r = self.sessao.execute("clip.enable", json!({"clips": todos.iter().map(|c| c.0).collect::<Vec<_>>()})).map(|_| ()).map_err(|e| e.to_string());
                self.depois_de_editar(r);
            }
            Item::Apagar => {
                self.selecao.clear();
                let r = edicao::apagar(&mut self.sessao, &todos, false);
                self.selecionado = None;
                self.depois_de_editar(r);
            }
            Item::CopiarEfeitos => {
                if let Err(e) = edicao::copiar(&mut self.sessao, &[id]) {
                    self.aviso = Some(e);
                }
            }
            Item::ColarEfeitos => {
                let r = edicao::colar_efeitos(&mut self.sessao, &todos);
                self.depois_de_editar(r);
            }
            Item::CopiarCor => self.copiar_cor(id),
            Item::ColarCor => self.colar_cor(&todos),
            Item::CorEmTodos => self.cor_em_todos(id),
            _ => {}
        }
    }

    fn acao_menu_camada(&mut self, ctx: &egui::Context, i: usize, item: Item) {
        match item {
            Item::Renomear => {
                self.camada_sel = Some(i);
                self.renomear_agora = true;
            }
            Item::AbrirPropriedades => ctx.data_mut(|d| {
                let v: &mut Vec<usize> = d.get_temp_mut_or_default(egui::Id::new("camadas-abertas-timeline"));
                if let Some(k) = v.iter().position(|x| *x == i) {
                    v.remove(k);
                } else {
                    v.push(i);
                }
            }),
            Item::Duplicar => self.acao_camada(AcaoCamada::Duplicar(i)),
            Item::Subir => self.acao_camada(AcaoCamada::Subir(i)),
            Item::Descer => self.acao_camada(AcaoCamada::Descer(i)),
            Item::Apagar => self.acao_camada(AcaoCamada::Apagar(i)),
            Item::Suavizar => {
                let alvos: Vec<(usize, Tick)> = if self.keys_sel.is_empty() { vec![(i, self.cursor)] } else { self.keys_sel.clone() };
                self.editar_motion(true, move |p, c, mp| alvos.iter().map(|(k, t)| propriedades::suavizar(p, c, *k, mp, *t, Suavizacao::EntradaESaida)).sum::<usize>() > 0);
            }
            Item::Precompor => {
                let mut sel = self.selecao();
                if !sel.contains(&i) {
                    sel = vec![i];
                }
                let primeira = sel.iter().copied().min().unwrap_or(i);
                self.editar_motion(true, move |p, c, _| oz_ponte::extras_motion::precompor(p, c, &sel, "Grupo"));
                // as camadas mudaram de lugar: a nova fica onde estava a primeira escolhida
                self.keys_sel.clear();
                self.selecionar_camada(primeira, selecao_motion::ModoSel::Unico);
                ctx.data_mut(|d| d.remove::<Vec<usize>>(egui::Id::new("camadas-abertas-timeline")));
            }
            Item::Tremor => {
                let outra = self.motion.as_ref().is_some_and(|m| oz_ponte::extras_motion::outra_expressao(m.fonte.projeto(), m.fonte.comp(), i));
                if outra {
                    self.aviso = Some("A posição desta camada já tem uma expressão; o tremor não foi posto para não apagá-la.".into());
                } else {
                    self.editar_motion(true, move |p, c, _| {
                        let tem = oz_ponte::extras_motion::tremor(p, c, i).is_some();
                        oz_ponte::extras_motion::definir_tremor(p, c, i, if tem { None } else { Some((2.0, 25.0)) })
                    });
                }
            }
            Item::Traco => {
                let ok = self.motion.as_ref().is_some_and(|m| m.fonte.projeto().comp(m.fonte.comp()).and_then(|c| c.layers.get(i)).is_some_and(|l| l.props.sub("contents").is_some()));
                if ok {
                    // liga/desliga: com um traço já posto, tira; senão põe
                    // começa no cursor (no tempo do motion)
                    let t = self.motion.as_ref().map(|m| effectcraft_time::Tick(m.mapa.video_para_motion(self.cursor).0));
                    self.editar_motion(true, move |p, c, _| if oz_ponte::extras_motion::tem_traco(p, c, i) { oz_ponte::extras_motion::tirar_traco(p, c, i) } else { oz_ponte::extras_motion::traco_que_desenha_em(p, c, i, t, 1.0) });
                } else {
                    self.aviso = Some("O traço que se desenha funciona em formas (retângulo, elipse, caneta).".into());
                }
            }
            Item::Solo | Item::Travar => {
                let solo = matches!(item, Item::Solo);
                self.editar_motion(true, move |p, c, _| {
                    oz_ponte::camadas::ler(p, c, i).is_some_and(|mut cfg| {
                        if solo {
                            cfg.solo = !cfg.solo;
                        } else {
                            cfg.travada = !cfg.travada;
                        }
                        oz_ponte::camadas::escrever(p, c, i, &cfg)
                    })
                });
            }
            _ => {}
        }
    }
}
