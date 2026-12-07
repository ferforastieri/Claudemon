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

## Shell nativo

- A janela é criada pelo Rust para aplicar navegação e recuperação com escopo no portal; `create` fica desligado no config.
- No release, o app verifica a conectividade do portal antes de abrir. Se o host estiver inacessível, carrega uma tela local em pt-BR com status de conexão e botão de retry.
- Uma camada injetada no portal detecta `offline`/`online` em tempo de execução e oferece retry sem depender de outra tela.
- Links `http(s)`, `mailto` e `tel` fora do domínio do portal abrem no navegador/aplicativo do sistema. O WebView só navega no domínio configurado.
- No Android/iOS, o voltar do sistema usa o histórico do WebView; na raiz do portal ele fecha o app. Em rota interna sem histórico, volta para `/`.
- Sessão e cookies usam o armazenamento persistente padrão do WebView entre aberturas. Logout continua sendo responsabilidade do portal; ao encerrar a sessão, os cookies são limpos pelo próprio servidor.
- `viewport-fit=cover` e `env(safe-area-inset-*)` cobrem a área segura; o desktop abre com mínimo de 360×640.
- Nenhum comando IPC é registrado e nenhuma capability é concedida ao site. O plugin opener é chamado apenas pelo Rust, não pelo conteúdo remoto. O CSP do conteúdo remoto continua sendo responsabilidade do servidor web.

Ícones são os do template até a identidade visual ser definida. A publicação em lojas fica na issue própria.

## Validação

```sh
npm run native:test
cargo fmt --manifest-path native/src-tauri/Cargo.toml --check
cargo check --manifest-path native/src-tauri/Cargo.toml --locked
```

Roteiro manual em aparelho (Android/iOS), com o release configurado:

1. Abra o app online e faça login; feche e reabra para confirmar que a sessão persiste.
2. Faça logout no portal, feche e reabra; confirme que voltou à tela de login.
3. Navegue por uma rota interna e use o botão voltar do sistema; confirme que o WebView volta e não fecha o app.
4. Na raiz do portal, use o voltar; confirme que o app fecha.
5. Ative o modo avião e abra o app; confirme a tela local de recuperação, o status em pt-BR e o retry.
6. Com o app aberto, ative o modo avião; confirme o aviso de sem conexão e o retry após voltar a rede.
7. Toque em um link externo; confirme que abre no navegador e não dentro do WebView.
8. Abra um campo de formulário no fim da tela; confirme que o teclado não cobre o campo e que a área segura é respeitada.
9. Gire o aparelho e confirme que o layout continua utilizável.

A compilação nativa depende de bibliotecas WebKit/GTK no Linux, SDK/NDK e Java no Android e Xcode no iOS. Testes de configuração e `cargo check` de desktop não substituem a validação em aparelho.

## Android na CI

O workflow `.github/workflows/android.yml` gera um APK de debug como artefato do
GitHub Actions em `workflow_dispatch` ou tags `v*`. Ele não publica em lojas.
Configure as variáveis de repositório `CLAUDEMON_PORTAL_URL` (HTTPS) e
`CLAUDEMON_APP_IDENTIFIER` (reverse-DNS) antes de rodar. O APK usa a URL remota do
portal e não embarca o backend.
