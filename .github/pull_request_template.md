## Issue

Closes #

## O que mudou

<!-- O efeito para quem usa e o porquê das decisões não óbvias. -->

## Como foi validado

<!-- Comandos, testes novos e passo a passo manual. Anexe screenshot/gravação quando mexer em UI. -->

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `npm run types:check`
- [ ] `npm run check`
- [ ] `npm run build`
- [ ] `npm run native:test` (quando `native/` for tocado)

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
