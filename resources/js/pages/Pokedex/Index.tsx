import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import Pagination from '../../components/Pagination';
import PokemonTile from '../../components/PokemonTile';
import type { PokemonListing } from '../../types/pokemon';

interface Props {
    listing: PokemonListing;
    q: string;
}

export default function PokedexIndex({ listing, q }: Props) {
    const [value, setValue] = useState(q);

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/pokedex', value.trim() ? { q: value.trim() } : {}, { preserveScroll: true });
    }

    function clear() {
        setValue('');
        router.get('/pokedex', {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/pokedex">
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-end justify-between gap-6">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Pokédex</p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            {q ? `Resultados para “${q}”` : 'Todos os Pokémon'}
                        </h1>
                        <p className="mt-2 text-sm text-slate-400">
                            {listing.total} {listing.total === 1 ? 'Pokémon encontrado' : 'Pokémon encontrados'} ·
                            página {listing.page} de {listing.totalPages}
                        </p>
                    </div>

                    <form onSubmit={submit} className="flex w-full max-w-md gap-2">
                        <input
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            placeholder="Buscar por nome (ex.: pikachu)"
                            className="min-w-0 flex-1 rounded-full border border-white/10 bg-white/[0.03] px-4 py-2.5 text-sm text-white outline-none placeholder:text-slate-500 focus:border-emerald-300/40"
                        />
                        <button
                            type="submit"
                            className="rounded-full bg-emerald-400 px-5 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300"
                        >
                            Buscar
                        </button>
                    </form>
                </div>

                {q ? (
                    <div className="mt-4 flex items-center gap-3 text-sm text-slate-400">
                        <span>Filtro ativo: {q}</span>
                        <button type="button" onClick={clear} className="text-emerald-300 hover:text-emerald-200">
                            limpar
                        </button>
                    </div>
                ) : null}

                {listing.items.length > 0 ? (
                    <div className="mt-8 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                        {listing.items.map((pokemon) => (
                            <PokemonTile key={pokemon.id} pokemon={pokemon} />
                        ))}
                    </div>
                ) : (
                    <div className="mt-10 rounded-3xl border border-white/10 bg-white/[0.02] p-10 text-center">
                        <p className="text-lg font-semibold text-white">Nenhum Pokémon encontrado</p>
                        <p className="mx-auto mt-2 max-w-md text-sm text-slate-400">
                            Tente outro nome ou volte para a Pokédex completa.
                        </p>
                        <Link
                            href="/pokedex"
                            className="mt-5 inline-block rounded-full border border-white/15 px-5 py-2.5 text-sm font-semibold text-white transition hover:border-emerald-300/40"
                        >
                            Ver todos os Pokémon
                        </Link>
                    </div>
                )}

                <Pagination
                    basePath="/pokedex"
                    page={listing.page}
                    hasPrevious={listing.hasPrevious}
                    hasNext={listing.hasNext}
                    query={q || undefined}
                />
            </main>
        </AppLayout>
    );
}
