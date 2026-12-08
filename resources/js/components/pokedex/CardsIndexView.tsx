import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { formatDate, formatMoney, titleCase } from '../../lib/pokemon';
import type { Card, CardListing } from '../../types/pokemon';
import { PokedexLegalStrip, PokedexPageHead } from './PokedexChrome';
import { ArrowLeftIcon, ArrowRightIcon, SearchIcon } from './PokedexIcons';

function cardsHref(domain: string, q: string, page: number): string {
    const params = new URLSearchParams();

    if (domain === 'pocket') {
        params.set('domain', 'pocket');
    }

    if (q) {
        params.set('q', q);
    }

    if (page > 1) {
        params.set('page', String(page));
    }

    return `/cartas?${params.toString()}`;
}

function Prices({ card }: { card: Card }) {
    const usd = formatMoney(card.priceUsd, 'USD');
    const eur = formatMoney(card.priceEur, 'EUR');

    if (!usd && !eur) {
        return (
            <span className="dex-price-row">
                <span>PREÇO</span>
                <strong>SEM DADOS</strong>
            </span>
        );
    }

    return (
        <>
            {usd ? (
                <span className="dex-price-row">
                    <span>TCG</span>
                    <strong>{usd}</strong>
                </span>
            ) : null}
            {eur ? (
                <span className="dex-price-row">
                    <span>CM</span>
                    <strong>{eur}</strong>
                </span>
            ) : null}
        </>
    );
}

function CardArt({ card }: { card: Card }) {
    const [failed, setFailed] = useState(false);

    if (!card.image || failed) {
        return (
            <span className="dex-pocket-empty">
                <span className="dex-pocket-ball" aria-hidden>
                    <span className="dex-pocket-ball-band" />
                    <span className="dex-pocket-ball-center" />
                </span>
                SEM IMAGEM
            </span>
        );
    }

    return (
        <img
            src={card.image}
            alt={`Carta ${card.name}`}
            loading="lazy"
            decoding="async"
            onError={() => setFailed(true)}
        />
    );
}

function CardPocket({ card }: { card: Card }) {
    return (
        <Link href={`/cartas/${encodeURIComponent(card.id)}`} className="dex-card-pocket">
            <span className="dex-pocket-frame">
                <CardArt card={card} />
                {card.rarity ? <span className="dex-rarity-tag">{card.rarity}</span> : null}
            </span>
            <span className="dex-card-menu">
                <span className="dex-card-name">{titleCase(card.name)}</span>
                <span className="dex-card-set">{card.setName}</span>
                <span className="dex-card-rarity">{card.rarity ?? 'Carta Pokémon'}</span>
                <Prices card={card} />
                <span className="dex-card-open" aria-hidden>
                    ABRIR CARTA ▶
                </span>
            </span>
        </Link>
    );
}

export default function CardsIndexView({ listing, q }: { listing: CardListing; q: string }) {
    const [value, setValue] = useState(q);
    const domain = listing.domain === 'pocket' ? 'pocket' : 'tcg';
    const releaseDate = formatDate(listing.setReleaseDate);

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

    return (
        <div className="dex-content-scroll">
            <div className="dex-cards">
                <PokedexPageHead
                    title="CARTAS"
                    kicker="ÁLBUM DE CARTAS · PREÇOS DE REFERÊNCIA"
                    meta={`${listing.total ?? listing.items.length} ITENS`}
                >
                    <div className="dex-cards-tools">
                        <nav className="dex-tab-switch" aria-label="Domínio de cartas">
                            <Link
                                href={cardsHref('tcg', q, 1)}
                                aria-current={domain === 'tcg' ? 'page' : undefined}
                                preserveScroll
                            >
                                TCG
                            </Link>
                            <Link
                                href={cardsHref('pocket', q, 1)}
                                aria-current={domain === 'pocket' ? 'page' : undefined}
                                preserveScroll
                            >
                                POCKET
                            </Link>
                        </nav>

                        <form onSubmit={submit} className="dex-search dex-search-inline">
                            <label htmlFor="dex-cards-search">BUSCAR</label>
                            <div className="dex-search-box">
                                <SearchIcon aria-hidden />
                                <input
                                    id="dex-cards-search"
                                    value={value}
                                    onChange={(event) => setValue(event.target.value)}
                                    placeholder="nome da carta (ex.: charizard)"
                                />
                                <button type="submit">BUSCAR</button>
                            </div>
                        </form>
                    </div>
                </PokedexPageHead>

                <div className="dex-set-strip">
                    <span className="dex-set-name">{listing.setName ?? 'Cartas Pokémon'}</span>
                    <span>{releaseDate ? `LANÇAMENTO ${releaseDate.toUpperCase()}` : 'CATÁLOGO PÚBLICO'}</span>
                    <span>{listing.query ? `BUSCA: ${listing.query}` : 'PREÇOS EM USD E EUR'}</span>
                </div>

                <div className="dex-album">
                    {listing.items.map((card) => (
                        <CardPocket key={card.id} card={card} />
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="dex-dex-empty">Nenhuma carta encontrada. Tente o nome em inglês.</p>
                ) : null}

                <nav className="dex-pager" aria-label="Paginação do catálogo">
                    {listing.hasPrevious ? (
                        <Link
                            href={cardsHref(domain, q, listing.page - 1)}
                            className="dex-action-button dex-action-small"
                        >
                            <ArrowLeftIcon />
                            ANTERIOR
                        </Link>
                    ) : (
                        <span className="dex-action-button dex-action-small is-disabled">
                            <ArrowLeftIcon />
                            ANTERIOR
                        </span>
                    )}
                    <span className="dex-pager-count">
                        PÁGINA {listing.page}
                        {listing.totalPages ? ` DE ${listing.totalPages}` : ''}
                    </span>
                    {listing.hasNext ? (
                        <Link
                            href={cardsHref(domain, q, listing.page + 1)}
                            className="dex-action-button dex-action-small"
                        >
                            PRÓXIMA
                            <ArrowRightIcon />
                        </Link>
                    ) : (
                        <span className="dex-action-button dex-action-small is-disabled">
                            PRÓXIMA
                            <ArrowRightIcon />
                        </span>
                    )}
                </nav>

                <PokedexLegalStrip />
            </div>
        </div>
    );
}
