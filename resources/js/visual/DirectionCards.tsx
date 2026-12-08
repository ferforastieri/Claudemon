import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import type { VisualDirection } from '../lib/direction';
import { withDirection } from '../lib/direction';
import { formatDate, formatMoney } from '../lib/pokemon';
import type { Card, CardListing } from '../types/pokemon';
import DirectionFrame, { useDirectionFrame } from './DirectionFrame';
import type { VisualChat } from './DirectionSidebar';
import { FAN_NOTICE, LEGAL_LINKS } from './DirectionSidebar';

function cardsHref(direction: VisualDirection, domain: string, q: string, page: number): string {
    const params = new URLSearchParams({ direction });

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

function MenuButton({ direction }: { direction: VisualDirection }) {
    const { openSidebar } = useDirectionFrame();

    return (
        <button
            type="button"
            className={`vd-content-menu vd-content-menu-${direction}`}
            onClick={openSidebar}
            aria-controls="vd-sidebar"
            aria-label="Abrir menu"
        >
            Menu
        </button>
    );
}

function Prices({ card, compact = false }: { card: Card; compact?: boolean }) {
    const usd = formatMoney(card.priceUsd, 'USD');
    const eur = formatMoney(card.priceEur, 'EUR');

    if (!usd && !eur) {
        return <span className="vd-card-price is-empty">Sem preço</span>;
    }

    return (
        <span className={`vd-card-prices ${compact ? 'is-compact' : ''}`}>
            {usd ? (
                <span>
                    <span className="vd-price-source">TCG</span> {usd}
                </span>
            ) : null}
            {eur ? (
                <span>
                    <span className="vd-price-source">CM</span> {eur}
                </span>
            ) : null}
        </span>
    );
}

function DomainSwitch({ direction, domain, q }: { direction: VisualDirection; domain: string; q: string }) {
    return (
        <nav className="vd-domain-switch" aria-label="Domínio de cartas">
            <Link
                href={cardsHref(direction, 'tcg', q, 1)}
                aria-current={domain === 'tcg' ? 'page' : undefined}
                preserveScroll
            >
                TCG
            </Link>
            <Link
                href={cardsHref(direction, 'pocket', q, 1)}
                aria-current={domain === 'pocket' ? 'page' : undefined}
                preserveScroll
            >
                Pocket
            </Link>
        </nav>
    );
}

function Pager({
    direction,
    listing,
    q,
    domain,
}: {
    direction: VisualDirection;
    listing: CardListing;
    q: string;
    domain: string;
}) {
    return (
        <nav className={`vd-pager vd-pager-${direction}`} aria-label="Paginação do catálogo">
            {listing.hasPrevious ? (
                <Link href={cardsHref(direction, domain, q, listing.page - 1)} className="vd-pager-link">
                    ← Anterior
                </Link>
            ) : (
                <span className="vd-pager-link is-disabled">← Anterior</span>
            )}
            <span className="vd-pager-count">
                Página {listing.page}
                {listing.totalPages ? ` de ${listing.totalPages}` : ''}
            </span>
            {listing.hasNext ? (
                <Link href={cardsHref(direction, domain, q, listing.page + 1)} className="vd-pager-link">
                    Próxima →
                </Link>
            ) : (
                <span className="vd-pager-link is-disabled">Próxima →</span>
            )}
        </nav>
    );
}

function LegalStrip({ direction }: { direction: VisualDirection }) {
    return (
        <footer className={`vd-legal-strip vd-legal-strip-${direction}`}>
            <p>{FAN_NOTICE}</p>
            <nav aria-label="Links legais">
                {LEGAL_LINKS.map((item) => (
                    <Link key={item.href} href={item.href}>
                        {item.label}
                    </Link>
                ))}
            </nav>
        </footer>
    );
}

function CardsListingProps({ direction, listing, q }: { direction: VisualDirection; listing: CardListing; q: string }) {
    const [value, setValue] = useState(q);
    const domain = listing.domain === 'pocket' ? 'pocket' : 'tcg';
    const releaseDate = formatDate(listing.setReleaseDate);

    function submit(event: FormEvent) {
        event.preventDefault();
        const params: Record<string, string> = { direction };

        if (value.trim()) {
            params.q = value.trim();
        }

        if (domain === 'pocket') {
            params.domain = 'pocket';
        }

        router.get('/cartas', params, { preserveScroll: true });
    }

    const searchForm = (cls: string) => (
        <form onSubmit={submit} className={cls}>
            <label htmlFor="vd-cards-search" className="sr-only">
                Buscar carta
            </label>
            <input
                id="vd-cards-search"
                value={value}
                onChange={(event) => setValue(event.target.value)}
                placeholder="Buscar carta (ex.: charizard)"
            />
            <button type="submit">Buscar</button>
        </form>
    );

    if (direction === 'a') {
        return (
            <div className="va-content">
                <header className="va-content-head">
                    <MenuButton direction={direction} />
                    <div className="va-content-title">
                        <h1>Cartas & preços</h1>
                        <p className="va-kicker">catálogo de cartas</p>
                    </div>
                    <p className="va-content-count">
                        {listing.setName ?? 'Cartas Pokémon'}
                        {releaseDate ? ` · ${releaseDate}` : ''}
                    </p>
                    <DomainSwitch direction={direction} domain={domain} q={q} />
                    {searchForm('va-search')}
                </header>

                <p className="va-catalog-meta">
                    {listing.query
                        ? `${listing.items.length} resultados nesta página`
                        : `${listing.total ?? listing.items.length} cartas nesta coleção`}
                    {domain === 'pocket' ? ' · Pokémon TCG Pocket' : ' · preços de referência em USD e EUR'}
                </p>

                <div className="va-card-grid">
                    {listing.items.map((card) => (
                        <Link
                            key={card.id}
                            href={withDirection(`/cartas/${encodeURIComponent(card.id)}`, direction)}
                            className="va-card"
                        >
                            <span className="va-card-pocket">
                                {card.image ? (
                                    <img src={card.image} alt={card.name} loading="lazy" />
                                ) : (
                                    <span className="va-card-noimg">sem imagem</span>
                                )}
                                {card.rarity ? <span className="va-card-stamp">{card.rarity}</span> : null}
                            </span>
                            <span className="va-card-body">
                                <span className="va-card-set">{card.setName}</span>
                                <span className="va-card-name">{card.name}</span>
                                <Prices card={card} />
                            </span>
                        </Link>
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="vd-empty-note">Nenhuma carta encontrada. Tente o nome em inglês.</p>
                ) : null}

                <Pager direction={direction} listing={listing} q={q} domain={domain} />
                <LegalStrip direction={direction} />
            </div>
        );
    }

    if (direction === 'b') {
        return (
            <div className="vb-content">
                <header className="vb-content-head">
                    <MenuButton direction={direction} />
                    <div className="vb-content-title">
                        <h1>Cartas</h1>
                        <p className="vb-pixel vb-muted">catálogo</p>
                    </div>
                    <p className="vb-content-count vb-pixel">{listing.total ?? listing.items.length} itens</p>
                    <DomainSwitch direction={direction} domain={domain} q={q} />
                    {searchForm('vb-search')}
                </header>

                <p className="vb-catalog-meta vb-pixel">
                    {listing.setName ?? 'Cartas Pokémon'}
                    {releaseDate ? ` · ${releaseDate}` : ''}
                </p>

                <div className="vb-card-grid">
                    {listing.items.map((card) => (
                        <Link
                            key={card.id}
                            href={withDirection(`/cartas/${encodeURIComponent(card.id)}`, direction)}
                            className="vb-card"
                        >
                            <span className="vb-card-frame">
                                {card.image ? (
                                    <img src={card.image} alt={card.name} loading="lazy" />
                                ) : (
                                    <span className="vb-card-noimg vb-pixel">sem imagem</span>
                                )}
                            </span>
                            <span className="vb-card-body">
                                <span className="vb-card-name">{card.name}</span>
                                <span className="vb-pixel vb-card-set">{card.setName}</span>
                                <Prices card={card} compact />
                            </span>
                        </Link>
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="vd-empty-note">Nenhum registro. Tente o nome em inglês.</p>
                ) : null}

                <Pager direction={direction} listing={listing} q={q} domain={domain} />
                <LegalStrip direction={direction} />
            </div>
        );
    }

    const featured = listing.items.slice(0, 3);
    const rest = listing.items.slice(3);

    return (
        <div className="vc-content">
            <header className="vc-content-head">
                <div className="vc-content-title-row">
                    <MenuButton direction={direction} />
                    <h1>Cartas</h1>
                    <p className="vc-content-count">
                        {listing.setName ?? 'Cartas Pokémon'}
                        {releaseDate ? ` · ${releaseDate}` : ''}
                    </p>
                </div>
                <div className="vc-content-tools">
                    <DomainSwitch direction={direction} domain={domain} q={q} />
                    {searchForm('vc-search')}
                </div>
            </header>

            {featured.length > 0 ? (
                <section className="vc-featured" aria-label="Cartas em destaque da coleção">
                    {featured.map((card, index) => (
                        <Link
                            key={card.id}
                            href={withDirection(`/cartas/${encodeURIComponent(card.id)}`, direction)}
                            className={`vc-featured-card ${index === 0 ? 'is-lead' : ''}`}
                        >
                            <span className="vc-featured-frame">
                                {card.image ? (
                                    <img src={card.image} alt={card.name} loading="lazy" />
                                ) : (
                                    <span className="vc-card-noimg">sem imagem</span>
                                )}
                            </span>
                            <span className="vc-featured-caption">
                                <span className="vc-featured-name">{card.name}</span>
                                <span className="vc-featured-meta">
                                    {card.rarity ?? 'Carta'}
                                    {card.hp ? ` · ${card.hp} HP` : ''}
                                </span>
                                <Prices card={card} compact />
                            </span>
                        </Link>
                    ))}
                </section>
            ) : null}

            {rest.length > 0 ? (
                <section className="vc-index-list" aria-label="Mais cartas da coleção">
                    <p className="vc-index-label">No catálogo</p>
                    {rest.map((card) => (
                        <Link
                            key={card.id}
                            href={withDirection(`/cartas/${encodeURIComponent(card.id)}`, direction)}
                            className="vc-index-row"
                        >
                            <span className="vc-index-thumb">
                                {card.image ? <img src={card.image} alt="" loading="lazy" /> : null}
                            </span>
                            <span className="vc-index-name">{card.name}</span>
                            <span className="vc-index-set">{card.setName}</span>
                            <Prices card={card} compact />
                        </Link>
                    ))}
                </section>
            ) : null}

            {listing.items.length === 0 ? (
                <p className="vd-empty-note">Nenhuma carta encontrada. Tente o nome em inglês.</p>
            ) : null}

            <Pager direction={direction} listing={listing} q={q} domain={domain} />
            <LegalStrip direction={direction} />
        </div>
    );
}

export default function DirectionCards({
    direction,
    listing,
    q,
    chat = null,
    authenticated = false,
}: {
    direction: VisualDirection;
    listing: CardListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    return (
        <DirectionFrame direction={direction} active="/cartas" chat={chat} authenticated={authenticated}>
            <CardsListingProps direction={direction} listing={listing} q={q} />
        </DirectionFrame>
    );
}
