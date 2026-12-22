## Issue

Closes #

## O que mudou

<!-- O efeito para quem usa e o porquê das decisões não óbvias. -->

## Como foi validado

<!-- Comandos, testes novos e passo a passo manual. Anexe screenshot/gravação quando mexer em UI. -->

- [ ] `DATABASE_URL=... scripts/verify.sh`
- [ ] `cargo audit` (quando `Cargo.lock` mudar; a CI também roda)
- [ ] `scripts/build-android.sh` (quando `src/`, `android/`, `Cargo.toml` ou `Dioxus.toml` forem tocados)

## Riscos e limitações

<!-- O que pode quebrar, o que ficou de fora e a dívida assumida. -->

## Próximos passos

<!-- Issues abertas ou a abrir como consequência deste PR. -->

## Checklist

- [ ] A Issue está classificada com `tipo:*` e `área:*`
- [ ] O PR entrega a funcionalidade completa (servidor/API + front + testes), sem passo solto
- [ ] O schema PostgreSQL (`database/schema.sql`) foi preservado sem tabelas/colunas destrutivas
- [ ] Nenhum segredo, token, chave Cloudflare ou Resend foi exposto no cliente
- [ ] Regras de servidor novas têm teste ou validação manual registrada
- [ ] Documentação normativa atualizada se a regra ou o comando mudou
