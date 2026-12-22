# Avaliações do assistente

## Dataset

`evals/assistant_cases.json` contém casos versionados com:

- `question`: pergunta em pt-BR.
- `tool` e `arguments`: ferramenta esperada.
- `answer`: resposta dourada usada no harness fake.
- `facts`: fatos que precisam aparecer.
- `sources`: fontes que precisam ser citadas.
- `language`: idioma esperado.
- `max_age_days`: limite de atualidade das citações.

## Execução

A avaliação real do assistente requer PostgreSQL com pgvector, um banco
semeado (Pokédex, cartas, notícias e competitivo) e credenciais Cloudflare
configuradas. O harness fake/automatizado pode ser executado com um provedor
HTTP de teste (as URLs de API são configuráveis apenas para testes).

## Métricas e baseline

- Factual: fatos esperados presentes.
- Ferramentas: ferramenta esperada executada.
- Citações: todas as fontes obrigatórias presentes.
- Idioma: marcadores de pt-BR na resposta.
- Atualidade: `retrievedAt` das citações dentro do prazo.

Baseline mínimo: factual ≥ 0,8; ferramentas = 1,0; citações ≥ 0,8; idioma = 1,0;
atualidade = 1,0. O teste falha explicitamente abaixo disso.

## Como adicionar casos

1. Acrescente o caso ao JSON com id único.
2. Garanta que os dados necessários existam no banco de teste.
3. Rode o harness e ajuste baseline apenas com justificativa no PR.
4. Para casos subjetivos, registre a amostra em `evals/human-review.md`.

## Revisão humana

Casos de tom, utilidade e recusa segura não são totalmente capturados por
métricas. Use o roteiro de revisão humana e registre decisões no PR.
