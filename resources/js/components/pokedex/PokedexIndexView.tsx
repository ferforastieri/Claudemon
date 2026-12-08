import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { titleCase } from '../../lib/pokemon';
import type { PokemonListing } from '../../types/pokemon';
import PokedexSprite from './PokedexSprite';
import { PokedexLegalStrip, PokedexPageHead, PokedexTypes } from './PokedexChrome';
import { ArrowLeftIcon, ArrowRightIcon, ChevronIcon, SearchIcon } from './PokedexIcons';

function dexHref(q: string, page: number): string {
    const params = new URLSearchParams();

    if (q) {
        params.set('q', q);
    }

    if (page > 1) {
        params.set('page', String(page));
    }

    return `/pokedex?${params.toString()}`;
}

function dexNo(id: number): string {
    return `No.${String(id).padStart(3, '0')}`;
}

export default function PokedexIndexView({ listing, q }: { listing: PokemonListing; q: string }) {
    const [value, setValue] = useState(q);
    const [selectedId, setSelectedId] = useState<number | null>(listing.items[0]?.id ?? null);
    const selected = listing.items.find((pokemon) => pokemon.id === selectedId) ?? listing.items[0] ?? null;

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/pokedex', value.trim() ? { q: value.trim() } : {}, { preserveScroll: true });
    }

    return (
        <div className="dex-content-scroll">
            <div className="dex-dex">
                <PokedexPageHead
                    title="POKéDEX"
                    kicker="ARQUIVO DE ESPÉCIMES · HOENN"
                    meta={`${listing.total} ${listing.total === 1 ? 'REGISTRO' : 'REGISTROS'}`}
                >
                    <form onSubmit={submit} className="dex-search">
                        <label htmlFor="dex-dex-search">BUSCAR</label>
                        <div className="dex-search-box">
                            <SearchIcon aria-hidden />
                            <input
                                id="dex-dex-search"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="nome em inglês (ex.: torchic)"
                            />
                            <button type="submit">BUSCAR</button>
                        </div>
                    </form>
                </PokedexPageHead>

                <div className="dex-dex-layout">
                    <aside className="dex-dex-stats" aria-label="Resumo do arquivo">
                        <div className="dex-ball" aria-hidden>
                            <span className="dex-ball-top" />
                            <span className="dex-ball-band" />
                            <span className="dex-ball-center" />
                        </div>
                        <div className="dex-dex-stat">
                            <span>TOTAL</span>
                            <strong>{listing.total}</strong>
                        </div>
                        <div className="dex-dex-stat">
                            <span>PÁGINA</span>
                            <strong>
                                {listing.page}/{listing.totalPages || 1}
                            </strong>
                        </div>
                        <p className="dex-dex-stat-note">ORDEM NACIONAL</p>
                    </aside>

                    <section className="dex-specimen-card" aria-label="Prévia do espécime selecionado">
                        {selected ? (
                            <>
                                <p className="dex-specimen-card-no">{dexNo(selected.id)}</p>
                                <div className="dex-specimen-card-sprite">
                                    <PokedexSprite
                                        id={selected.id}
                                        name={selected.name}
                                        className="dex-dex-sprite dex-dex-sprite-large"
                                    />
                                </div>
                                <p className="dex-specimen-card-name">{titleCase(selected.name)}</p>
                                <PokedexTypes types={selected.types} />
                                <Link href={`/pokedex/${selected.name}`} className="dex-action-button">
                                    ABRIR FICHA
                                    <ArrowRightIcon />
                                </Link>
                            </>
                        ) : (
                            <p className="dex-specimen-card-empty">Nenhum espécime nesta página.</p>
                        )}
                    </section>

                    <section className="dex-dex-list-panel" aria-label="Lista da Pokédex">
                        <div className="dex-dex-list-head" aria-hidden>
                            <span>Nº</span>
                            <span>ESPÉCIME</span>
                            <span>TIPO</span>
                        </div>

                        <ol className="dex-dex-list">
                            {listing.items.map((pokemon) => {
                                const isSelected = selected?.id === pokemon.id;

                                return (
                                    <li key={pokemon.id}>
                                        <Link
                                            href={`/pokedex/${pokemon.name}`}
                                            className={`dex-dex-row ${isSelected ? 'is-selected' : ''}`}
                                            onMouseEnter={() => setSelectedId(pokemon.id)}
                                            onFocus={() => setSelectedId(pokemon.id)}
                                        >
                                            <span className="dex-dex-cursor" aria-hidden>
                                                <ChevronIcon />
                                            </span>
                                            <span className="dex-dex-no">{dexNo(pokemon.id)}</span>
                                            <span className="dex-dex-row-sprite">
                                                <PokedexSprite
                                                    id={pokemon.id}
                                                    name={pokemon.name}
                                                    className="dex-dex-sprite"
                                                />
                                            </span>
                                            <span className="dex-dex-name">{titleCase(pokemon.name)}</span>
                                            <PokedexTypes types={pokemon.types} className="dex-dex-row-types" />
                                        </Link>
                                    </li>
                                );
                            })}
                        </ol>

                        {listing.items.length === 0 ? (
                            <p className="dex-dex-empty">
                                Nenhum registro encontrado. Tente o nome em inglês, como na PokéAPI.
                            </p>
                        ) : null}

                        <nav className="dex-pager" aria-label="Paginação da Pokédex">
                            {listing.hasPrevious ? (
                                <Link
                                    href={dexHref(q, listing.page - 1)}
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
                                PÁGINA {listing.page} DE {listing.totalPages || 1}
                            </span>
                            {listing.hasNext ? (
                                <Link
                                    href={dexHref(q, listing.page + 1)}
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
                    </section>
                </div>

                <p className="dex-dex-note">
                    A busca usa o nome em inglês, como na PokéAPI. Selecione uma linha para prévia e abra a ficha
                    completa.
                </p>

                <PokedexLegalStrip />
            </div>
        </div>
    );
}
