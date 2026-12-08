import { Link } from '@inertiajs/react';

import { pokemonNumber, titleCase } from '../lib/pokemon';
import type { PokemonSummary } from '../types/pokemon';
import PokemonSprite from './PokemonSprite';
import TypeBadge from './TypeBadge';

export default function PokemonTile({ pokemon }: { pokemon: PokemonSummary }) {
    return (
        <Link href={`/pokedex/${encodeURIComponent(pokemon.name)}`} className="dex-row">
            <span style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 0 }}>
                <span className="dex-sprite-frame">
                    <PokemonSprite
                        id={pokemon.id}
                        name={pokemon.name}
                        className="dex-sprite"
                        imageClassName="dex-sprite"
                    />
                </span>
                <span style={{ minWidth: 0 }}>
                    <span className="dex-meta">{pokemonNumber(pokemon.id)}</span>
                    <span className="dex-row-title" style={{ display: 'block', marginTop: 2 }}>
                        {titleCase(pokemon.name)}
                    </span>
                    <span className="dex-inline" style={{ marginTop: 3 }}>
                        {pokemon.types.map((type) => (
                            <TypeBadge key={type} type={type} />
                        ))}
                    </span>
                </span>
            </span>
            <span aria-hidden className="dex-meta">
                ABRIR ▶
            </span>
        </Link>
    );
}
