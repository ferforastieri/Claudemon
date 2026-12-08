import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';
import Pagination from '../../components/Pagination';
import TradingCardTile from '../../components/TradingCardTile';
import { formatDate } from '../../lib/pokemon';
import { useB2Direction, useB3Direction, useVisualDirection } from '../../lib/direction';
import type { CardListing } from '../../types/pokemon';
import B2Cards from '../../visual/b2/B2Cards';
import B3Cards from '../../visual/b3/B3Cards';
import DirectionCards from '../../visual/DirectionCards';
import type { VisualChat } from '../../visual/DirectionSidebar';

interface Props {
    listing: CardListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}

export default function CardsIndex({ listing, q, chat = null, authenticated = false }: Props) {
    const b2 = useB2Direction();
    const b3 = useB3Direction();
    const direction = useVisualDirection();
    const [value, setValue] = useState(q);

    if (b3) {
        return <B3Cards listing={listing} q={q} chat={chat} authenticated={authenticated} />;
    }

    if (b2) {
        return <B2Cards listing={listing} q={q} chat={chat} authenticated={authenticated} />;
    }

    if (direction) {
        return (
            <DirectionCards direction={direction} listing={listing} q={q} chat={chat} authenticated={authenticated} />
        );
    }
    const domain = listing.domain === 'pocket' ? 'pocket' : 'tcg';
    const releaseDate = formatDate(listing.setReleaseDate);

    function domainHref(next: 'tcg' | 'pocket'): string {
        const params = new URLSearchParams();

        if (next === 'pocket') {
            params.set('domain', 'pocket');
        }

        if (q) {
            params.set('q', q);
        }

        const search = params.toString();

        return search ? `/cartas?${search}` : '/cartas';
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        const params: Record<string, string> = {};

        if (value.trim()) {
            params.q = value.trim();
        }

        if (domain === 'pocket') {
            params.domain = 'pocket';
        }

        router.get('/cartas', params, { preserveScroll: true });
    }

    function clear() {
        setValue('');
        router.get('/cartas', domain === 'pocket' ? { domain: 'pocket' } : {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/cartas">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="border-b-2 border-ink pb-5">
                    <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">Catálogo de cartas</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Fichas de cartas Pokémon com raridade, coleção e preços de referência do TCGplayer e do
                        Cardmarket. Valores não incluem frete nem impostos.
                    </p>
                    <div className="mt-4 flex flex-wrap items-end justify-between gap-4">
                        <nav aria-label="Domínio de cartas" className="flex gap-1">
                            <Link
                                href={domainHref('tcg')}
                                preserveScroll
                                aria-current={domain === 'tcg' ? 'page' : undefined}
                                className={`border border-ink/30 border-b-0 px-3 py-2 font-mono text-[0.62rem] font-semibold tracking-[0.08em] uppercase ${
                                    domain === 'tcg' ? 'bg-paper-light text-ink' : 'bg-paper-deep text-ink-soft'
                                }`}
                            >
                                TCG tradicional
                            </Link>
                            <Link
                                href={domainHref('pocket')}
                                preserveScroll
                                aria-current={domain === 'pocket' ? 'page' : undefined}
                                className={`border border-ink/30 border-b-0 px-3 py-2 font-mono text-[0.62rem] font-semibold tracking-[0.08em] uppercase ${
                                    domain === 'pocket' ? 'bg-paper-light text-ink' : 'bg-paper-deep text-ink-soft'
                                }`}
                            >
                                Pocket
                            </Link>
                        </nav>

                        <form onSubmit={submit} className="flex w-full min-w-0 max-w-md gap-2">
                            <label htmlFor="cards-search" className="sr-only">
                                Buscar carta por nome
                            </label>
                            <input
                                id="cards-search"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="Buscar carta por nome (ex.: charizard)"
                                className="field flex-1 text-sm"
                            />
                            <button type="submit" className="btn btn-primary px-3 text-xs">
                                Buscar
                            </button>
                        </form>
                    </div>
                </header>

                <div className="mt-4 flex flex-wrap items-baseline justify-between gap-2">
                    <p className="t-label text-[0.6rem]">
                        {q
                            ? `${listing.items.length} resultados nesta página · página ${listing.page}`
                            : `${listing.setName ?? (domain === 'pocket' ? 'Pokémon TCG Pocket' : 'Cartas Pokémon')} · lançamento ${releaseDate ?? 'recente'} · página ${listing.page}${
                                  listing.totalPages ? ` de ${listing.totalPages}` : ''
                              }`}
                    </p>
                    {q ? (
                        <button type="button" onClick={clear} className="link text-xs">
                            limpar filtro
                        </button>
                    ) : null}
                </div>

                <p className="note mt-3 text-xs">
                    {domain === 'pocket'
                        ? 'Pokémon TCG Pocket é o jogo digital; preços de mercado podem não existir para estas cartas.'
                        : 'Preços de referência do mercado internacional em USD (TCGplayer) e EUR (Cardmarket).'}
                </p>

                {listing.items.length > 0 ? (
                    <div className="mt-6 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-4">
                        {listing.items.map((card) => (
                            <TradingCardTile key={card.id} card={card} />
                        ))}
                    </div>
                ) : (
                    <EmptyState
                        title="Nenhuma carta encontrada"
                        description="Tente o nome em inglês, como aparece na carta original."
                        action={
                            <Link href={domainHref('tcg')} className="btn btn-primary">
                                Ver lançamentos
                            </Link>
                        }
                    />
                )}

                <Pagination
                    basePath="/cartas"
                    page={listing.page}
                    hasPrevious={listing.hasPrevious}
                    hasNext={listing.hasNext}
                    query={q || undefined}
                    domain={domain === 'pocket' ? 'pocket' : undefined}
                />
            </main>
        </AppLayout>
    );
}
