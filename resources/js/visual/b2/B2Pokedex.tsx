import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { withB2Direction } from '../../lib/direction';
import { titleCase } from '../../lib/pokemon';
import type { PokemonListing } from '../../types/pokemon';
import type { VisualChat } from '../DirectionSidebar';
import PreviewSprite from '../PreviewSprite';
import { B2LegalStrip, B2PageHead, B2Types } from './B2Chrome';
import B2Frame from './B2Frame';
import { ArrowLeftIcon, ArrowRightIcon, ChevronIcon, SearchIcon } from './B2Icons';

function dexHref(q: string, page: number): string {
    const params = new URLSearchParams({ direction: 'b2' });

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
    const [value, setValue] = useState(q);
    const [selectedId, setSelectedId] = useState<number | null>(listing.items[0]?.id ?? null);
    const selected = listing.items.find((pokemon) => pokemon.id === selectedId) ?? listing.items[0] ?? null;

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/pokedex', value.trim() ? { direction: 'b2', q: value.trim() } : { direction: 'b2' }, {
            preserveScroll: true,
        });
    }

    return (
        <div className="b2-content-scroll">
            <div className="b2-dex">
                <B2PageHead
                    title="POKéDEX"
                    kicker="ARQUIVO DE ESPÉCIMES · HOENN"
                    meta={`${listing.total} ${listing.total === 1 ? 'REGISTRO' : 'REGISTROS'}`}
                >
                    <form onSubmit={submit} className="b2-search">
                        <label htmlFor="b2-dex-search">BUSCAR</label>
                        <div className="b2-search-box">
                            <SearchIcon aria-hidden />
                            <input
                                id="b2-dex-search"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="nome em inglês (ex.: torchic)"
                            />
                            <button type="submit">BUSCAR</button>
                        </div>
                    </form>
                </B2PageHead>

                <div className="b2-dex-layout">
                    <aside className="b2-dex-stats" aria-label="Resumo do arquivo">
                        <div className="b2-ball" aria-hidden>
                            <span className="b2-ball-top" />
                            <span className="b2-ball-band" />
                            <span className="b2-ball-center" />
                        </div>
                        <div className="b2-dex-stat">
                            <span>TOTAL</span>
                            <strong>{listing.total}</strong>
                        </div>
                        <div className="b2-dex-stat">
                            <span>PÁGINA</span>
                            <strong>
                                {listing.page}/{listing.totalPages || 1}
                            </strong>
                        </div>
                        <p className="b2-dex-stat-note">ORDEM NACIONAL</p>
                    </aside>

                    <section className="b2-specimen-card" aria-label="Prévia do espécime selecionado">
                        {selected ? (
                            <>
                                <p className="b2-specimen-card-no">{dexNo(selected.id)}</p>
                                <div className="b2-specimen-card-sprite">
                                    <PreviewSprite
                                        id={selected.id}
                                        name={selected.name}
                                        className="b2-dex-sprite b2-dex-sprite-large"
                                    />
                                </div>
                                <p className="b2-specimen-card-name">{titleCase(selected.name)}</p>
                                <B2Types types={selected.types} />
                                <Link href={withB2Direction(`/pokedex/${selected.name}`)} className="b2-action-button">
                                    ABRIR FICHA
                                    <ArrowRightIcon />
                                </Link>
                            </>
                        ) : (
                            <p className="b2-specimen-card-empty">Nenhum espécime nesta página.</p>
                        )}
                    </section>

                    <section className="b2-dex-list-panel" aria-label="Lista da Pokédex">
                        <div className="b2-dex-list-head" aria-hidden>
                            <span>Nº</span>
                            <span>ESPÉCIME</span>
                            <span>TIPO</span>
                        </div>

                        <ol className="b2-dex-list">
                            {listing.items.map((pokemon) => {
                                const isSelected = selected?.id === pokemon.id;

                                return (
                                    <li key={pokemon.id}>
                                        <Link
                                            href={withB2Direction(`/pokedex/${pokemon.name}`)}
                                            className={`b2-dex-row ${isSelected ? 'is-selected' : ''}`}
                                            onMouseEnter={() => setSelectedId(pokemon.id)}
                                            onFocus={() => setSelectedId(pokemon.id)}
                                        >
                                            <span className="b2-dex-cursor" aria-hidden>
                                                <ChevronIcon />
                                            </span>
                                            <span className="b2-dex-no">{dexNo(pokemon.id)}</span>
                                            <span className="b2-dex-row-sprite">
                                                <PreviewSprite
                                                    id={pokemon.id}
                                                    name={pokemon.name}
                                                    className="b2-dex-sprite"
                                                />
                                            </span>
                                            <span className="b2-dex-name">{titleCase(pokemon.name)}</span>
                                            <B2Types types={pokemon.types} className="b2-dex-row-types" />
                                        </Link>
                                    </li>
                                );
                            })}
                        </ol>

                        {listing.items.length === 0 ? (
                            <p className="b2-dex-empty">
                                Nenhum registro encontrado. Tente o nome em inglês, como na PokéAPI.
                            </p>
                        ) : null}

                        <nav className="b2-pager" aria-label="Paginação da Pokédex">
                            {listing.hasPrevious ? (
                                <Link href={dexHref(q, listing.page - 1)} className="b2-action-button b2-action-small">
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
                                PÁGINA {listing.page} DE {listing.totalPages || 1}
                            </span>
                            {listing.hasNext ? (
                                <Link href={dexHref(q, listing.page + 1)} className="b2-action-button b2-action-small">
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
                    </section>
                </div>

                <p className="b2-dex-note">
                    A busca usa o nome em inglês, como na PokéAPI. Selecione uma linha para prévia e abra a ficha
                    completa.
                </p>

                <B2LegalStrip />
            </div>
        </div>
    );
}

export default function B2Pokedex({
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
        <B2Frame active="/pokedex" chat={chat} authenticated={authenticated}>
            <PokedexContent listing={listing} q={q} />
        </B2Frame>
    );
}
