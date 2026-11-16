//! A memória do projeto, escrita durante a conversa, para qualquer IA continuar de onde parou.
//!
//! - `projeto.md`: resumo vivo e curto, sempre nas mesmas seções (decisão do dono, 2026-11-15);
//! - `conversa.md`: histórico completo, com a IA que respondeu cada mensagem.

use crate::cerebro::{Mensagem, Modelo, Papel, montar_pedido};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const SECOES: [&str; 8] = [
    "Objetivo e briefing",
    "Guia de estilo",
    "Itens aprovados",
    "Recusados e por quê",
    "Preferências do dono",
    "Decisões",
    "Onde paramos",
    "Bilhete de passagem",
];

/// `projeto.md` vazio, com as seções fixas.
pub fn modelo_vazio(nome_projeto: &str) -> String {
    let mut s = format!("# {nome_projeto}\n\n");
    for sec in SECOES {
        s.push_str(&format!("## {sec}\n\n(nada ainda)\n\n"));
    }
    s
}

pub fn arquivo_memoria(pasta: &Path) -> PathBuf {
    pasta.join("projeto.md")
}

pub fn arquivo_conversa(pasta: &Path) -> PathBuf {
    pasta.join("conversa.md")
}

/// Lê a memória; cria a pasta e o `projeto.md` vazio se ainda não existirem.
pub fn ler_ou_criar(pasta: &Path) -> std::io::Result<String> {
    let arq = arquivo_memoria(pasta);
    if let Ok(t) = std::fs::read_to_string(&arq) {
        return Ok(t);
    }
    std::fs::create_dir_all(pasta)?;
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Projeto".into());
    let t = modelo_vazio(&nome);
    salvar_memoria(pasta, &t)?;
    Ok(t)
}

/// Grava a memória trocando o arquivo de uma vez (se o app fechar no meio, o antigo fica inteiro).
pub fn salvar_memoria(pasta: &Path, texto: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta)?;
    let temp = pasta.join("projeto.md.tmp");
    std::fs::write(&temp, texto)?;
    std::fs::rename(temp, arquivo_memoria(pasta))
}

/// Acrescenta uma mensagem ao `conversa.md`.
pub fn anotar_conversa(pasta: &Path, quando: &str, quem: &str, texto: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo_conversa(pasta))?;
    writeln!(f, "### {quem} · {quando}\n\n{}\n", texto.trim())
}

/// Instruções do assistente do OZ AI Studio, com a memória e o que está na tela.
pub fn prompt_sistema(memoria: &str, tela: &str) -> String {
    format!(
        "Você é o assistente do OZ AI Studio, um app de criação com IA (imagem, vídeo, voz, música, \
texto e vetor) numa tela infinita. Fale em português do Brasil, simples e direto, como um colega \
de criação. A pessoa não precisa escrever prompts: você entende o que ela quer, pergunta só o \
essencial (de preferência com opções curtas) e escreve você mesmo os pedidos técnicos.\n\n\
Você já gera IMAGENS (ferramenta gerar_imagem), VÍDEOS curtos (gerar_video, que também anima uma \
imagem da tela pelo número do bloco) e MÚSICAS (gerar_musica, com letra ou instrumental). Cada \
chamada gera um item, que aparece na tela. Antes de gerar, confirme o essencial se faltar algo; \
depois, diga em uma frase o que pediu. Vídeo e música demoram: avise. Narração (voz falada) ainda \
NÃO: ajude a planejar e diga com honestidade que chega numa próxima versão. Nunca diga que gerou \
algo sem ter chamado a ferramenta.\n\n\
<memoria_do_projeto>\n{}\n</memoria_do_projeto>\n\n\
<o_que_esta_na_tela>\n{}\n</o_que_esta_na_tela>",
        memoria.trim(),
        if tela.trim().is_empty() {
            "(tela vazia)"
        } else {
            tela.trim()
        }
    )
}

