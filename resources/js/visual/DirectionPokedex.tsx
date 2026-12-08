import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import type { VisualDirection } from '../lib/direction';
import { withDirection } from '../lib/direction';
import { pokemonNumber, titleCase, typeLabel, typeStyle } from '../lib/pokemon';
import type { PokemonListing } from '../types/pokemon';
import DirectionFrame, { useDirectionFrame } from './DirectionFrame';
import PreviewSprite from './PreviewSprite';
import type { VisualChat } from './DirectionSidebar';
import { FAN_NOTICE, LEGAL_LINKS } from './DirectionSidebar';

function pokedexHref(direction: VisualDirection, q: string, page: number): string {
    const params = new URLSearchParams({ direction });

    if (q) {
        params.set('q', q);
    }

    if (page > 1) {
        params.set('page', String(page));
    }

    return `/pokedex?${params.toString()}`;
}

function TypeWords({ types }: { types: string[] }) {
    return (
        <span className="vd-type-words">
            {types.map((type) => (
                <span key={type} className="vd-type-word">
                    <span className={`vd-type-dot ${typeStyle(type)}`} aria-hidden />
                    {typeLabel(type)}
                </span>
            ))}
        </span>
    );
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
            {direction === 'a' ? 'Índice' : direction === 'b' ? 'Menu' : 'Menu'}
        </button>
    );
}

