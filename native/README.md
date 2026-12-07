# Claudemon — Tauri 2

Shell criado com `tauri init`. A interface é o portal React/Inertia servido pelo Laravel Rust. O backend permanece remoto. O mesmo projeto Tauri pode gerar Android, iOS e desktop; não contém cópia das telas.

## Desenvolvimento

Instale os pré-requisitos da plataforma: https://v2.tauri.app/start/prerequisites/

Na raiz do repositório:

```sh
npm ci
# Configure PostgreSQL e .env; em um terminal, inicie Laravel/Vite:
npm run dev
# Em outro terminal:
npm run native:dev
```

O devUrl padrão é `http://localhost:8000`. Em telefone/emulador, localhost não aponta para o computador: configure um override Tauri com `build.devUrl` contendo o endereço acessível do servidor e passe `--config /caminho/override.json` ao comando de desenvolvimento. O Laravel precisa escutar nessa interface; prefira `npm run build` sem Vite hot ativo para evitar assets apontando a localhost no telefone.

```sh
npm run native:android:init
npm run native:android:dev
# iOS exige macOS/Xcode:
npm run native:ios:init
npm run native:ios:dev
```

## Release

Escolha domínio hospedado e identificador reverse-DNS que você controle. Exporte `CLAUDEMON_PORTAL_URL` com a URL HTTPS do portal e `CLAUDEMON_APP_IDENTIFIER` com o identificador definitivo. Esses valores não são credenciais.

```sh
npm run native:configure
npm run native:android:build
# Em macOS:
npm run native:ios:build
# Desktop:
npm run native:build
```

O script gera `native/tauri.release.local.json`, ignorado pelo Git. O config base usa `https://claudemon.invalid` e identificador apenas de desenvolvimento; não distribua builds feitos diretamente com esse placeholder. Inicialize os projetos mobile com o identificador definitivo: após `native:configure`, use `cd native` e `../node_modules/.bin/tauri android init --config tauri.release.local.json` (ou `ios init`) antes de assinar/publicar.

## Limites desta base

Nenhum comando IPC é exposto e nenhuma capability é concedida ao site. Recursos nativos serão adicionados explicitamente, com escopo para o domínio confiável. O CSP do conteúdo remoto deve ser fornecido pelo servidor web; a configuração Tauri não protege automaticamente HTML remoto.

O shell depende da rede. Recuperação offline local, tratamento de links externos, login persistente, botão voltar e teclado ainda precisam de implementação/validação em aparelho. A estrutura está preparada, mas não é uma aplicação de loja finalizada. Ícones são os do template até a identidade visual ser definida.

Para validar sem publicar:

```sh
npm run native:test
cargo fmt --manifest-path native/src-tauri/Cargo.toml --check
cargo check --manifest-path native/src-tauri/Cargo.toml --locked
```

A compilação nativa depende de bibliotecas WebKit/GTK no Linux, SDK/NDK e Java no Android e Xcode no iOS. Testes de configuração não substituem essas compilações.

## Android na CI

O workflow `.github/workflows/android.yml` gera um APK de debug como artefato do
GitHub Actions em `workflow_dispatch` ou tags `v*`. Ele não publica em lojas.
Configure as variáveis de repositório `CLAUDEMON_PORTAL_URL` (HTTPS) e
`CLAUDEMON_APP_IDENTIFIER` (reverse-DNS) antes de rodar. O APK usa a URL remota do
portal e não embarca o backend.
