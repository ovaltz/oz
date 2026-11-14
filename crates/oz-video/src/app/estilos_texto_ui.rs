//! Linha de estilos de texto no cartão TEXTO (texto inteiro) e no cartão da palavra:
//! Tudo em maiúsculas, Versalete, Sublinhado, Tachado, Itálico, Sobrescrito e Subscrito.
//! O trabalho fica em `oz_ponte::estilos_texto`.

use oz_ponte::estilos_texto::{self as et, Posicao};

use super::icones_motion::{self, EstiloIcone};
use super::*;

impl OzVideo {
    /// `trecho` = None: texto inteiro; Some((início, fim)): só uma palavra.
    pub(super) fn linha_estilos_texto(&mut self, ui: &mut Ui, i: usize, trecho: Option<(usize, usize)>) {
        let Some(m) = &self.motion else { return };
        let Some(atual) = et::ler(m.fonte.projeto(), m.fonte.comp(), i, trecho) else { return };
        let familia = match trecho {
            Some((a, b)) => oz_ponte::criar::ler_estilo_trecho(m.fonte.projeto(), m.fonte.comp(), i, a, b).map(|e| e.fonte),
            None => oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), i).map(|t| t.fonte),
        }
        .unwrap_or_default();
        let ligado = |e: EstiloIcone| match e {
            EstiloIcone::Maiusculas => atual.maiusculas,
            EstiloIcone::Versalete => atual.versalete,
            EstiloIcone::Sublinhado => atual.sublinhado,
            EstiloIcone::Tachado => atual.tachado,
            EstiloIcone::Italico => atual.italico,
            EstiloIcone::Sobrescrito => atual.posicao == Posicao::Sobrescrito,
            EstiloIcone::Subscrito => atual.posicao == Posicao::Subscrito,
        };
        let Some(e) = icones_motion::linha_estilos(ui, ligado) else { return };
        let mut novo = atual;
        match e {
            EstiloIcone::Maiusculas => {
                novo.maiusculas = !novo.maiusculas;
                novo.versalete &= !novo.maiusculas;
            }
            EstiloIcone::Versalete => {
                novo.versalete = !novo.versalete;
                novo.maiusculas &= !novo.versalete;
            }
            EstiloIcone::Sublinhado => novo.sublinhado = !novo.sublinhado,
            EstiloIcone::Tachado => novo.tachado = !novo.tachado,
            EstiloIcone::Italico => novo.italico = !novo.italico,
            EstiloIcone::Sobrescrito => novo.posicao = if novo.posicao == Posicao::Sobrescrito { Posicao::Normal } else { Posicao::Sobrescrito },
            EstiloIcone::Subscrito => novo.posicao = if novo.posicao == Posicao::Subscrito { Posicao::Normal } else { Posicao::Subscrito },
        }
        let estilos = lista_estilos(self.fontes.get(), &familia);
        self.editar_motion(true, move |p, c, _| et::escrever(p, c, i, trecho, &novo, &estilos));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// Clicar em "Tudo em maiúsculas" e "Sublinhado" no cartão TEXTO muda o texto do motion (sem
    /// reescrever) e cria o traço; Ctrl+Z desfaz.
    #[test]
    fn botoes_de_estilo_do_texto_inteiro() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        let texto = {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            (0..m.faixas.len()).find(|k| oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), *k).is_some()).expect("o motion de exemplo tem texto")
        };
        h.state_mut().selecionar_camada(texto, selecao_motion::ModoSel::Unico);
        h.run_steps(3);
        let ler = |h: &Harness<'_, OzVideo>| {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            (et::ler(m.fonte.projeto(), m.fonte.comp(), texto, None).unwrap(), m.faixas.len(), oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), texto).unwrap().texto)
        };
        let (antes, n, texto_antes) = ler(&h);
        assert!(!antes.maiusculas);
        h.get_by_label("Tudo em maiúsculas").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("Tudo em maiúsculas").click();
        h.run_steps(3);
        let (depois, _, texto_depois) = ler(&h);
        assert!(depois.maiusculas);
        assert_eq!(texto_depois, texto_antes, "o texto não é reescrito");
        h.get_by_label("Sublinhado").click();
        h.run_steps(3);
        let (depois, n2, _) = ler(&h);
        assert!(depois.sublinhado);
        assert_eq!(n2, n + 1, "a camada do traço entrou");
        h.state_mut().desfazer();
        h.run_steps(3);
        assert!(!ler(&h).0.sublinhado);
    }
}
