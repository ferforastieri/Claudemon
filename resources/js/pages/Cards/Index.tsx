import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import Pagination from '../../components/Pagination';
import TradingCardTile from '../../components/TradingCardTile';
import { formatDate } from '../../lib/pokemon';
import type { CardListing } from '../../types/pokemon';

interface Props {
    listing: CardListing;
    q: string;
}

export default function CardsIndex({ listing, q }: Props) {
    const [value, setValue] = useState(q);
    const releaseDate = formatDate(listing.setReleaseDate);

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/cartas', value.trim() ? { q: value.trim() } : {}, { preserveScroll: true });
    }

    function clear() {
        setValue('');
        router.get('/cartas', {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/cartas">
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-end justify-between gap-6">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-yellow-200 uppercase">
                            Cartas & preços
                        </p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            {q ? `Cartas para “${q}”` : (listing.setName ?? 'Cartas Pokémon')}
                        </h1>
                        <p className="mt-2 text-sm text-slate-400">
                            {q
                                ? `${listing.items.length} resultados nesta página · página ${listing.page}`
                                : `Lançamento ${releaseDate ?? 'recente'} · página ${listing.page}${
                                      listing.totalPages ? ` de ${listing.totalPages}` : ''
                                  }`}
                        </p>
                    </div>

                    <form onSubmit={submit} className="flex w-full max-w-md gap-2">
                        <input
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            placeholder="Buscar carta por nome (ex.: charizard)"
                            className="min-w-0 flex-1 rounded-full border border-white/10 bg-white/[0.03] px-4 py-2.5 text-sm text-white outline-none placeholder:text-slate-500 focus:border-yellow-200/40"
                        />
                        <button
                            type="submit"
                            className="rounded-full bg-yellow-300 px-5 py-2.5 text-sm font-semibold text-[#141005] transition hover:bg-yellow-200"
                        >
                            Buscar
                        </button>
                    </form>
                </div>

                {q ? (
                    <div className="mt-4 flex items-center gap-3 text-sm text-slate-400">
                        <span>Filtro ativo: {q}</span>
                        <button type="button" onClick={clear} className="text-yellow-200 hover:text-yellow-100">
                            limpar
                        </button>
                    </div>
                ) : (
                    <p className="mt-6 rounded-2xl border border-yellow-200/15 bg-yellow-200/[0.04] px-4 py-3 text-xs text-yellow-100/80">
                        Preços de referência do mercado internacional. Valores em USD (TCGplayer) e EUR (Cardmarket) não
                        incluem frete nem impostos.
                    </p>
                )}

                {listing.items.length > 0 ? (
                    <div className="mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
                        {listing.items.map((card) => (
                            <TradingCardTile key={card.id} card={card} />
                        ))}
                    </div>
                ) : (
                    <div className="mt-10 rounded-3xl border border-white/10 bg-white/[0.02] p-10 text-center">
                        <p className="text-lg font-semibold text-white">Nenhuma carta encontrada</p>
                        <p className="mx-auto mt-2 max-w-md text-sm text-slate-400">
                            Tente o nome em inglês, como aparece na carta original.
                        </p>
                        <Link
                            href="/cartas"
                            className="mt-5 inline-block rounded-full border border-white/15 px-5 py-2.5 text-sm font-semibold text-white transition hover:border-yellow-200/40"
                        >
                            Ver lançamentos
                        </Link>
                    </div>
                )}

                <Pagination
                    basePath="/cartas"
                    page={listing.page}
                    hasPrevious={listing.hasPrevious}
                    hasNext={listing.hasNext}
                    query={q || undefined}
                />
            </main>
        </AppLayout>
    );
}
