# Modelos candidatos — 1ª versão do agregador de IA

Pesquisa de 2026-11-15. Máquina de referência: RTX 3060 12 GB · 16 GB RAM · i5-11400F.
Selos estimados por fontes da web (não testados ainda). Nada escolhido: o dono seleciona.

> **Regra do dono (2026-11-15):** só entra modelo com qualidade de nível comercial
> (voz ≈ ElevenLabs, música ≈ Suno, imagem/vídeo ≈ líderes pagos). Leveza não basta.
> Método proposto: (1) pré-filtro por rankings cegos independentes (Artificial Analysis Arena);
> (2) banco de testes nosso com os mesmos pedidos, comparando lado a lado com a referência paga;
> (3) só passa o que o dono aprovar ouvindo/vendo.

Topo dos rankings abertos (nov/2026): imagem MiniMax H3-Image; vídeo MiniMax H3 768p;
voz Chatterbox-Turbo (65% vs ElevenLabs Turbo v2.5, MIT) e Voxtral TTS (conferir licença).
🟢 roda bem · 🟡 roda devagar/apertado · 🔴 não recomendado. ⚠️ = licença não comercial.

## Cérebro do chat (local)
| Modelo | Selo | Nota |
|---|---|---|
| Qwen3.5 9B (Q4) | 🟢 | Melhor em chamar ferramentas na faixa de 12 GB |
| Qwen 3 14B (Q4, ~9 GB) | 🟡 | Mais esperto, mas disputa a placa com o gerador |
| Claude (conta da pessoa) | 🟢 | Não usa a placa; recomendado para 12 GB |

Regra técnica: cérebro local e gerador não cabem juntos em 12 GB. O app descarrega um para carregar o outro.

## Imagem
| Modelo | Selo | Licença |
|---|---|---|
| Z-Image Turbo (FP8 ~8 GB / GGUF ~6 GB) | 🟢 | Apache 2.0 |
| FLUX.2 Klein 4B (GGUF, 4 passos) | 🟢 | Apache 2.0 |
| Qwen-Image 2.0 (FP8) | 🟡 | Apache 2.0 |
| Krea 2 Turbo (FP8) | 🟡 | Comunitária (conferir) |
| FLUX.1 Dev | 🟡 | ⚠️ não comercial |

## Vídeo
| Modelo | Selo | Nota |
|---|---|---|
| Wan 2.2 5B (FP8) | 🟢 | Mais recomendado para 12 GB |
| LTX-2.3 (FP8 destilado) | 🟡 | Vídeo com áudio; pede 64 GB de RAM para ficar bom |
| Wan 2.2 14B (GGUF) | 🟡 | Melhor qualidade, bem mais lento |
| MiniMax H3 (já baixado) | 🔴 | ~21 GB + leitor 32B |

## Áudio
| Modelo | Selo | Uso |
|---|---|---|
| MOSS-TTS 1.7B (~5 GB) | 🟢 | Voz + clonagem com 10 s de amostra |
| Kokoro | 🟢 | Voz leve, vozes prontas |
| ACE-Step 1.5 (~8 GB) | 🟢 | Música, até 10 min, Apache 2.0 |
| MiniMax Music 3 (int8) | 🟡 | Música com voz cantada |

## Vetor
| Modelo | Selo | Uso |
|---|---|---|
| Vetorização clássica (ex.: VTracer) | 🟢 | Imagem → SVG; não é IA, roda em qualquer PC |
| Caminho "imagem → vetor": Z-Image + vetorização | 🟢 | Texto → SVG passando por imagem |
| OmniSVG 1.1 4B (~16 GB) | 🔴 | Texto → SVG direto, Apache 2.0 |

## Estrelas de qualidade (proposta da IA)
Régua: ⭐⭐⭐⭐⭐ = empata com a referência paga do tipo (ElevenLabs, Suno, Midjourney, Kling/Veo).
- 5: empata ou ganha · 4: perto, defeitos raros · 3: bom para uso casual
- 2: defeitos visíveis · 1: só teste · 0: não serve (não entra na loja)
Nota = ranking cego (Artificial Analysis) + nosso banco de testes; o dono dá a palavra final.
Cartão mostra lado a lado: estrelas (qualidade) + selo (roda na sua máquina?) + tamanho + licença.
Nota é por tipo de tarefa: um modelo pode ser 5 em retrato e 3 em texto na imagem.
