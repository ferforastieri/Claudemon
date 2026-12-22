# Fluxo de trabalho: Issue → branch → PR

Normativo para qualquer pessoa ou agente. Nenhuma mudança entra no `main` fora
deste fluxo.

## 1. Antes de implementar: Issue

Toda tarefa começa com uma Issue no GitHub, classificada em **um** tipo:

| Tipo | Label | Quando |
|---|---|---|
| Correção | `tipo: correção` | algo que existe se comporta errado |
| Melhoria | `tipo: melhoria` | evolução do que já existe: UX, desempenho, qualidade, processo |
| Nova função | `tipo: nova função` | capacidade que o produto ainda não tem |

Some também as labels de área que se aplicarem: `área: api`, `área: front`,
`área: native`, `área: ci`, `área: docs`, `área: segurança`, `área: dados`.

Use os templates de `.github/ISSUE_TEMPLATE/`. Antes de criar, procure uma Issue
existente; se já existir, comente nela em vez de duplicar.

A Issue tem contexto, objetivo, **critérios de aceite** verificáveis e, quando
houver, o que fica fora de escopo. Tarefa grande vira várias Issues; um PR
resolve uma Issue (ou uma parte declarada dela). Crie uma Issue por vez, com o
escopo que dá para revisar e validar de ponta a ponta.

## 2. Branch

```
<tipo>/<assunto-curto>       ex.: feat/pokedex-filtros, fix/cards-preco, ci/runner
```

`<tipo>` é o mesmo vocabulário do Conventional Commits (`feat`, `fix`, `ci`,
`docs`, `refactor`, `perf`, `test`, `chore`, `build`). Ver
[`git-conventions.md`](git-conventions.md).

Nunca faça push direto no `main`.

## 3. Pull Request = uma feature completa

Cada PR entrega uma funcionalidade inteira, não um passo dela:

- **Agrupe.** Correção pequena, ajuste de teste e refatoração entram dentro do PR
  da feature a que pertencem.
- **RPC + UI no mesmo PR.** Mudança de API em `src/rpc.rs`/`src/server.rs` e a
  tela Dioxus correspondente entram juntas.
- **Sem PR empilhado por padrão.** Empilhar multiplica conflitos; só quando a
  feature for grande demais para um PR revisável.
- **Manutenção avulsa** (dependências, docs, limpeza) vai num PR periódico de
  `chore: manutenção`, não um por item. PR só de documentação não roda CI.

O template `.github/pull_request_template.md` é obrigatório. Toda descrição tem:

1. **Issue** — `Closes #N` (ou `Refs #N` se resolve só parte).
2. **O que mudou** — o efeito para quem usa e o porquê das decisões não óbvias.
3. **Como foi validado** — comandos, testes novos e passo a passo manual;
   screenshot ou gravação quando mexe em UI.
4. **Riscos e limitações** — o que pode quebrar, o que ficou de fora, dívida
   assumida.
5. **Próximos passos** — Issues abertas (ou a abrir) como consequência.

Título do PR = Conventional Commit, porque vira a mensagem no `main` com squash.

## 4. Antes de pedir review

- [ ] `scripts/verify.sh` verde (fmt, clippy servidor/wasm, testes, build web)
- [ ] `cargo audit` verde quando `Cargo.lock` mudar (a CI roda de qualquer forma)
- [ ] `scripts/build-android.sh` quando `src/`, `android/`, `Cargo.toml` ou o
      empacotamento Android for tocado
- [ ] nenhum segredo ou chave no repositório/frontend
- [ ] docs normativas atualizadas se a regra ou o comando mudou

O hook `pre-push` roda `scripts/verify.sh` automaticamente; docs-only passa direto.
Mudanças no renderer nativo/Android também rodam `scripts/build-android.sh`.
`git push --no-verify` só em emergência, e a CI ainda vai cobrar o gate.

## 5. Merge

Squash merge, só com CI verde e review aprovado. Quem abriu não faz merge do
próprio PR sem aprovação de outra pessoa — inclusive agente.

A CI roda no GitHub (`ubuntu-latest`) com PostgreSQL/pgvector em service
container; o deploy de produção roda no Gitea Actions com runner próprio label
`claudemon`. Ver [`quality-pipeline.md`](quality-pipeline.md) e
[`deployment.md`](deployment.md).
