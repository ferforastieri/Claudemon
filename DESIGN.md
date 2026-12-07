# Design

<!-- impeccable:design-schema 1 -->

## World

**Caderno de campo do treinador.** O Claudemon é o caderno que um treinador leva para a rota: papel creme, tinta escura, pauta azul-acinzentada, margem vermelha, abas de fichário, carimbos de borracha, fita adesiva, meio-tom e sprites colados como espécimes catalogados. Não é um dashboard escuro, uma landing de SaaS, um terminal de ficção científica ou uma coleção de cartões flutuantes.

O produto é uma ferramenta de consulta densa. O caderno dá conta do volume sem parecer planilha corporativa: a página é uma folha, as seções são entradas de diário, as tabelas são pautas, os dados são anotações com data e fonte.

## Direction contract

**THESIS:** uma página de caderno de campo aberta sobre a mesa, com a resposta na mesma folha em que se anota a pergunta; recusa o dashboard escuro de vidro, o hero centralizado e a grade de cartões iguais.

**OWN-WORLD:** papel `#F4E7CE` e `#EFE0C2`, tinta `#1E1611`, pauta `#CDBA9B`, margem `#B11226`; abas de fichário, carimbo, fita crepe, meio-tom e sprites recortados. Instrument Serif nos títulos, Instrument Sans no corpo, monoespaçada nos números, datas, códigos e rótulos. Acentos Torchic `#F9A03F`, Combusken `#E4572E`, Blaziken `#B11226` e dourado `#F2B705` usados como marcações de campo, nunca como gradiente decorativo.

**STORY:** o visitante reconhece um guia de treinador feito à mão, entende que os dados são curados e datados, e sabe onde consultar, comparar, montar time e perguntar. Visitante pode escrever, mas só entra na conversa depois de entrar; conta logada vê o histórico real.

**FIRST VIEWPORT:** abaixo das abas de fichário, uma folha com título editorial à esquerda (“Diário de campo”), linha de data e fonte, e a conversa ocupando a página. Torchic aparece como um espécime colado com fita no canto da folha, não como herói central. O campo de pergunta é uma linha de caderno na base, com o botão “Registrar”. Nenhum card, nenhum glow.

**FORM:** mundo fixado pelo briefing (`caderno de campo / guia de treinador`); sem sorteio. Seed: none (pinned), “caderno de campo / guia de treinador”.

**FINISH:** unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Color

| Token | Value | Use |
| --- | --- | --- |
| `paper` | `#F4E7CE` | fundo principal |
| `paper-deep` | `#EFE0C2` | faixas, cabeçalhos de tabela, folhas sobrepostas |
| `paper-light` | `#FAF1DD` | campos de formulário e notas |
| `ink` | `#1E1611` | texto principal, títulos, bordas fortes |
| `ink-soft` | `#5B4A3A` | texto secundário e metadados |
| `ink-faint` | `#6B5947` | legendas discretas e placeholders com contraste AA |
| `rule` | `#CDBA9B` | pauta, divisórias e bordas finas |
| `margin` | `#B11226` | linha de margem, carimbo de atenção, erro |
| `torchic` | `#F9A03F` | marca principal, link ativo, foco de campo |
| `torchic-soft` | `#FFD9A0` | realce de papel, fita, seleção |
| `combusken` | `#E4572E` | ação secundária, marcador de lista |
| `combusken-ink` | `#9A3A22` | texto de cobertura e ênfase sobre papel |
| `combusken-yellow` | `#F7C948` | destaque de dado, etiqueta |
| `blaziken` | `#B11226` | carimbo de identidade e estados críticos |
| `gold` | `#F2B705` | foco visível, sublinhado de dado |

Estratégia: **Restrained** com papel como campo dominante e tinta como estrutura. Os acentos da linha evolutiva são marcas de campo em pequena área: aba ativa, carimbo, sublinhado, ponto de tipo, fita. Proibido usar gradiente de texto, glow, vidro ou preenchimento saturado em grandes áreas.

