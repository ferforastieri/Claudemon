# Claudemon

Assistente amplo de Pokémon em português: Pokédex, competitivo, TCG e notícias com fontes.

## Arquitetura

Laravel Rust segue o skeleton oficial: React + Inertia + TypeScript + Tailwind em `resources/`; rotas, handlers, models, migrations, autenticação, filas e scheduler do framework no backend. O portal público e o futuro painel administrativo usam essa mesma base.

Tauri 2 em `native/` abre o portal hospedado em uma WebView para Android/iOS e desktop. As telas são as mesmas do navegador. O servidor Laravel Rust, PostgreSQL e as integrações Cloudflare continuam no servidor; não são embarcados no telefone. Não há frontend Expo, Vue ou uma segunda implementação das telas.

Base Laravel: https://github.com/laravel/rust, revisão `436322600d3171a138559a9b3f37b4893772dbb2`. Framework instalado: 0.2.0. Consulte as skills e a documentação da versão instalada antes de mudar APIs.

## Estado atual

- Portal responsivo React/Inertia com home, Pokédex e cartas.
- Pokédex persistida no PostgreSQL, alimentada por sincronização idempotente da PokéAPI (`pokemon:sync`) e servida sem chamada externa no request.
- Cartas persistidas no PostgreSQL, com sincronização TCGdex (`cards:sync`) para TCG tradicional e Pocket, snapshots de preço por variante/moeda/dia, listagem e detalhe (`/cartas/{id}`) com histórico acessível.
- Contas com cadastro, login/logout, verificação de e-mail, recuperação de senha e perfil, usando sessão do framework e mensagens em pt-BR.
- Ingestão de notícias por fontes RSS/Atom, sempre como rascunho, com painel administrativo para publicar/rejeitar e portal público apenas com artigos aprovados.
- Área competitiva com estatísticas mensais do Smogon por geração, formato, mês e rating, incluindo uso, tendência, moves, itens, habilidades, parceiros e spreads.
- Team builder autenticado com até seis Pokémon, validação de EVs/IVs, cláusulas de espécie/item, banlist por formato e link público somente leitura.
- Análise de time com fraquezas/resistências, cobertura ofensiva, tiers de velocidade e calculadora de dano determinística em Rust.
- Páginas legais em pt-BR (privacidade, termos, cookies e contato), aviso de projeto de fã e exportação/exclusão de conta pelo perfil.
- Base de acessibilidade e SEO: skip link, foco visível, landmarks, metadados sociais, `robots.txt`, `sitemap.xml` e estados vazios/erro reutilizáveis.
- Hardening de borda: rate limit por IP/usuário, CSP e headers de segurança, cookies de sessão seguros, limite de body e bloqueio de URLs internas em feeds.
- Home com destaques e chat real via Workers AI/AI Gateway, histórico por conta, limite de uso, ferramentas tipadas com fontes/citações e estado de erro honesto.
- RAG com pgvector: notícias publicadas são chunkadas/embedadas de forma idempotente e recuperadas como dados citados, com proteção contra prompt injection.
- Harness de avaliação do assistente com dataset dourado, métricas de fatos/ferramentas/citações/idioma/atualidade e baseline no CI.
- Busca global no cabeçalho e em `/buscar`, agrupando Pokémon, cartas, notícias publicadas e competitivo com índices trigram.
- Estrutura oficial Laravel e migration inicial ajustada para `AnyTransaction`.
- Shell Tauri gerado com o CLI oficial, sem permissões IPC para o conteúdo remoto.
- Workflow Android gera APK de debug como artefato do GitHub Actions; publicação em lojas não faz parte do escopo atual.
- Deploy de produção com systemd/Caddy e backup diário do PostgreSQL com retenção e restauração testada; observabilidade fica fora do escopo atual.
- Upload de documentos, fine-tuning e crawling fora das fontes autorizadas ainda não implementados.

## Documentação e fluxo

