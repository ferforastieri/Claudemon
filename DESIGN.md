# Ziken TVCG — identidade Torchic

**Ziken** é o nome na interface, no chat e nos títulos das páginas. O nome completo aparece nos metadados, no rodapé e na distribuição. O símbolo combina a silhueta de uma ave e a diagonal do Z. O wordmark é um desenho vetorial de cinco letras.

- Símbolo: `assets/brand/ziken.svg`, usado no favicon e no ícone instalável (`assets/brand/ziken-favicon.svg`, `ziken-favicon.png` e `assets/icon.png`).
- Lockup completo: `assets/brand/ziken-tvcg.svg` (fonte vetorial) e `assets/brand/ziken-tvcg.png` em alta resolução para o app, inclusive Android nativo. O PNG é um lockup compacto: mantém o Z e o lettering ZIKEN e redesenha o TVCG na base em Barlow Condensed ExtraBold, maior e mais espesso, para continuar legível em cabeçalhos e rodapés pequenos.
- Laranja Torchic `#ff9858` para o topo e ações principais, grafite `#171619` no fundo, superfícies `#222022`, texto `#f5f6f2`, destaques `#ffb887`. Fichas ilustradas em `#f4d9bb` com tinta `#322022`.
- Archivo para leitura e controles; Barlow Condensed 800 para títulos. Os sprites mantêm a aparência pixelada; ilustrações e cartas preservam a proporção original.

## Navegação

O cabeçalho, o conteúdo e o rodapé usam a mesma largura máxima de 1440 px e margens internas de 32 px. Em telas menores, as margens passam a 18 px e depois a 14 px. O topo mostra Chat, Pokédex, Cartas, Competitivo e Notícias. Entrar ou Minha conta fica à direita. Times pertence a Competitivo.

Na home, o histórico ocupa a esquerda, a conversa e o formulário ficam no centro e os destaques à direita: três cartas, sugestões de parceiros com dados públicos do Smogon e uma notícia. No celular, o histórico passa para uma faixa horizontal acima da conversa e os destaques ficam abaixo dela. Uma resposta que cite uma espécie pode exibir uma ficha com a ilustração e os atributos da Pokédex.

As coleções precedem a grade de cartas. Na Pokédex, o foco do teclado e o cursor revelam uma carta relacionada; a ficha completa continua acessível por toque. Manter os estados de carregamento, erro, ausência de dados e de conteúdo restrito à conta.

## Estilos

Editar `assets/app.source.css` e gerar `assets/app.css` com a CLI do Tailwind 4.1.18:

```sh
tailwindcss -i assets/app.source.css -o assets/app.css --minify
```

O CSS compilado é distribuído pelo Dioxus. As fontes locais são registradas em `src/main.rs` para que os URLs correspondam aos arquivos do bundle.
