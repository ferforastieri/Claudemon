import { Link } from '@inertiajs/react';

import { pokemonNumber, titleCase } from '../lib/pokemon';
import type { PokemonSummary } from '../types/pokemon';
import TypeBadge from './TypeBadge';

export default function PokemonTile({ pokemon }: { pokemon: PokemonSummary }) {
    return (
        <Link
            href={`/pokedex/${encodeURIComponent(pokemon.name)}`}
            className="group relative overflow-hidden rounded-3xl border border-white/10 bg-white/[0.03] p-4 transition duration-300 hover:-translate-y-1 hover:border-emerald-300/30 hover:bg-emerald-400/[0.06]"
        >
            <div
                aria-hidden
                className="absolute inset-x-6 top-6 h-32 rounded-full bg-emerald-400/10 blur-2xl transition group-hover:bg-emerald-300/20"
            />
            <div className="relative flex items-center justify-between text-xs text-slate-400">
                <span className="font-mono">{pokemonNumber(pokemon.id)}</span>
            </div>
            <div className="relative mt-2 grid h-32 place-items-center sm:h-36">
                {pokemon.image ? (
                    <img
                        src={pokemon.image}
                        alt={pokemon.name}
                        loading="lazy"
                        className="h-full w-full object-contain drop-shadow-[0_18px_20px_rgba(0,0,0,0.45)] transition duration-300 group-hover:scale-105"
                    />
                ) : (
                    <span className="text-4xl text-slate-600">?</span>
                )}
            </div>
            <div className="relative mt-3">
                <h3 className="text-base font-semibold text-white">{titleCase(pokemon.name)}</h3>
                <div className="mt-2 flex flex-wrap gap-1.5">
                    {pokemon.types.map((type) => (
                        <TypeBadge key={type} type={type} />
                    ))}
                </div>
            </div>
        </Link>
    );
}
