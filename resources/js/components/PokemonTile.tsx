import { Link } from '@inertiajs/react';

import { pokemonNumber, titleCase } from '../lib/pokemon';
import type { PokemonSummary } from '../types/pokemon';
import PokemonSprite from './PokemonSprite';
import TypeBadge from './TypeBadge';

export default function PokemonTile({ pokemon }: { pokemon: PokemonSummary }) {
    return (
        <Link
            href={`/pokedex/${encodeURIComponent(pokemon.name)}`}
            className="group grid grid-cols-[3.5rem_minmax(0,1fr)_auto] items-center gap-3 border-b border-rule py-3 pr-1 transition-colors hover:bg-torchic-soft/30"
        >
            <PokemonSprite id={pokemon.id} name={pokemon.name} className="h-14 w-14" imageClassName="h-12 w-12" />
            <div className="min-w-0">
                <p className="t-label text-[0.56rem]">{pokemonNumber(pokemon.id)}</p>
                <h3 className="font-display truncate text-xl leading-none text-ink">{titleCase(pokemon.name)}</h3>
                <div className="mt-1.5 flex flex-wrap gap-1">
                    {pokemon.types.map((type) => (
                        <TypeBadge key={type} type={type} />
                    ))}
                </div>
            </div>
            <span
                aria-hidden
                className="font-mono text-lg text-ink-soft transition-transform group-hover:translate-x-1"
            >
                →
            </span>
        </Link>
    );
}
