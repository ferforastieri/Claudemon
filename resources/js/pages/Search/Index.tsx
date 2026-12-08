import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import { PokedexPage } from '../../components/pokedex/PokedexChrome';
import PokedexSprite from '../../components/pokedex/PokedexSprite';
import { titleCase } from '../../lib/pokemon';

interface Item {
    title: string;
    subtitle: string;
    url: string;
    image: string | null;
    pokemonId: number | null;
}

interface Results {
    pokemon: Item[];
    cards: Item[];
    news: Item[];
    competitive: Item[];
}

const SUGGESTIONS = ['pikachu', 'charizard', 'notícias', 'kingambit'];

function ResultGroup({ title, items, allHref }: { title: string; items: Item[]; allHref: string }) {
    if (items.length === 0) {
        return null;
    }

    return (
        <section className="dex-panel">
            <div className="dex-panel-head">
                <h2 className="dex-section-title">{title}</h2>
                <Link href={allHref} className="dex-meta dex-link">
                    VER TODOS
                </Link>
            </div>
            <div className="dex-list">
                {items.map((item) => (
                    <Link key={item.url} href={item.url} className="dex-row">
                        <span style={{ display: 'flex', alignItems: 'center', gap: 9, minWidth: 0 }}>
                            <ResultThumb item={item} />
                            <span style={{ minWidth: 0 }}>
                                <span className="dex-row-sub" style={{ display: 'block', fontWeight: 700 }}>
                                    {item.title}
                                </span>
                                <span className="dex-meta" style={{ display: 'block' }}>
                                    {item.subtitle}
                                </span>
                            </span>
                        </span>
                    </Link>
                ))}
            </div>
        </section>
    );
}

function ResultThumb({ item }: { item: Item }) {
    const [failed, setFailed] = useState(false);

    if (item.pokemonId) {
        return (
            <span className="dex-sprite-frame">
                <PokedexSprite id={item.pokemonId} name={item.title} className="dex-sprite dex-sprite-sm" />
            </span>
        );
    }

    if (item.image && !failed) {
        return (
            <img
                src={item.image}
                alt=""
                onError={() => setFailed(true)}
                style={{
                    width: 38,
                    height: 38,
                    objectFit: 'cover',
                    border: '2px solid #3e7365',
                    borderRadius: 7,
                }}
            />
        );
    }

    return <span className="dex-chip">RECORTE</span>;
}

export default function SearchIndex({ query, results }: { query: string; results: Results }) {
    const [value, setValue] = useState(query);
    const total = results.pokemon.length + results.cards.length + results.news.length + results.competitive.length;
    const encoded = encodeURIComponent(query);
    const pokemonResults = results.pokemon.map((item) => ({ ...item, title: titleCase(item.title) }));

    function submit(event: FormEvent) {
        event.preventDefault();
        router.get('/buscar', value.trim() ? { q: value.trim() } : {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/buscar">
            <PokedexPage title="BUSCA" kicker="ÍNDICE DO ARQUIVO · TODAS AS FONTES" meta="GLOBAL">
                <div className="dex-panel">
                    <form onSubmit={submit} className="dex-search" style={{ marginTop: 0 }}>
                        <label htmlFor="dex-search-page">BUSCAR NO SITE</label>
                        <div className="dex-search-box">
                            <input
                                id="dex-search-page"
                                value={value}
                                onChange={(event) => setValue(event.target.value)}
                                placeholder="pikachu, charizard, notícias, kingambit…"
                            />
                            <button type="submit">BUSCAR</button>
                        </div>
                    </form>

                    <div className="dex-inline" style={{ marginTop: 8 }}>
                        <span className="dex-meta">
                            {query ? `${total} RESULTADOS NESTA PÁGINA` : 'DIGITE UM TERMO PARA COMEÇAR'}
                        </span>
                        {query ? <span className="dex-chip">“{query}”</span> : null}
                    </div>

                    {!query ? (
                        <div style={{ marginTop: 10 }}>
                            <p className="dex-meta">SUGESTÕES DE BUSCA</p>
                            <div className="dex-inline" style={{ marginTop: 5 }}>
                                {SUGGESTIONS.map((suggestion) => (
                                    <Link
                                        key={suggestion}
                                        href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                        className="dex-btn"
                                    >
                                        {suggestion}
                                    </Link>
                                ))}
                            </div>
                        </div>
                    ) : null}
                </div>

                {query && total === 0 ? (
                    <div className="dex-empty-box" style={{ marginTop: 14 }}>
                        <p className="dex-empty-box-title">NENHUM RESULTADO</p>
                        <p>Tente outro nome ou uma das sugestões abaixo.</p>
                        <div className="dex-inline" style={{ marginTop: 8 }}>
                            {SUGGESTIONS.map((suggestion) => (
                                <Link
                                    key={suggestion}
                                    href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                    className="dex-btn"
                                >
                                    {suggestion}
                                </Link>
                            ))}
                        </div>
                    </div>
                ) : null}

                {total > 0 ? (
                    <div className="dex-grid dex-grid-2" style={{ marginTop: 14 }}>
                        <ResultGroup title="POKÉMON" items={pokemonResults} allHref={`/pokedex?q=${encoded}`} />
                        <ResultGroup title="CARTAS" items={results.cards} allHref={`/cartas?q=${encoded}`} />
                        <ResultGroup title="NOTÍCIAS" items={results.news} allHref="/noticias" />
                        <ResultGroup title="COMPETITIVO" items={results.competitive} allHref="/competitivo" />
                    </div>
                ) : null}
            </PokedexPage>
        </AppLayout>
    );
}
