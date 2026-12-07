import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';

interface Item {
    title: string;
    subtitle: string;
    url: string;
    image: string | null;
}

interface Results {
    pokemon: Item[];
    cards: Item[];
    news: Item[];
    competitive: Item[];
}

const SUGGESTIONS = ['pikachu', 'charizard', 'notícias', 'kingambit'];

function group(title: string, items: Item[], allHref: string) {
    if (items.length === 0) {
        return null;
    }

    return (
        <section className="rounded-3xl border border-white/10 bg-white/[0.02] p-5">
            <div className="flex items-center justify-between gap-3">
                <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">{title}</h2>
                <Link href={allHref} className="text-xs font-semibold text-emerald-300 hover:text-emerald-200">
                    Ver todos
                </Link>
            </div>
            <div className="mt-4 space-y-2">
                {items.map((item) => (
                    <Link
                        key={item.url}
                        href={item.url}
                        className="flex items-center gap-3 rounded-2xl border border-white/10 bg-white/[0.02] px-4 py-3 transition hover:border-emerald-300/30 hover:bg-emerald-400/[0.04]"
                    >
                        {item.image ? (
                            <img src={item.image} alt="" className="h-10 w-10 rounded-xl object-cover" />
                        ) : (
                            <span className="grid h-10 w-10 place-items-center rounded-xl bg-white/5 text-slate-500">
                                ?
                            </span>
                        )}
                        <span className="min-w-0">
                            <span className="block truncate text-sm font-semibold text-white">{item.title}</span>
                            <span className="block truncate text-xs text-slate-400">{item.subtitle}</span>
                        </span>
                    </Link>
                ))}
            </div>
        </section>
    );
}

export default function SearchIndex({ query, results }: { query: string; results: Results }) {
    const total = results.pokemon.length + results.cards.length + results.news.length + results.competitive.length;
    const encoded = encodeURIComponent(query);

    return (
        <AppLayout>
            <main className="mx-auto max-w-5xl px-4 py-12 sm:px-6 lg:px-8">
                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Busca global</p>
                <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                    {query ? `Resultados para “${query}”` : 'O que você procura?'}
                </h1>
                <p className="mt-2 text-sm text-slate-400">
                    {query
                        ? `${total} resultado(s) nesta página, agrupados por domínio.`
                        : 'Busque por Pokémon, cartas, notícias e dados competitivos.'}
                </p>

                {!query ? (
                    <div className="mt-8 rounded-3xl border border-white/10 bg-white/[0.02] p-6">
                        <p className="text-sm text-slate-300">Sugestões</p>
                        <div className="mt-3 flex flex-wrap gap-2">
                            {SUGGESTIONS.map((suggestion) => (
                                <Link
                                    key={suggestion}
                                    href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                    className="rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-300 hover:border-emerald-300/30 hover:text-emerald-200"
                                >
                                    {suggestion}
                                </Link>
                            ))}
                        </div>
                    </div>
                ) : total === 0 ? (
                    <EmptyState
                        title="Nenhum resultado encontrado"
                        description="Tente outro nome ou uma das sugestões abaixo."
                        action={
                            <div className="flex flex-wrap justify-center gap-2">
                                {SUGGESTIONS.map((suggestion) => (
                                    <Link
                                        key={suggestion}
                                        href={`/buscar?q=${encodeURIComponent(suggestion)}`}
                                        className="rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-300 hover:border-emerald-300/30 hover:text-emerald-200"
                                    >
                                        {suggestion}
                                    </Link>
                                ))}
                            </div>
                        }
                    />
                ) : (
                    <div className="mt-8 grid gap-4 md:grid-cols-2">
                        {group('Pokémon', results.pokemon, `/pokedex?q=${encoded}`)}
                        {group('Cartas', results.cards, `/cartas?q=${encoded}`)}
                        {group('Notícias', results.news, '/noticias')}
                        {group('Competitivo', results.competitive, '/competitivo')}
                    </div>
                )}
            </main>
        </AppLayout>
    );
}
