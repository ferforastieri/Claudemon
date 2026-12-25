# Product

<!-- impeccable:product-schema 1 -->

## Platform

web, android

## Users

Fãs de Pokémon em português do Brasil que consultam a Pokédex, acompanham preços de cartas, leem notícias curadas, estudam o meta competitivo e montam times. Usam o portal no navegador do computador para pesquisa densa e no celular para consultas rápidas. Uma conta desbloqueia chat com histórico, times privados e moderação para administradores.

## Product Purpose

O Ziken TVCG é um guia de campo independente que reúne dados públicos de Pokémon, cartas, preços, notícias e competitivo em um só lugar, com um assistente que responde usando essa mesma base e mostra as fontes. O sucesso é o treinador encontrar um dado confiável, entender o contexto e agir sem precisar abrir cinco sites.

## Positioning

Um guia de campo curado, não uma enciclopédia genérica: a mesma ficha reúne espécime, tipo, preço de mercado, uso competitivo e notícia relacionada, e o chat responde a partir dessa base com citações. O aviso de projeto de fã e a atribuição das fontes fazem parte do produto.

## Operating Context

Consultas rápidas durante uma partida ou negociação, comparação de preços entre TCGplayer e Cardmarket, leitura de notícias com fonte original, montagem de times de até seis Pokémon com EVs/IVs, análise de fraquezas e calculadora de dano. A moderação de notícias é uma tarefa administrativa separada. Tudo é em pt-BR.

## Capabilities and Constraints

- Stack: Dioxus 0.8 (alpha) fullstack em uma única crate Rust — backend Axum/server functions, web em WebAssembly e Android nativo com `dioxus/native` (Blitz/Vello/WGPU/Winit), sem Laravel, SQLite, WebView, Tauri ou React/Inertia.
- PostgreSQL com pgvector: as 37 tabelas originais preservadas (com a coluna aditiva `card_sets.abbreviation` para a sigla oficial das coleções), `document_chunks.embedding vector(768)`, busca híbrida vetorial/textual e a tabela aditiva `grading_reports` para laudos e certificados do Ziken Grade.
- IA com Cloudflare Workers AI/AI Gateway: chat com ferramentas tipadas, RAG sobre notícias publicadas, Pokédex, cartas e competitivo, embeddings de 768 dimensões e citações.
- Dados públicos de PokéAPI, TCGdex e Smogon sincronizados por comandos CLI; mídia/sprites remotos e marca local em `assets/brand/`.
- Chat autenticado com limite por conta e histórico; visitante vê o campo, mas é convidado a entrar.
- Times privados com link público só de leitura; análise determinística de dano.
- Ziken Grade: avaliação virtual com IA em envio único e sem campos digitáveis, de cartas (frente, verso e 4 lados obrigatórios; nota ZKN 0 a 10, inspeção em preto e branco e slab 3D, com identificação automática no catálogo interno) e de Pokémon de videogame (1 a 4 prints da tela de summary; raridade e indícios, sem garantir legitimidade), com laudo salvo, certificado digital e link público não listado; exige login e deixa claro que não é certificação oficial PSA/TAG.
- Sem pagamentos, marketplace ou venda de cartas; fotos são enviadas somente no fluxo autenticado do Ziken Grade e não aparecem no certificado público.

## Brand Commitments

- Nome completo: Ziken TVCG. Usar Ziken na navegação e no assistente.
- Símbolo em forma de Z e wordmark vetorial próprios. Torchic acompanha o chat.
- Paleta Torchic e tipografia Archivo / Barlow Condensed conforme [DESIGN.md](DESIGN.md).
- Aviso de projeto de fã e links legais em todas as páginas, inclusive na home.

## Evidence on Hand

- Sprites locais: `assets/brand/255-*`, `256-*`, `257-*`, com fonte em `assets/brand/ATTRIBUTION.md`.
- Schema PostgreSQL versionado em `database/schema.sql`; dados reais vêm do banco e das integrações públicas.
- Rotas em `src/main.rs`; páginas em `src/pages/`; API em `src/rpc.rs` e `src/server.rs`; serviços em `src/services/`.
- Não existem depoimentos, clientes, preços próprios ou métricas de negócio. Nada disso deve ser inventado.

## Product Principles

- O dado vem primeiro; a interface existe para deixar o dado legível e acionável.
- Toda afirmação externa tem fonte e data; o chat não simula resultado.
- O tom é de caderno de campo: direto, curioso e preciso, sem hype.
- A mesma linguagem serve à consulta rápida e à leitura longa.
- O aviso de fã e os direitos das fontes são parte da experiência, não rodapé escondido.

## Accessibility & Inclusion

Contraste AA, foco visível, alvos de toque de pelo menos 44 px, navegação por teclado, `aria-live` no chat, respeito a `prefers-reduced-motion`, textos alternativos e nenhuma informação transmitida apenas por cor.