Tipos de Pokémon usam uma paleta secundária terrosa e dessaturada, sempre com rótulo textual e um ponto colorido: fogo `#C4492C`, água `#3E6470`, planta `#5D6B38`, elétrico `#A87B12`, gelo `#5B7F7D`, lutador `#8C3B2E`, veneno `#6B4A64`, terra `#8A6A3B`, voador `#65657E`, psíquico `#9A5668`, inseto `#6F742E`, pedra `#77654B`, fantasma `#51485F`, dragão `#415D6A`, sombrio `#3D302B`, aço `#64696A`, fada `#9B6273`, normal `#726456`. Nunca usar esmeralda, roxo neon ou azul de template como cor de marca.

## Typography

- Display: **Instrument Serif**, peso 400, tamanhos 48–88 px no desktop, 36–52 px no mobile; linha 0.95–1.05; itálico só para uma palavra de ênfase, nunca em bloco.
- Corpo: **Instrument Sans**, 16–18 px, linha 1.65; texto longo em 17–19 px.
- Rótulos: monoespaçada do sistema (`ui-monospace, "SFMono-Regular", "Cascadia Mono", monospace`), 11–12 px, caixa alta, tracking 0.14em, com um traço antes ou depois.
- Números de dados: monoespaçada, tabular, alinhados à direita em tabelas.
- Hierarquia por escala, peso e espaço, nunca por card. Cada seção abre com um título serif e um fio de pauta; metadados ficam ao lado ou abaixo, nunca como rótulo acima do título.

## Materials and motifs

- **Pauta:** `repeating-linear-gradient` horizontal a cada 28 px, opacidade baixa, dentro de folhas de conteúdo; não no corpo inteiro.
- **Margem:** fio vertical `margin`, 1 px, a 48–64 px da borda esquerda do conteúdo, com furos de fichário circulares quando a largura permitir.
- **Fita adesiva:** retângulo translúcido `torchic-soft` com bordas irregulares via `clip-path` simples e leve rotação; prende sprites e notas.
- **Carimbo:** círculo ou retângulo com borda dupla de tinta, leve rotação (−3° a 3°), texto mono; usar com parcimônia em status e identidade.
- **Meio-tom:** pontos radiais minúsculos em `paper-deep` para preencher áreas de imagem ausente; nunca em cima de texto.
- **Sprites:** recorte com borda de tinta fina, fundo `paper-light`, sombra dura de 2–3 px (não blur), `image-rendering: pixelated` nos sprites de pixel. Cada sprite tem número de catálogo e nome.
- **Anotações:** sublinhado torto em `gold` ou `torchic` sob palavras-chave; setas desenhadas em SVG só quando ajudam a leitura.

## Layout

- Largura máxima 1240 px; gutter de 24–32 px; grid editorial de 12 colunas.
- Conteúdo alinhado à esquerda. Assimetria: coluna de contexto estreita (3–4 col) + coluna de dados larga (8–9 col); listas em duas colunas quando o dado é curto.
- Cabeçalho de página: título serif grande, subtítulo em uma ou duas linhas, fio de pauta e ações à direita quando houver. Nada de kicker ou rótulo acima do título.
- Tabelas: cabeçalho em `paper-deep`, linhas separadas por `rule`, hover com `torchic-soft` a 35%, números mono à direita.
- Formulários: campos como linhas de caderno, label mono acima, borda inferior `ink`, fundo `paper-light`; foco com sublinhado `gold` de 2 px.
- Botões: retângulo levemente irregular (border-radius 2–4 px) com borda de tinta e sombra dura; primário em `torchic` com texto `ink`; secundário em papel com borda de tinta. Nunca pills genéricas em tudo.
- Cards: evitar. Quando necessário, são “fichas” de papel com borda de tinta, fita e uma sombra curta de papel (0 2px 6px rgba(30,22,17,.12)); sem cantos de 24 px, sem sombra dura e sem blur.

## Navigation

- **Desktop:** cabeçalho fixo com marca à esquerda, busca em linha e abas de fichário na base do cabeçalho. Cada aba é uma etiqueta de papel com borda superior e inferior; a ativa sobe 4 px, recebe `torchic-soft` e um fio `torchic`. “Times” e “Conta” agrupados em uma aba “Mais” apenas se necessário; a largura mínima é 1024 px.
- **Mobile (<1024 px):** cabeçalho compacto com marca e botão de busca; barra inferior fixa com cinco destinos (Início, Pokédex, Cartas, Notícias, Mais). “Mais” abre uma folha de papel de baixo para cima com Competitivo, Times, Perfil/Entrar, Admin quando aplicável e links legais. Altura da barra 64 px; conteúdo com padding inferior de 80 px. Em 360 px os itens têm rótulos curtos e não quebram em três linhas.
- **Rodapé:** sempre presente, inclusive na home. Duas faixas: aviso de projeto de fã + fontes; links legais + “Claudemon · caderno de campo”. Na home, o rodapé é compacto (uma ou duas linhas) para o chat caber na viewport.

