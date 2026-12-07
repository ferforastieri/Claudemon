# Cálculo de dano

## Decisão

O motor roda em Rust, dentro do backend, e não chama serviços externos por
request. Isso mantém o cálculo determinístico, testável e disponível mesmo sem
rede. Um serviço TypeScript/Showdown pode ser avaliado no futuro para cobertura
completa de moves e habilidades, mas não é necessário para o escopo atual.

## Fórmula

Nível 100, sem RNG:

```text
stat = floor((floor((2 * base + IV + floor(EV / 4)) * 100 / 100) + 5) * natureza)
hp   = (2 * base_hp + 31) + 100 + 10
dano = floor((((2 * nível / 5 + 2) * poder * ataque / defesa) / 50 + 2)
             * STAB * efetividade * clima * terreno * item * habilidade * crítico)
```

- Faixa exibida: 85% a 100% do dano máximo, sem rolagem aleatória.
- Naturezas: 1,1x no stat aumentado e 0,9x no reduzido.
- STAB: 1,5x; Adaptability: 2x.
- Itens suportados: Life Orb, Choice Band, Choice Specs, Expert Belt.
- Habilidades suportadas: Adaptability, Technician, Huge Power/Pure Power, Guts,
  Tinted Lens, Solar Power.
- Clima: sol/chuva em Fire/Water; terrenos: Electric/Grassy/Psychic em 1,3x.
- Defensor usa stats base, 0 EV, 31 IV e natureza neutra.

## Limitações

- Catálogo estático de moves; moves fora da lista retornam erro.
- Sem RNG, status, multi-hit, abilities defensivas, itens defensivos, campos
  laterais, terrenos para Pokémon não grounded ou simulação completa.
- A análise assume os slots salvos no time e não considera o oponente real.
