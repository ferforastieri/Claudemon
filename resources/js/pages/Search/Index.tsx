import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';
import PokemonSprite from '../../components/PokemonSprite';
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

function Group({ title, items, allHref }: { title: string; items: Item[]; allHref: string }) {
    if (items.length === 0) {
        return null;
    }

    return (
        <section className="border-t-2 border-ink pt-3">
            <div className="flex items-baseline justify-between gap-3">
                <h2 className="font-display text-2xl leading-none">{title}</h2>
                <Link href={allHref} className="link text-xs font-semibold">
                    Ver todos
                </Link>
            </div>
            <div className="mt-1">
                {items.map((item) => (
                    <Link
                        key={item.url}
                        href={item.url}
                        className="grid grid-cols-[2.5rem_minmax(0,1fr)] items-center gap-3 border-b border-rule py-2 hover:bg-torchic-soft/25"
                    >
                        <SearchThumb item={item} />
                        <span className="min-w-0">
                            <span className="block truncate text-sm font-semibold">{item.title}</span>
                            <span className="block truncate text-xs text-ink-soft">{item.subtitle}</span>
                        </span>
                    </Link>
                ))}
            </div>
        </section>
    );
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
        <AppLayout>
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="border-b-2 border-ink pb-5">
                    <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl">Índice remissivo</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Busque por Pokémon, cartas, notícias e dados competitivos. Os resultados são agrupados pela
                        origem do dado.
                    </p>
                    <form onSubmit={submit} className="mt-4 flex min-w-0 max-w-2xl gap-2">
                        <label htmlFor="search-page-input" className="sr-only">
                            Buscar no site
                        </label>
                        <input
                            id="search-page-input"
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            placeholder="pikachu, charizard, notícias, kingambit..."
                            className="field flex-1"
                        />
                        <button type="submit" className="btn btn-primary">
                            Buscar
                        </button>
                    </form>
                </header>

                <div className="mt-5 flex flex-wrap items-baseline justify-between gap-2">
                    <p className="t-label text-[0.6rem]">
                        {query ? `${total} resultados nesta página` : 'Digite um termo para começar'}
                    </p>
                    {query ? <p className="font-display text-2xl">“{query}”</p> : null}
                </div>

                {!query ? (
                    <div className="mt-6 max-w-2xl">
                        <p className="t-label text-[0.58rem]">Sugestões de busca</p>
                        <div className="mt-2 flex flex-wrap gap-2">
                            {SUGGESTIONS.map((suggestion) => (
                                <Link
                                    key={suggestion}
                                    href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                    className="btn px-3 text-xs"
                                >
                                    {suggestion}
                                </Link>
                            ))}
                        </div>
                    </div>
                ) : total === 0 ? (
                    <EmptyState
                        title="Nenhum resultado"
                        description="Tente outro nome ou uma das sugestões abaixo."
                        action={
                            <div className="flex flex-wrap gap-2">
                                {SUGGESTIONS.map((suggestion) => (
                                    <Link
                                        key={suggestion}
                                        href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                        className="btn px-3 text-xs"
                                    >
                                        {suggestion}
                                    </Link>
                                ))}
                            </div>
                        }
                    />
                ) : (
                    <div className="mt-6 grid gap-7 md:grid-cols-2">
                        <Group title="Pokémon" items={pokemonResults} allHref={`/pokedex?q=${encoded}`} />
                        <Group title="Cartas" items={results.cards} allHref={`/cartas?q=${encoded}`} />
                        <Group title="Notícias" items={results.news} allHref="/noticias" />
                        <Group title="Competitivo" items={results.competitive} allHref="/competitivo" />
                    </div>
                )}
            </main>
        </AppLayout>
    );
}

function SearchThumb({ item }: { item: Item }) {
    const [failed, setFailed] = useState(false);

    if (item.pokemonId) {
        return <PokemonSprite id={item.pokemonId} name={item.title} className="h-10 w-10" imageClassName="h-9 w-9" />;
    }

    if (item.image && !failed) {
        return (
            <img
                src={item.image}
                alt=""
                onError={() => setFailed(true)}
                className="h-10 w-10 border border-ink/20 object-cover grayscale-[20%]"
            />
        );
    }

    return (
        <span className="halftone grid h-10 w-10 place-items-center border border-ink/20 bg-paper-deep">
            <span className="font-mono text-[0.45rem] uppercase">recorte</span>
        </span>
    );
}
