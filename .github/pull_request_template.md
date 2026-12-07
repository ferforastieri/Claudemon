## Issue

Closes #

## O que mudou

<!-- O efeito para quem usa e o porquê das decisões não óbvias. -->

## Como foi validado

<!-- Comandos, testes novos e passo a passo manual. Anexe screenshot/gravação quando mexer em UI. -->

- [ ] `npm run verify`
- [ ] `cargo audit` (quando `Cargo.lock` mudar; a CI também roda)
- [ ] `cargo fmt --manifest-path native/src-tauri/Cargo.toml --check` e `cargo check --manifest-path native/src-tauri/Cargo.toml --locked` (quando `native/` for tocado)

## Riscos e limitações

<!-- O que pode quebrar, o que ficou de fora e a dívida assumida. -->

## Próximos passos

<!-- Issues abertas ou a abrir como consequência deste PR. -->

## Checklist

- [ ] A Issue está classificada com `tipo:*` e `área:*`
- [ ] O PR entrega a funcionalidade completa (API + front + testes), sem passo solto
- [ ] Nenhum segredo, token ou chave Cloudflare foi exposto no frontend
- [ ] Chamada externa nova passa por service com cache e teste com fake
- [ ] Documentação normativa atualizada se a regra ou o comando mudou