function Pager({ direction, listing, q }: { direction: VisualDirection; listing: PokemonListing; q: string }) {
    return (
        <nav className={`vd-pager vd-pager-${direction}`} aria-label="Paginação da Pokédex">
            {listing.hasPrevious ? (
                <Link href={pokedexHref(direction, q, listing.page - 1)} className="vd-pager-link">
                    ← {direction === 'b' ? 'ANTERIOR' : 'Anterior'}
                </Link>
            ) : (
                <span className="vd-pager-link is-disabled">← {direction === 'b' ? 'ANTERIOR' : 'Anterior'}</span>
            )}
            <span className="vd-pager-count">
                {direction === 'b'
                    ? `PÁG ${listing.page}/${listing.totalPages}`
                    : `Página ${listing.page} de ${listing.totalPages}`}
            </span>
            {listing.hasNext ? (
                <Link href={pokedexHref(direction, q, listing.page + 1)} className="vd-pager-link">
                    {direction === 'b' ? 'PRÓXIMA' : 'Próxima'} →
                </Link>
            ) : (
                <span className="vd-pager-link is-disabled">{direction === 'b' ? 'PRÓXIMA' : 'Próxima'} →</span>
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

function PokedexListingProps({
    direction,
    listing,
    q,
}: {
    direction: VisualDirection;
    listing: PokemonListing;
    q: string;
}) {
    const [value, setValue] = useState(q);

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/pokedex', value.trim() ? { direction, q: value.trim() } : { direction }, { preserveScroll: true });
    }

    if (direction === 'a') {
        return (
            <div className="va-content">
                <header className="va-content-head">
                    <MenuButton direction={direction} />
                    <div className="va-content-title">
                        <h1>Pokédex</h1>
                        <p className="va-kicker">índice de espécimes</p>
                    </div>
                    <p className="va-content-count">
                        {listing.total} {listing.total === 1 ? 'ficha catalogada' : 'fichas catalogadas'}
                    </p>
                    <form onSubmit={submit} className="va-search">
                        <label htmlFor="vd-dex-search" className="sr-only">
                            Buscar espécime
                        </label>
                        <input
                            id="vd-dex-search"
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            placeholder="nome do espécime (em inglês)"
                        />
                        <button type="submit">Buscar</button>
                    </form>
                </header>

                <div className="va-dex-grid">
                    {listing.items.map((pokemon) => (
                        <Link
                            key={pokemon.id}
                            href={withDirection(`/pokedex/${pokemon.name}`, direction)}
                            className="va-dex-item"
                        >
                            <span className="va-dex-sprite">
                                <PreviewSprite id={pokemon.id} name={pokemon.name} />
                            </span>
                            <span className="va-dex-body">
                                <span className="va-dex-no">{pokemonNumber(pokemon.id)}</span>
                                <span className="va-dex-name">{titleCase(pokemon.name)}</span>
                                <TypeWords types={pokemon.types} />
                            </span>
                            <span className="va-dex-open" aria-hidden>
                                abrir ficha
                            </span>
                        </Link>
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="vd-empty-note">
                        Nenhum espécime encontrado. Tente o nome em inglês, como na PokéAPI.
                    </p>
                ) : null}

                <Pager direction={direction} listing={listing} q={q} />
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
                        <h1>Pokédex</h1>
                        <p className="vb-pixel vb-muted">lista de espécimes</p>
                    </div>
                    <p className="vb-content-count vb-pixel">{listing.total} registros</p>
                    <form onSubmit={submit} className="vb-search">
                        <label htmlFor="vd-dex-search" className="vb-pixel">
                            Buscar
                        </label>
                        <input
                            id="vd-dex-search"
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            placeholder="nome em inglês"
                        />
                        <button type="submit">Ir</button>
                    </form>
                </header>

                <div className="vb-dex-grid">
                    {listing.items.map((pokemon) => (
                        <Link
                            key={pokemon.id}
                            href={withDirection(`/pokedex/${pokemon.name}`, direction)}
                            className="vb-dex-item"
                        >
                            <span className="vb-dex-sprite">
                                <PreviewSprite id={pokemon.id} name={pokemon.name} />
                            </span>
                            <span className="vb-dex-no vb-pixel">{pokemonNumber(pokemon.id)}</span>
                            <span className="vb-dex-name">{titleCase(pokemon.name)}</span>
                            <TypeWords types={pokemon.types} />
                        </Link>
                    ))}
                </div>

                {listing.items.length === 0 ? (
                    <p className="vd-empty-note">Nenhum registro. Tente o nome em inglês, como na PokéAPI.</p>
                ) : null}

                <Pager direction={direction} listing={listing} q={q} />
                <LegalStrip direction={direction} />
            </div>
        );
    }

    return (
        <div className="vc-content">
            <header className="vc-content-head">
                <div className="vc-content-title-row">
                    <MenuButton direction={direction} />
                    <h1>Pokédex</h1>
                    <p className="vc-content-count">{listing.total} espécimes catalogados</p>
                </div>
                <form onSubmit={submit} className="vc-search">
                    <label htmlFor="vd-dex-search" className="sr-only">
                        Buscar espécime
                    </label>
                    <input
                        id="vd-dex-search"
                        value={value}
                        onChange={(event) => setValue(event.target.value)}
                        placeholder="Buscar por nome em inglês"
                    />
                    <button type="submit">Buscar</button>
                </form>
            </header>

            <div className="vc-dex-grid">
                {listing.items.map((pokemon) => (
                    <Link
                        key={pokemon.id}
                        href={withDirection(`/pokedex/${pokemon.name}`, direction)}
                        className="vc-dex-item"
                    >
                        <span className="vc-dex-no">{pokemonNumber(pokemon.id)}</span>
                        <PreviewSprite id={pokemon.id} name={pokemon.name} className="vc-dex-sprite" />
                        <span className="vc-dex-body">
                            <span className="vc-dex-name">{titleCase(pokemon.name)}</span>
                            <TypeWords types={pokemon.types} />
                        </span>
                    </Link>
                ))}
            </div>

            {listing.items.length === 0 ? (
                <p className="vd-empty-note">Nenhum espécime encontrado. Tente o nome em inglês, como na PokéAPI.</p>
            ) : null}

            <Pager direction={direction} listing={listing} q={q} />
            <LegalStrip direction={direction} />
        </div>
    );
}

export default function DirectionPokedex({
    direction,
    listing,
    q,
    chat = null,
    authenticated = false,
}: {
    direction: VisualDirection;
    listing: PokemonListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    return (
        <DirectionFrame direction={direction} active="/pokedex" chat={chat} authenticated={authenticated}>
            <PokedexListingProps direction={direction} listing={listing} q={q} />
        </DirectionFrame>
    );
}
