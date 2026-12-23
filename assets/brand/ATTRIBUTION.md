# Sprites da linha evolutiva

Assets locais usados na home e nos exemplos do produto. Os mascotes são servidos localmente, sem hotlink. Os sprites por id usam primeiro a cópia local dos 50 primeiros Pokémon em `public/brand/preview/`; os demais ainda vêm da PokéAPI em runtime, com fallback local em `/brand/placeholder.svg`. O próximo passo recomendado é um cache local/proxy no backend para eliminar esse último hotlink.

| Arquivo | Pokémon | Origem |
| --- | --- | --- |
| `255-pixel.png` | Torchic | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/255.png |
| `256-pixel.png` | Combusken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/256.png |
| `257-pixel.png` | Blaziken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/257.png |
| `255-artwork.png` | Torchic | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/255.png |
| `256-artwork.png` | Combusken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/256.png |
| `257-artwork.png` | Blaziken | https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/other/official-artwork/257.png |

Fonte: repositório público [PokeAPI/sprites](https://github.com/PokeAPI/sprites), espelho dos sprites oficiais e das artes oficiais.

Pokémon e os nomes dos personagens são marcas de Nintendo, The Pokémon Company, Creatures Inc. e Game Freak. O Ziken TVCG é um projeto de fã independente, sem vínculo com os detentores da marca.

Os itens da navegação são sprites de [PokéAPI/sprites](https://github.com/PokeAPI/sprites/tree/master/sprites/items).
Archivo e Barlow Condensed foram obtidas via Fontsource. Licenças SIL OFL em `archivo.LICENSE` e `barlow-condensed.LICENSE`.
O símbolo `ziken.svg`, o favicon `ziken-favicon.svg`, o lockup `ziken-tvcg.svg` e as versões PNG em `assets/brand/` e `android/res/` foram desenhados para o projeto.

## Sprites locais por id

A interface usa uma cópia local dos sprites da PokéAPI em `public/brand/preview/{id}.png` para os primeiros 50 Pokémon (listas, fichas, times e chat). A fonte é a mesma: [PokeAPI/sprites](https://github.com/PokeAPI/sprites).

Para os demais ids, o sprite ainda é buscado da PokéAPI em runtime e cai no placeholder local se a rede falhar. O rollout deixou esse caminho explícito para que o próximo passo seja um proxy/cache no backend, sem mudar os componentes.

## Fontes

As fontes Instrument Sans, Instrument Serif e Silkscreen são servidas localmente em `public/fonts/`, obtidas do [Bunny Fonts](https://fonts.bunny.net/) (espelho do Google Fonts). Instrument Sans e Instrument Serif são licenciadas sob a SIL Open Font License; Silkscreen também é OFL.

### VT323

A VT323 é servida localmente em `public/fonts/vt323-400.woff2` e `public/fonts/vt323-400-latin-ext.woff2`, obtida do [Google Fonts](https://fonts.google.com/specimen/VT323) e licenciada sob a SIL Open Font License.
