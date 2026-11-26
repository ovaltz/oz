# Conexões por MCP no OZ AI Studio (proposta — nada decidido)

Pedido do dono em 26/11: ligar o app a serviços como **Magnific** e **Flow** (e outros) por MCP.
Este arquivo é só a pesquisa e o desenho proposto. **Decisão de produto é do dono**; nada foi
programado.

## O que é MCP, em português simples

MCP é uma "tomada padrão" para a IA do chat usar ferramentas de outros serviços. O serviço
oferece uma lista de ações (ex.: "aumentar imagem 4x"), e o Claude do chat pode chamá-las como já
chama `gerar_imagem`. O resultado volta para a tela como um bloco.

## O que cada serviço oferece (pesquisa de 26/11/2026)

### Magnific (antigo Freepik) — tem MCP oficial
- Servidor oficial na internet: `https://mcp.magnific.com` (protocolo "streamable HTTP").
- Entrada pela **conta do Magnific no navegador** (OAuth), sem copiar chave.
- Ferramentas: aumentar imagem (2x a 16x, modos Creative e Precision), gerar imagem e outras
  do site.
- **Custo:** só em planos pagos; cada ação gasta os mesmos créditos do site.
- Também há API comum (`api.magnific.com`) com chave, para usar sem MCP.

### Flow (Google, vídeo com Veo e imagem com Imagen) — **não tem MCP oficial**
- Existem vários projetos de terceiros (flow-mcp, Google-Flow_MCP, gflow-cli). A maioria
  **controla o Chrome logado** da pessoa e clica no site do Flow sozinho.
- Riscos: quebra quando o Google muda o site; pode ir contra os termos de uso do Google (risco
  à conta); alguns estão em fase "alfa"; licenças e manutenção a conferir.
- Caminho mais firme: o **Veo pela API oficial do Gemini** (chave do Google AI Studio, cobrado
  por vídeo). Há servidores MCP para isso (ex.: veo-mcp-server), ou dá para chamar a API direto.

### Outros candidatos
- Qualquer servidor MCP "remoto" (endereço https) que siga o padrão funciona do mesmo jeito.

## Desenho proposto

1. **Painel "Conexões"** (já existe no protótipo): lista de serviços com botão **Conectar**.
   Magnific primeiro, porque é oficial e entra pelo navegador.
2. **Conectar** abre o navegador para a pessoa entrar na conta; o app guarda o acesso no cofre do
   Windows (como já faz com as chaves de API).
3. Ao conectar, o app lê a lista de ferramentas do serviço e passa ao Claude do chat junto com as
   nossas. Cada ferramenta aparece com o nome do serviço ("Magnific: aumentar imagem").
4. **Aviso de custo antes de gastar crédito:** toda ação de serviço pago pede um clique de
   confirmação ("Isto gasta créditos do Magnific. Continuar?").
5. Resultado (imagem, vídeo) volta como bloco na tela, igual às gerações locais.
6. Com IA local (Ollama) também funciona, desde que o modelo saiba usar ferramentas.
7. "Adicionar outra conexão": campo para colar o endereço de um servidor MCP remoto (para
   usuários avançados).

## Perguntas para o dono

1. Começo pelo **Magnific oficial** (precisa de plano pago dele)?
2. No Flow: prefere o **Veo pela API oficial do Gemini** (seguro, pago por vídeo) ou aceita o
   risco de um projeto que **controla o Chrome** com a conta dele (usa os créditos do Flow, pode
   quebrar ou dar problema com a conta)?
3. Quer o campo "adicionar outra conexão" já na primeira versão, ou só a lista pronta?
4. O link do flow-mcp que você mandou a outra sessão não chegou aqui: mande de novo para eu
   avaliar esse projeto em especial.

## Fontes
- https://docs.magnific.com/modelcontextprotocol
- https://www.magnific.com/mcp
- https://docs.magnific.com/api-reference/image-upscaler-creative/image-upscaler
- https://glama.ai/mcp/servers/wangdong233/flow-mcp
- https://github.com/Mitanshp5/Google-Flow_MCP
- https://mcpservers.org/servers/ffroliva/gflow-cli
- https://pypi.org/project/veo-mcp-server
