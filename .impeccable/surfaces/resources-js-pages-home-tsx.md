---
version: 1
slug: "resources-js-pages-home-tsx"
primary_target: "resources/js/pages/Home.tsx"
related_targets: []
---

# Home / chat

**Mode:** Operate. O visitante precisa consultar dados e conversar; a página é uma ferramenta, não uma peça de persuasão.

**Audience and job:** fãs de Pokémon em pt-BR que abrem o site para perguntar sobre um Pokémon, preço de carta, meta ou time. A home é o chat, e o visitante não logado precisa entender que pode escrever, mas só envia depois de entrar.

**Proof and content:** histórico real de chat para conta logada; estado vazio com Torchic e sugestões; convite honesto para visitante; fontes citadas; rodapé de projeto de fã e links legais.

**Constraints:** não mudar backend de IA/RAG, contrato de `/chat`, auth ou schema; preservar props `chat` e `authenticated`; pt-BR; AA; `prefers-reduced-motion`.

## Direction contract

**THESIS:** uma folha de caderno de campo aberta na mesa, com a pergunta escrita na mesma página em que a resposta é anotada; recusa o hero centralizado, o dashboard escuro e o card de chat ao lado de uma landing.

**OWN-WORLD:** papel `#F4E7CE`, pauta `#CDBA9B`, tinta `#1E1611`, margem `#B11226`; abas de fichário, fita adesiva, carimbo, meio-tom e sprites recortados. Instrument Serif nos títulos, Instrument Sans no corpo, monoespaçada em datas, números e rótulos. Acentos Torchic `#F9A03F`, Combusken `#E4572E`, Blaziken `#B11226` e dourado `#F2B705` como marcas de campo.

**STORY:** o visitante reconhece um guia de treinador, entende que o chat é o produto, escreve e vê que precisa entrar para enviar. A conta logada encontra o histórico e continua a conversa; o rodapé lembra que é um projeto de fã com fontes.

**FIRST VIEWPORT:** abaixo das abas de fichário, a folha tem “Diário de campo” em serif à esquerda, linha de data e fonte, Torchic preso com fita no canto superior e o log de conversa em pauta ocupando o centro. A linha de pergunta fica na base da folha com o botão “Registrar”. Sem card, sem glow, sem gradiente de texto.

**FORM:** mundo fixado pelo briefing (`caderno de campo / guia de treinador`); sem sorteio. `seed: none (pinned)`, “caderno de campo / guia de treinador”.

**FINISH:** unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.