## Motion

- Entrada de página: opacidade 0→1 e translateY 8 px em 240 ms, uma vez.
- Chat: cada entrada aparece com 180 ms; indicador de digitação usa três pontos mono com pulso escalonado; sprite do Combusken balança 2° a cada 1,2 s.
- Hover de ficha: translateY(-2px) e sombra dura aumenta 1 px em 120 ms.
- Nada de glow, parallax, blur animado ou gradiente em movimento.
- `prefers-reduced-motion`: sem animações, sem transições de transformação; estados ainda mudam por cor e sublinhado.

## Page blueprints

- **Home/chat:** folha de diário com cabeçalho “Diário de campo”, data e fonte; Torchic preso com fita no canto; log em pauta; entradas do assistente com carimbo Blaziken e do treinador com marcador Combusken; sugestões como notas de margem; campo de pergunta na base com “Registrar”. Rodapé compacto.
- **Pokédex índice:** “Índice de espécimes” com busca em linha, contador, lista densa em duas colunas; cada item tem sprite pixel, número, nome, tipos e uma seta. Sem grade de cards.
- **Pokédex detalhe:** ficha de espécime: sprite grande em prancha com fita, número e carimbo shiny; à direita, nome serif, genus, texto de campo, tabela de medidas, habilidades e barras de stats como traços de tinta.
- **Cartas índice:** “Catálogo de cartas” com abas TCG/Pocket, filtros em linha e fichas de papel com imagem, raridade, preço em tabela mono. Sem cards flutuantes.
- **Carta detalhe:** prancha da carta com fita, ficha técnica, tabela de preços por variante e gráficos em papel milimetrado; histórico como linha de tinta.
- **Notícias índice:** “Recortes de jornal” em lista editorial assimétrica, imagem com meio-tom quando houver, fonte e data em mono; filtros como formulário de arquivo.
- **Notícia detalhe:** página de clipping com título serif, linha de fonte, imagem com legenda e conteúdo em coluna de leitura; links para fonte original.
- **Competitivo índice:** “Caderno de batalha” com filtros e tabela de uso; cada linha tem sprite pixel, rank, nome, uso em barra de tinta e tendência. Combusken como marcador de seção.
- **Competitivo detalhe:** ficha do meta com sprite, uso, período, grupos em tabelas de duas colunas.
- **Busca:** “Índice remissivo” com resultados agrupados, sprite quando Pokémon, fichas compactas e sugestões em notas.
- **Times índice:** “Fichas de time” com nome, formato, contagem, atualização e ações; Blaziken como marca.
- **Time form/show/análise/público:** folha de escalação com slots numerados, sprites, moves em lista, EVs/IVs em tabela; análise com tabela de fraquezas e calculadora como formulário de campo.
- **Conta/perfil:** “Ficha do treinador” com dados, segurança e privacidade em seções de caderno.
- **Auth:** capa de caderno com marca, formulário em folha única, links legais no rodapé.
- **Admin:** “Livro de registro” contido, tabelas densas e ações com carimbo; mesma família, menos expressão.
- **Legal:** documento datilografado em papel, coluna de leitura, sumário lateral em desktop.
- **Error:** página perdida com carimbo “404”, sprite de contexto e caminho de volta.

## Voice

Português do Brasil, direto e curioso. Rótulos de campo (“Espécime”, “Coleta”, “Fonte”, “Registro”), sem jargão de marketing. Nada de “eleve sua experiência”, “poderoso”, “revolucionário” ou “em breve” como desculpa. Dados sempre com fonte e data; o que não existe é dito como ausente.

## Anti-patterns

Proibido: fundo escuro de dashboard, glassmorphism, blur/glow, gradiente de texto, hero centralizado, três cards de feature, `rounded-2xl`/`shadow-lg` como padrão, emoji no lugar de ícone, ilustração genérica de IA, excesso de pills, microinterações em tudo, texto cinza claro sobre papel, contraste abaixo de AA, sprites gigantes centralizados sem função.
