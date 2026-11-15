//! Modelos prontos do "Roteiro → vídeo": cada um muda o jeito que o Claude monta o vídeo
//! (ritmo, textos na tela, transições, legendas) e traz um roteiro de exemplo para começar.

pub struct Estilo {
    pub id: &'static str,
    pub nome: &'static str,
    pub dica: &'static str,
    /// Orientação que vai junto do roteiro no pedido.
    pub guia: &'static str,
    /// Roteiro de exemplo (o que aparece ao escolher o modelo com o campo vazio).
    pub exemplo: &'static str,
}

pub const ESTILOS: [Estilo; 8] = [
    Estilo {
        id: "padrao",
        nome: "Padrão",
        dica: "Vídeo explicativo, ritmo normal",
        guia: "",
        exemplo: "",
    },
    Estilo {
        id: "games",
        nome: "Games",
        dica: "Gameplay, jogadas, highlights, ritmo rápido",
        guia: "ESTILO: vídeo de games (gameplay/highlights). Ritmo rápido: cenas curtas (1 a 4 s), \
cortes secos (\"corte\") e \"preto\" só entre partidas. Comece pelo momento mais forte (gancho nos 2 \
primeiros segundos) e só depois o contexto. \"na_tela\" curto e em CAIXA ALTA nos lances (ex.: \"CLUTCH\", \
\"1v3\", \"QUE ISSO\"), placar e nome do jogo na abertura. Legenda com preset de impacto. Música animada \
se houver. Não use tarja de pessoa, a não ser que apareça a câmera do jogador.",
        exemplo: "Gancho: a jogada final em que eu ganho a partida no último segundo (vídeo Gameplay_1).\n\
Título: \"VIRADA IMPOSSÍVEL\".\nDepois, como a partida começou mal: perdi as duas primeiras rodadas.\n\
Os três lances que mudaram o jogo, um por vez, com o nome do lance na tela.\nFechamento: \"se inscreve pra ver a próxima\".",
    },
    Estilo {
        id: "corte_live",
        nome: "Corte de live",
        dica: "Momento da live em pé, com legenda grande",
        guia: "ESTILO: corte de live para Shorts/Reels/TikTok. Uma ideia só, do começo ao fim, sem enrolação; \
gancho na primeira frase. Cenas acompanhando a fala, cortes secos. \"na_tela\" só no gancho (pergunta ou \
frase forte). Legenda sempre ligada, preset de impacto. Sem música se já houver som da live.",
        exemplo: "Gancho: \"vocês não vão acreditar no que o chat pediu\".\nO pedido do chat e a minha reação.\nO resultado.\nFechamento: \"segue pra ver a live completa\".",
    },
    Estilo {
        id: "tutorial",
        nome: "Tutorial",
        dica: "Passo a passo claro, com números na tela",
        guia: "ESTILO: tutorial passo a passo. Ritmo calmo; uma cena por passo, com \"na_tela\" numerado \
(\"1. Abra o projeto\", \"2. …\"). Transição \"dissolver\" entre passos. Abertura dizendo o resultado final; \
fechamento com resumo. Legenda limpa (preset discreto). Música baixa se houver.",
        exemplo: "Abertura: \"como deixar o áudio do seu vídeo profissional em 3 passos\".\nPasso 1: tirar o ruído (vídeo Tela_1).\nPasso 2: nivelar a voz (Tela_2).\nPasso 3: música de fundo baixinha (Tela_3).\nResumo dos três passos.",
    },
    Estilo {
        id: "vlog",
        nome: "Vlog",
        dica: "Dia a dia, leve, com música",
        guia: "ESTILO: vlog. Ritmo leve e variado; cenas de 2 a 6 s; \"dissolver\" entre lugares/momentos. \
\"na_tela\" para lugares e horas (\"8h · café\"). Música de fundo do começo ao fim se houver. Tarja só na \
primeira aparição de cada pessoa. Visual de cor quente.",
        exemplo: "Abertura: \"um dia comigo gravando o novo projeto\".\nManhã: café e organização (vídeo Manha_1).\nTarde: gravação no estúdio.\nNoite: resultado e o que aprendi.",
    },
    Estilo {
        id: "podcast",
        nome: "Podcast",
        dica: "Conversa, tarjas dos convidados, cortes no assunto",
        guia: "ESTILO: podcast/entrevista. Cenas longas acompanhando a conversa; \"corte\" ao trocar quem fala. \
Tarja com nome e função na primeira fala de cada convidado. \"na_tela\" só nas mudanças de assunto. \
Legenda ligada. Melhorar voz ligado.",
        exemplo: "Abertura com a pergunta mais forte do episódio.\nApresentação do convidado (tarja).\nAssunto 1, assunto 2, assunto 3.\nFechamento com a frase mais marcante.",
    },
    Estilo {
        id: "review",
        nome: "Review",
        dica: "Produto ou jogo: prós, contras e nota",
        guia: "ESTILO: review. Abertura com o veredito em uma frase; depois detalhes, prós e contras \
(\"na_tela\": \"PRÓS\", \"CONTRAS\"), e a nota final em destaque. Cortes secos; \"preto\" antes da nota.",
        exemplo: "Veredito: \"vale cada centavo, mas tem um problema\".\nO que é e quanto custa.\nPrós.\nContras.\nNota final: 8/10.",
    },
    Estilo {
        id: "anuncio",
        nome: "Anúncio",
        dica: "Curto e direto, chamada para ação",
        guia: "ESTILO: anúncio de 15 a 30 s. Problema → solução → prova → chamada para ação. Cenas de 2 a 4 s, \
cortes secos, \"na_tela\" com frases curtas de impacto e a chamada no fim (\"Baixe agora\", \"Link na bio\"). \
Música animada. Legenda de impacto.",
        exemplo: "Problema: \"seus vídeos demoram horas pra editar?\".\nSolução: o app.\nProva: antes e depois.\nChamada: \"baixe grátis, link na bio\".",
    },
];

pub fn estilo(id: &str) -> &'static Estilo {
    ESTILOS.iter().find(|e| e.id == id).unwrap_or(&ESTILOS[0])
}

/// O roteiro com a orientação do modelo na frente (o modelo padrão não muda nada).
pub fn com_estilo(id: &str, roteiro: &str) -> String {
    let e = estilo(id);
    if e.guia.is_empty() { roteiro.to_string() } else { format!("{}\n\nROTEIRO:\n{}", e.guia, roteiro.trim()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelos_tem_ids_unicos_e_o_padrao_nao_muda_o_roteiro() {
        let mut ids: Vec<&str> = ESTILOS.iter().map(|e| e.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), ESTILOS.len());
        assert_eq!(com_estilo("padrao", "abc"), "abc");
        assert!(com_estilo("games", "abc").contains("games") && com_estilo("games", "abc").ends_with("abc"));
        assert_eq!(estilo("nao-existe").id, "padrao");
    }
}

#[cfg(test)]
mod testes_cortes {
    #[test]
    fn modelo_de_cortes_games_muda_o_pedido() {
        let p = crate::cortes::instrucoes_modelo(3, "podcast");
        let g = crate::cortes::instrucoes_modelo(3, "games");
        assert_eq!(p, crate::cortes::instrucoes(3));
        assert!(g.starts_with(&p) && g.contains("gameplay"));
    }
}
