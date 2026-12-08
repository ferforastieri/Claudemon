import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';
import Pagination from '../../components/Pagination';
import PokemonTile from '../../components/PokemonTile';
import { useB2Direction, useB3Direction, useVisualDirection } from '../../lib/direction';
import type { PokemonListing } from '../../types/pokemon';
import B2Pokedex from '../../visual/b2/B2Pokedex';
import B3Pokedex from '../../visual/b3/B3Pokedex';
import DirectionPokedex from '../../visual/DirectionPokedex';
import type { VisualChat } from '../../visual/DirectionSidebar';

interface Props {
    listing: PokemonListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}

export default function PokedexIndex({ listing, q, chat = null, authenticated = false }: Props) {
    const b2 = useB2Direction();
    const b3 = useB3Direction();
    const direction = useVisualDirection();
    const [value, setValue] = useState(q);

    if (b3) {
        return <B3Pokedex listing={listing} q={q} chat={chat} authenticated={authenticated} />;
    }

    if (b2) {
        return <B2Pokedex listing={listing} q={q} chat={chat} authenticated={authenticated} />;
    }

    if (direction) {
        return (
            <DirectionPokedex direction={direction} listing={listing} q={q} chat={chat} authenticated={authenticated} />
        );
    }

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
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="border-b-2 border-ink pb-5">
                    <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">Índice de espécimes</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Todos os Pokémon sincronizados da PokéAPI, com número nacional, tipos e ficha completa. Use a
                        busca para encontrar um espécime pelo nome.
                    </p>
                </header>

                <div className="mt-6 grid gap-8 lg:grid-cols-[15rem_minmax(0,1fr)]">
                    <aside className="lg:sticky lg:top-36 lg:self-start">
                        <form onSubmit={submit} className="border border-ink/30 bg-paper-light p-3">
                            <label htmlFor="pokedex-search" className="t-label text-[0.58rem]">
                                Nome do espécime
                            </label>
                            <input
                                id="pokedex-search"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="ex.: pikachu"
                                className="field mt-1 text-sm"
                            />
                            <div className="mt-2 flex gap-2">
                                <button type="submit" className="btn btn-primary flex-1 px-2 text-xs">
                                    Buscar
                                </button>
                                {q ? (
                                    <button type="button" onClick={clear} className="btn px-2 text-xs">
                                        Limpar
                                    </button>
                                ) : null}
                            </div>
                        </form>

                        <div className="mt-4 flex items-start gap-3 border-t border-rule pt-4">
                            <img
                                src="/brand/256-pixel.png"
                                alt=""
                                aria-hidden
                                className="sprite-pixel h-10 w-10 object-contain"
                            />
                            <div>
                                <p className="t-label text-[0.55rem]">Lista de campo</p>
                                <p className="mt-1 text-sm leading-5 text-ink-soft">
                                    {listing.total}{' '}
                                    {listing.total === 1 ? 'espécime catalogado' : 'espécimes catalogados'}. Página{' '}
                                    {listing.page} de {listing.totalPages}.
                                </p>
                            </div>
                        </div>

                        {q ? (
                            <p className="note mt-4 text-xs">
                                Filtro ativo: <strong>{q}</strong>.{' '}
                                <button type="button" onClick={clear} className="link">
                                    remover
                                </button>
                            </p>
                        ) : null}
                    </aside>

                    <section aria-label="Lista de Pokémon">
                        {listing.items.length > 0 ? (
                            <div className="grid gap-x-8 sm:grid-cols-2">
                                {listing.items.map((pokemon) => (
                                    <PokemonTile key={pokemon.id} pokemon={pokemon} />
                                ))}
                            </div>
                        ) : (
                            <EmptyState
                                title="Nenhum espécime encontrado"
                                description="Tente outro nome ou volte ao índice completo. A busca usa o nome em inglês, como aparece na PokéAPI."
                                action={
                                    <Link href="/pokedex" className="btn btn-primary">
                                        Ver todos os espécimes
                                    </Link>
                                }
                            />
                        )}

                        <Pagination
                            basePath="/pokedex"
                            page={listing.page}
                            hasPrevious={listing.hasPrevious}
                            hasNext={listing.hasNext}
                            query={q || undefined}
                        />
                    </section>
                </div>
            </main>
        </AppLayout>
    );
}