Toda mudança começa com uma Issue (`tipo: correção`, `tipo: melhoria` ou
`tipo: nova função`) e entra por PR, nunca por push direto no `main`.

| Documento | Conteúdo |
|---|---|
| [Fluxo de trabalho](.claude/docs/workflow.md) | Issue → branch → PR, critérios e merge |
| [Convenções de git](.claude/docs/git-conventions.md) | Conventional Commits, branches e PR |
| [Pipeline de qualidade](.claude/docs/quality-pipeline.md) | CI, runner self-hosted e portão local |
| [Arquitetura](.claude/docs/architecture.md) | Backend, frontend, services, cache e limites |
| [Testes](.claude/docs/testing.md) | Feature tests, fakes e banco de teste |

Os templates estão em `.github/ISSUE_TEMPLATE/` e
`.github/pull_request_template.md`.

## Desenvolvimento web

Requer Rust >= 1.99, Node conforme `package.json` e PostgreSQL.

```sh
npm ci
cargo run -- key:generate
# Configure DATABASE_URL no .env e crie o banco claudemon.
cargo run -- migrate
npm run dev
```

Cadastro, verificação e recuperação de senha enfileiram e-mail; o `npm run dev`
já sobe o worker, ou rode `cargo run -- queue:work` em outro terminal.

Administração:

```sh
# Promova o primeiro admin (o usuário precisa existir).
cargo run -- user:admin voce@exemplo.com

# Cadastre uma fonte e importe os feeds como rascunhos.
cargo run -- news:source:add "Fonte" https://exemplo.com/feed.xml --site-url https://exemplo.com
cargo run -- news:sync
```

Depois, acesse `/admin/noticias` com o usuário admin para revisar e publicar.

Competitivo:

```sh
cargo run -- competitive:sync 2024-01 gen9ou 1825
```

O comando baixa o recorte mensal do Smogon, valida o checksum e importa uso e
breakdowns de forma idempotente. A página fica em `/competitivo`.

```sh
npm run verify
```

O `verify` roda audit npm, fmt, clippy, testes, tipos, lint, build e o teste do
shell nativo. O hook `pre-push` executa o mesmo comando; `cargo audit` roda na
CI e pode ser rodado localmente quando `cargo-audit` estiver instalado.

Nunca exponha chaves Cloudflare no frontend. As variáveis Cloudflare em `.env.example` são reservas para integração futura.

A CI roda em um runner self-hosted no servidor pessoal, com as labels
`self-hosted`, `linux`, `x64` e `claudemon`. PR de fork é bloqueado por
segurança. Instalação e pré-requisitos estão em
[Pipeline de qualidade](.claude/docs/quality-pipeline.md).

## Aplicativo Tauri

Veja [native/README.md](native/README.md). O modo remoto depende de conexão e de um servidor Laravel acessível. O build Vite do Inertia não é um site estático independente para empacotar.

## Plano

1. Validar o shell em aparelhos: sessão, navegação/voltar, teclado, links externos e tratamento de falhas de conexão. Implementar uma tela local de recuperação antes da publicação.
2. Ferramentas tipadas e citações no chat, sem simular resultados quando o provedor falhar.
3. Busca textual e pgvector em PostgreSQL para documentos; dados estruturados consultados por ferramentas. Tratar conteúdo recuperado como dados, não instruções.
4. Testes de isolamento, contratos de ferramentas, cálculos e avaliações de português, citações e atualidade.

## Operação e pendências

Hospedar Laravel Rust e PostgreSQL com backups; Cloudflare fornece borda, IA e futuramente R2. Custos não são garantidos gratuitos. Definir domínio, identificador do aplicativo, fontes editoriais e orçamento antes do lançamento.

Publicação mobile exige SDKs, assinatura, contas de loja e testes em aparelhos. Ícones Tauri ainda são placeholders. Nenhum binário foi publicado. Os testes HTTP do backend precisam de PostgreSQL; a CI sobe o banco em service container e o ambiente local usa `DATABASE_URL`.
