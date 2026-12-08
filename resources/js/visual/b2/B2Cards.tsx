import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { withB2Direction } from '../../lib/direction';
import { formatDate, formatMoney, titleCase } from '../../lib/pokemon';
import type { Card, CardListing } from '../../types/pokemon';
import type { VisualChat } from '../DirectionSidebar';
import { B2LegalStrip, B2PageHead } from './B2Chrome';
import B2Frame from './B2Frame';
import { ArrowLeftIcon, ArrowRightIcon, SearchIcon } from './B2Icons';

function cardsHref(domain: string, q: string, page: number): string {
    const params = new URLSearchParams({ direction: 'b2' });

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
            <span className="b2-price-row">
                <span>PREÇO</span>
                <strong>SEM DADOS</strong>
            </span>
        );
    }

    return (
        <>
            {usd ? (
                <span className="b2-price-row">
                    <span>TCG</span>
                    <strong>{usd}</strong>
                </span>
            ) : null}
            {eur ? (
                <span className="b2-price-row">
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
            <span className="b2-pocket-empty">
                <span className="b2-pocket-ball" aria-hidden>
                    <span className="b2-pocket-ball-band" />
                    <span className="b2-pocket-ball-center" />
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
        <Link href={withB2Direction(`/cartas/${encodeURIComponent(card.id)}`)} className="b2-card-pocket">
            <span className="b2-pocket-frame">
                <CardArt card={card} />
                {card.rarity ? <span className="b2-rarity-tag">{card.rarity}</span> : null}
            </span>
            <span className="b2-card-menu">
                <span className="b2-card-name">{titleCase(card.name)}</span>
                <span className="b2-card-set">{card.setName}</span>
                <span className="b2-card-rarity">{card.rarity ?? 'Carta Pokémon'}</span>
                <Prices card={card} />
                <span className="b2-card-open" aria-hidden>
                    ABRIR CARTA ▶
                </span>
            </span>
        </Link>
    );
}

function CardsContent({ listing, q }: { listing: CardListing; q: string }) {
    const [value, setValue] = useState(q);
    const domain = listing.domain === 'pocket' ? 'pocket' : 'tcg';
    const releaseDate = formatDate(listing.setReleaseDate);

    function submit(event: FormEvent) {
        event.preventDefault();
        const params: Record<string, string> = { direction: 'b2' };

        if (value.trim()) {
            params.q = value.trim();
        }

        if (domain === 'pocket') {
            params.domain = 'pocket';
        }

        router.get('/cartas', params, { preserveScroll: true });
    }

    return (
        <div className="b2-content-scroll">
            <div className="b2-cards">
                <B2PageHead
                    title="CARTAS"
                    kicker="ÁLBUM DE CARTAS · PREÇOS DE REFERÊNCIA"
                    meta={`${listing.total ?? listing.items.length} ITENS`}
                >
                    <div className="b2-cards-tools">
                        <nav className="b2-tab-switch" aria-label="Domínio de cartas">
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

                        <form onSubmit={submit} className="b2-search b2-search-inline">
                            <label htmlFor="b2-cards-search">BUSCAR</label>
                            <div className="b2-search-box">
                                <SearchIcon aria-hidden />
                                <input
                                    id="b2-cards-search"
                                    value={value}
                                    onChange={(event) => setValue(event.target.value)}
                                    placeholder="nome da carta (ex.: charizard)"
                                />
                                <button type="submit">BUSCAR</button>
                            </div>
                        </form>
                    </div>
                </B2PageHead>

                <div className="b2-set-strip">
                    <span className="b2-set-name">{listing.setName ?? 'Cartas Pokémon'}</span>
                    <span>{releaseDate ? `LANÇAMENTO ${releaseDate.toUpperCase()}` : 'CATÁLOGO PÚBLICO'}</span>
                    <span>{listing.query ? `BUSCA: ${listing.query}` : 'PREÇOS EM USD E EUR'}</span>
                </div>

                <div className="b2-album">
                    {listing.items.map((card) => (
                        <CardPocket key={card.id} card={card} />
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="b2-dex-empty">Nenhuma carta encontrada. Tente o nome em inglês.</p>
                ) : null}

                <nav className="b2-pager" aria-label="Paginação do catálogo">
                    {listing.hasPrevious ? (
                        <Link
                            href={cardsHref(domain, q, listing.page - 1)}
                            className="b2-action-button b2-action-small"
                        >
                            <ArrowLeftIcon />
                            ANTERIOR
                        </Link>
                    ) : (
                        <span className="b2-action-button b2-action-small is-disabled">
                            <ArrowLeftIcon />
                            ANTERIOR
                        </span>
                    )}
                    <span className="b2-pager-count">
                        PÁGINA {listing.page}
                        {listing.totalPages ? ` DE ${listing.totalPages}` : ''}
                    </span>
                    {listing.hasNext ? (
                        <Link
                            href={cardsHref(domain, q, listing.page + 1)}
                            className="b2-action-button b2-action-small"
                        >
                            PRÓXIMA
                            <ArrowRightIcon />
                        </Link>
                    ) : (
                        <span className="b2-action-button b2-action-small is-disabled">
                            PRÓXIMA
                            <ArrowRightIcon />
                        </span>
                    )}
                </nav>

                <B2LegalStrip />
            </div>
        </div>
    );
}

export default function B2Cards({
    listing,
    q,
    chat = null,
    authenticated = false,
}: {
    listing: CardListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    return (
        <B2Frame active="/cartas" chat={chat} authenticated={authenticated}>
            <CardsContent listing={listing} q={q} />
        </B2Frame>
    );
}