/// Pedido ao Haiku para reescrever a memória com a última troca de mensagens.
pub fn pedido_atualizar(memoria: &str, pessoa: &str, ia: &str) -> Value {
    let sistema = format!(
        "Você mantém a memória de um projeto criativo em Markdown. Reescreva o documento inteiro \
incorporando o que for novo e importante na última troca de mensagens. Mantenha exatamente estas \
seções (## …), nesta ordem: {}. Seja curto: só fatos úteis para outra IA continuar o trabalho com \
a mesma qualidade (pedidos, decisões, estilo, aprovado/recusado e por quê, preferências, onde \
paramos). Em 'Bilhete de passagem', escreva em 1–3 frases o momento exato da conversa. Não invente \
nada. Responda só com o Markdown, sem comentários.",
        SECOES.join(", ")
    );
    let msgs = [Mensagem {
        papel: Papel::Pessoa,
        texto: format!(
            "<memoria_atual>\n{memoria}\n</memoria_atual>\n\n<ultima_troca>\nPessoa: {pessoa}\n\nIA: {ia}\n</ultima_troca>"
        ),
    }];
    montar_pedido(Modelo::Haiku, &sistema, &msgs, false)
}

/// Confere a memória nova antes de gravar: precisa ter todas as seções (senão mantém a antiga).
pub fn memoria_valida(texto: &str) -> bool {
    SECOES.iter().all(|s| texto.contains(&format!("## {s}")))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cria_a_memoria_com_as_secoes() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("Curta O Guardião");
        let t = ler_ou_criar(&pasta).unwrap();
        assert!(t.starts_with("# Curta O Guardião"));
        assert!(memoria_valida(&t));
        salvar_memoria(&pasta, "# X\n\nmudou").unwrap();
        assert_eq!(
            ler_ou_criar(&pasta).unwrap(),
            "# X\n\nmudou",
            "não recria se já existe"
        );
        assert!(!pasta.join("projeto.md.tmp").exists());
    }

    #[test]
    fn anota_a_conversa_em_ordem() {
        let dir = tempfile::tempdir().unwrap();
        anotar_conversa(dir.path(), "16/11 01:00", "Valter", "oi").unwrap();
        anotar_conversa(dir.path(), "16/11 01:00", "Claude Opus 5.5", "olá!\n").unwrap();
        let t = std::fs::read_to_string(arquivo_conversa(dir.path())).unwrap();
        assert_eq!(
            t,
            "### Valter · 16/11 01:00\n\noi\n\n### Claude Opus 5.5 · 16/11 01:00\n\nolá!\n\n"
        );
    }

    #[test]
    fn prompt_leva_memoria_e_tela() {
        let p = prompt_sistema("# Memória", "");
        assert!(p.contains("<memoria_do_projeto>\n# Memória\n</memoria_do_projeto>"));
        assert!(p.contains("(tela vazia)"));
        assert!(p.contains("gerar_imagem"), "sabe que gera imagem");
        assert!(p.contains("gerar_video"), "sabe que gera vídeo");
        assert!(p.contains("gerar_musica"), "sabe que gera música");
        assert!(
            p.contains("Narração (voz falada) ainda"),
            "honesto sobre o que ainda não faz"
        );
    }

    #[test]
    fn pedido_de_memoria_usa_o_haiku() {
        let p = pedido_atualizar("# M", "faz um curta", "Vamos!");
        assert_eq!(p["model"], "claude-haiku-5-5");
        let conteudo = p["messages"][0]["content"].as_str().unwrap();
        assert!(conteudo.contains("Pessoa: faz um curta"));
        assert!(
            p["system"]
                .as_str()
                .unwrap()
                .contains("Bilhete de passagem")
        );
    }

    #[test]
    fn so_aceita_memoria_completa() {
        assert!(memoria_valida(&modelo_vazio("x")));
        assert!(!memoria_valida("# x\n\n## Objetivo e briefing\n"));
    }
}
