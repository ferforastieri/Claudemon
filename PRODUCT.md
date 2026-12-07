# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Fãs de Pokémon em português do Brasil que consultam a Pokédex, acompanham preços de cartas, leem notícias curadas, estudam o meta competitivo e montam times. Usam o portal no navegador do computador para pesquisa densa e no celular para consultas rápidas. Uma conta desbloqueia chat com histórico, times privados e moderação para administradores.

## Product Purpose

O Claudemon é um guia de campo independente que reúne dados públicos de Pokémon, cartas, preços, notícias e competitivo em um só lugar, com um assistente que responde usando essa mesma base e mostra as fontes. O sucesso é o treinador encontrar um dado confiável, entender o contexto e agir sem precisar abrir cinco sites.

## Positioning

Um guia de campo curado, não uma enciclopédia genérica: a mesma ficha reúne espécime, tipo, preço de mercado, uso competitivo e notícia relacionada, e o chat responde a partir dessa base com citações. O aviso de projeto de fã e a atribuição das fontes fazem parte do produto.

## Operating Context

Consultas rápidas durante uma partida ou negociação, comparação de preços entre TCGplayer e Cardmarket, leitura de notícias com fonte original, montagem de times de até seis Pokémon com EVs/IVs, análise de fraquezas e calculadora de dano. A moderação de notícias é uma tarefa administrativa separada. Tudo é em pt-BR.

## Capabilities and Constraints

- Stack existente: Laravel for Rust, Inertia v3, React 19, TypeScript, Tailwind v4 e Vite Plus.
- Dados públicos de PokéAPI, TCGdex e Smogon; sprites oficiais e pixel derivados do id.
- Chat autenticado com limite por conta e histórico; visitante vê o campo, mas é convidado a entrar.
- Times privados com link público só de leitura; análise determinística de dano.
- Sem pagamentos, upload de arquivos, marketplace ou venda de cartas.
- Não alterar autenticação, IA/RAG, pagamentos, SQL sensível ou schema nesta entrega.
- CSP permite imagens https; mascotes são servidos localmente em `public/brand/`.

## Brand Commitments

- Nome: Claudemon.
- Linha evolutiva mascote: Torchic, Combusken e Blaziken. Torchic no chat e no estado vazio; Combusken em listas e competitivo; Blaziken em times e detalhes.
- Paleta: Torchic `#F9A03F` / `#FFD9A0`; Combusken `#E4572E` / `#F7C948`; Blaziken `#B11226` / `#F2B705`; tinta `#1E1611`; papel `#F4E7CE` / `#EFE0C2`.
- Tipografia já carregada: Instrument Serif para display, Instrument Sans para texto, monoespaçada do sistema para números e rótulos.
- Mundo visual: caderno de campo / guia de treinador, com papel, pauta, margens, carimbos, fita adesiva, meio-tom e sprites como espécimes catalogados.
- Aviso de projeto de fã e links legais em todas as páginas, inclusive na home.

## Evidence on Hand

- Sprites locais: `public/brand/255-*`, `256-*`, `257-*`, com fonte em `public/brand/ATTRIBUTION.md`.
- Dados reais de Pokédex, cartas, notícias, competitivo e times no banco local e nas integrações públicas.
- Regras e rotas em `src/routes/web.rs`; testes de feature em `tests/`.
- Não existem depoimentos, clientes, preços próprios ou métricas de negócio. Nada disso deve ser inventado.

## Product Principles

- O dado vem primeiro; a interface existe para deixar o dado legível e acionável.
- Toda afirmação externa tem fonte e data; o chat não simula resultado.
- O tom é de caderno de campo: direto, curioso e preciso, sem hype.
- A mesma linguagem serve à consulta rápida e à leitura longa.
- O aviso de fã e os direitos das fontes são parte da experiência, não rodapé escondido.

## Accessibility & Inclusion

Contraste AA, foco visível, alvos de toque de pelo menos 44 px, navegação por teclado, `aria-live` no chat, respeito a `prefers-reduced-motion`, textos alternativos e nenhuma informação transmitida apenas por cor.
