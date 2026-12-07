# Convenções de git

Commits seguem [Conventional Commits](https://www.conventionalcommits.org), em
inglês, conforme a convenção global do repositório.

## Formato

```
<tipo>(<escopo opcional>)<!>: <descrição>

<corpo opcional>

<rodapé opcional>
```

O header tem no máximo **72 caracteres**. Detalhe vai no corpo, que não tem
limite.

## Tipos

| Tipo | Quando |
|---|---|
| `feat` | comportamento novo visível para quem usa |
| `fix` | correção de comportamento errado |
| `refactor` | muda a forma, não o comportamento |
| `perf` | refactor cujo objetivo é medida de desempenho |
| `docs` | documentação, incluindo `.claude/docs/` |
| `test` | teste novo ou corrigido, sem tocar em produção |
| `chore` | dependência, config, tarefa de manutenção |
| `build` | build, bundler, Docker, empacotamento |
| `ci` | workflow, runner, hook e automação |
| `revert` | desfaz um commit anterior |

Sem `style`: formatação entra junto do commit que a motivou.

## Escopo

Opcional, minúsculo, e nomeia a **área do repositório**, não o arquivo:

```
api · front · native · ci · docs · auth · cards · pokedex · deps
```

`feat(pokedex)` é útil; `feat(pokedex-page.tsx)` é o `git diff` escrito à mão.

## Breaking change

`!` antes dos dois-pontos, e o motivo no rodapé:

```
feat(api)!: tenant passa a vir da sessão, nunca do body

BREAKING CHANGE: clientes que mandavam tenantId no corpo recebem 400.
```

## A descrição descreve o efeito, não o diff

O header responde "o que muda para quem usa isso", no imperativo, minúsculo, sem
ponto final:

```
sim:  fix(cards): preço da Cardmarket aparece quando falta TCGplayer
não:  fix: ajustes
não:  fix(cards): adiciona fallback em card_from
não:  Fix(Cards): Preço corrigido.
```

O corpo é o lugar do **porquê** — o diff já mostra o quê.

## Branches

```
main                    protegida; só entra por PR com CI verde
<tipo>/<assunto-curto>  feat/, fix/, ci/, docs/, refactor/, perf/, test/, chore/
```

Toda branch nasce de uma Issue. Fluxo completo em
[`workflow.md`](workflow.md).

## Pull request

O título do PR segue a mesma convenção do commit — com squash merge, é ele que
vira a mensagem no `main`. A descrição segue
`.github/pull_request_template.md` (Issue, o que mudou, validação, riscos,
próximos passos) — ver [`workflow.md`](workflow.md).

Antes de abrir, rode o portão local descrito em
[`quality-pipeline.md`](quality-pipeline.md).

## Hook de commit

O script `prepare` liga `.githooks` após `npm install`/`npm ci`. O hook
`commit-msg` rejeita header fora do padrão ou com mais de 72 caracteres; o
`pre-push` roda `npm run verify`. Ver
[`quality-pipeline.md`](quality-pipeline.md#hooks-locais).
