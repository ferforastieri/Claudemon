# Cálculo de dano

## Decisão

O motor roda em Rust, dentro do servidor (`compute_damage` em `src/server.rs`),
e não chama serviços externos por request. Isso mantém o cálculo determinístico,
testável e disponível mesmo sem rede.

## Fórmula atual

Nível 100, sem RNG:

```text
base = ((22 * poder * (ataque / 100)) / 50 + 2) * STAB * (crítico ? 1.5 : 1)
dano_min = floor(base * 0.85)
dano_max = floor(base)
percentual = dano / HP_do_defensor * 100
```

- Poder base usado nesta versão: 80.
- Ataque vem da estatística base do atacante no seed; HP do defensor vem da
  estatística base (mínimo 1; padrão 100 quando desconhecido).
- STAB: 1.5x; crítico: 1.5x quando solicitado.
- Efetividade é considerada 1.0 nesta calculadora simplificada; tipo do move
  usa o primeiro tipo do atacante.
- A resposta inclui dano mínimo/máximo, HP do defensor, percentuais, KO
  indicativo (`dano_min >= HP`) e a nota de cálculo local determinístico.

## Limitações

- Sem tabela completa de efetividade, habilidades, itens, clima, terreno,
  status, multi-hit ou simulação de turno completo.
- A análise assume os slots salvos no time e não considera o oponente real.
