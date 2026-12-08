# Sprites da linha evolutiva

Assets locais usados na home do Claudemon. Os mascotes são servidos localmente, sem hotlink. No site principal, os sprites de Pokémon por id (listas, fichas, times e chat) são carregados da PokéAPI em runtime, com fallback local em `/brand/placeholder.svg`. No preview das direções visuais, os exemplos vêm de `public/brand/preview/` (veja a seção no fim).

| Arquivo | Pokémon | Origem |
| --- | --- | --- |
| `255-pixel.png` | Torchic | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/255.png |
| `256-pixel.png` | Combusken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/256.png |
| `257-pixel.png` | Blaziken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/257.png |
| `255-artwork.png` | Torchic | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/255.png |
| `256-artwork.png` | Combusken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/256.png |
| `257-artwork.png` | Blaziken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/257.png |

Fonte: repositório público [PokeAPI/sprites](https://github.com/PokeAPI/sprites), espelho dos sprites oficiais e das artes oficiais.

Pokémon e os nomes dos personagens são marcas de Nintendo, The Pokémon Company, Creatures Inc. e Game Freak. O Claudemon é um projeto de fã independente, sem vínculo com os detentores da marca.

## Preview das direções visuais

O preview das direções (`?direction=a|b|c` e `?direction=b2`) usa uma cópia local dos sprites da PokéAPI em `public/brand/preview/{id}.png`, para os primeiros 50 Pokémon exibidos nas listas. Nada é buscado de outro host em runtime nesse preview. A fonte é a mesma: [PokeAPI/sprites](https://github.com/PokeAPI/sprites).

No site principal, os sprites por id das listas continuam vindo da PokéAPI em runtime. O rollout de uma direção deve trocar isso por cache local ou proxy no backend.

## Fontes

As fontes Instrument Sans, Instrument Serif e Silkscreen são servidas localmente em `public/fonts/`, obtidas do [Bunny Fonts](https://fonts.bunny.net/) (espelho do Google Fonts). Instrument Sans e Instrument Serif são licenciadas sob a SIL Open Font License; Silkscreen também é OFL.

### VT323 (direção B2)

A VT323 é servida localmente em `public/fonts/vt323-400.woff2` e `public/fonts/vt323-400-latin-ext.woff2`, obtida do [Google Fonts](https://fonts.google.com/specimen/VT323) e licenciada sob a SIL Open Font License.
