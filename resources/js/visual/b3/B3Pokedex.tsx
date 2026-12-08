import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { withB3Direction, type B3Variation } from '../../lib/direction';
import { titleCase } from '../../lib/pokemon';
import type { PokemonListing } from '../../types/pokemon';
import type { VisualChat } from '../DirectionSidebar';
import PreviewSprite from '../PreviewSprite';
import { B3LegalStrip, B3PageHead, B3Types } from './B3Chrome';
import B3Frame, { useB3Frame } from './B3Frame';
import { ArrowLeftIcon, ArrowRightIcon, ChevronIcon, SearchIcon } from './B3Icons';

function dexHref(q: string, page: number, variation: B3Variation): string {
    const params = new URLSearchParams({ direction: 'b3', variation });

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

function PokedexContent({ listing, q }: { listing: PokemonListing; q: string }) {
    const { variation } = useB3Frame();
    const [value, setValue] = useState(q);
    const [selectedId, setSelectedId] = useState<number | null>(listing.items[0]?.id ?? null);
    const selected = listing.items.find((pokemon) => pokemon.id === selectedId) ?? listing.items[0] ?? null;

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get(
            '/pokedex',
            value.trim() ? { direction: 'b3', variation, q: value.trim() } : { direction: 'b3', variation },
            {
                preserveScroll: true,
            },
        );
    }

    return (
        <div className="b3-content-scroll">
            <div className="b3-dex">
                <B3PageHead
                    title="POKéDEX"
                    kicker="ARQUIVO DE ESPÉCIMES · HOENN"
                    meta={`${listing.total} ${listing.total === 1 ? 'REGISTRO' : 'REGISTROS'}`}
                >
                    <form onSubmit={submit} className="b3-search">
                        <label htmlFor="b3-dex-search">BUSCAR</label>
                        <div className="b3-search-box">
                            <SearchIcon aria-hidden />
                            <input
                                id="b3-dex-search"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="nome em inglês (ex.: torchic)"
                            />
                            <button type="submit">BUSCAR</button>
                        </div>
                    </form>
                </B3PageHead>

                <div className="b3-dex-layout">
                    <aside className="b3-dex-stats" aria-label="Resumo do arquivo">
                        <div className="b3-ball" aria-hidden>
                            <span className="b3-ball-top" />
                            <span className="b3-ball-band" />
                            <span className="b3-ball-center" />
                        </div>
                        <div className="b3-dex-stat">
                            <span>TOTAL</span>
                            <strong>{listing.total}</strong>
                        </div>
                        <div className="b3-dex-stat">
                            <span>PÁGINA</span>
                            <strong>
                                {listing.page}/{listing.totalPages || 1}
                            </strong>
                        </div>
                        <p className="b3-dex-stat-note">ORDEM NACIONAL</p>
                    </aside>

                    <section className="b3-specimen-card" aria-label="Prévia do espécime selecionado">
                        {selected ? (
                            <>
                                <p className="b3-specimen-card-no">{dexNo(selected.id)}</p>
                                <div className="b3-specimen-card-sprite">
                                    <PreviewSprite
                                        id={selected.id}
                                        name={selected.name}
                                        className="b3-dex-sprite b3-dex-sprite-large"
                                    />
                                </div>
                                <p className="b3-specimen-card-name">{titleCase(selected.name)}</p>
                                <B3Types types={selected.types} />
                                <Link
                                    href={withB3Direction(`/pokedex/${selected.name}`, variation)}
                                    className="b3-action-button"
                                >
                                    ABRIR FICHA
                                    <ArrowRightIcon />
                                </Link>
                            </>
                        ) : (
                            <p className="b3-specimen-card-empty">Nenhum espécime nesta página.</p>
                        )}
                    </section>

                    <section className="b3-dex-list-panel" aria-label="Lista da Pokédex">
                        <div className="b3-dex-list-head" aria-hidden>
                            <span>Nº</span>
                            <span>ESPÉCIME</span>
                            <span>TIPO</span>
                        </div>

                        <ol className="b3-dex-list">
                            {listing.items.map((pokemon) => {
                                const isSelected = selected?.id === pokemon.id;

                                return (
                                    <li key={pokemon.id}>
                                        <Link
                                            href={withB3Direction(`/pokedex/${pokemon.name}`, variation)}
                                            className={`b3-dex-row ${isSelected ? 'is-selected' : ''}`}
                                            onMouseEnter={() => setSelectedId(pokemon.id)}
                                            onFocus={() => setSelectedId(pokemon.id)}
                                        >
                                            <span className="b3-dex-cursor" aria-hidden>
                                                <ChevronIcon />
                                            </span>
                                            <span className="b3-dex-no">{dexNo(pokemon.id)}</span>
                                            <span className="b3-dex-row-sprite">
                                                <PreviewSprite
                                                    id={pokemon.id}
                                                    name={pokemon.name}
                                                    className="b3-dex-sprite"
                                                />
                                            </span>
                                            <span className="b3-dex-name">{titleCase(pokemon.name)}</span>
                                            <B3Types types={pokemon.types} className="b3-dex-row-types" />
                                        </Link>
                                    </li>
                                );
                            })}
                        </ol>

                        {listing.items.length === 0 ? (
                            <p className="b3-dex-empty">
                                Nenhum registro encontrado. Tente o nome em inglês, como na PokéAPI.
                            </p>
                        ) : null}

                        <nav className="b3-pager" aria-label="Paginação da Pokédex">
                            {listing.hasPrevious ? (
                                <Link
                                    href={dexHref(q, listing.page - 1, variation)}
                                    className="b3-action-button b3-action-small"
                                >
                                    <ArrowLeftIcon />
                                    ANTERIOR
                                </Link>
                            ) : (
                                <span className="b3-action-button b3-action-small is-disabled">
                                    <ArrowLeftIcon />
                                    ANTERIOR
                                </span>
                            )}
                            <span className="b3-pager-count">
                                PÁGINA {listing.page} DE {listing.totalPages || 1}
                            </span>
                            {listing.hasNext ? (
                                <Link
                                    href={dexHref(q, listing.page + 1, variation)}
                                    className="b3-action-button b3-action-small"
                                >
                                    PRÓXIMA
                                    <ArrowRightIcon />
                                </Link>
                            ) : (
                                <span className="b3-action-button b3-action-small is-disabled">
                                    PRÓXIMA
                                    <ArrowRightIcon />
                                </span>
                            )}
                        </nav>
                    </section>
                </div>

                <p className="b3-dex-note">
                    A busca usa o nome em inglês, como na PokéAPI. Selecione uma linha para prévia e abra a ficha
                    completa.
                </p>

                <B3LegalStrip />
            </div>
        </div>
    );
}

export default function B3Pokedex({
    listing,
    q,
    chat = null,
    authenticated = false,
}: {
    listing: PokemonListing;
    q: string;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    return (
        <B3Frame active="/pokedex" chat={chat} authenticated={authenticated}>
            <PokedexContent listing={listing} q={q} />
        </B3Frame>
    );
}
