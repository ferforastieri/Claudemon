import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import Pagination from '../../components/Pagination';
import { formatDate } from '../../lib/pokemon';

interface Article {
    id: number;
    title: string;
    slug: string;
    summary: string | null;
    imageUrl: string | null;
    sourceName: string;
    sourceSlug: string;
    publishedAt: string;
}

interface Source {
    id: number;
    name: string;
    slug: string;
}

interface Listing {
    items: Article[];
    page: number;
    perPage: number;
    total: number;
    totalPages: number;
    hasPrevious: boolean;
    hasNext: boolean;
}

interface Filters {
    source: string;
    from: string;
    to: string;
}

export default function NewsIndex({
    listing,
    sources,
    filters,
}: {
    listing: Listing;
    sources: Source[];
    filters: Filters;
}) {
    const [source, setSource] = useState(filters.source);
    const [from, setFrom] = useState(filters.from);
    const [to, setTo] = useState(filters.to);

    function submit(event: FormEvent) {
        event.preventDefault();

        const params: Record<string, string> = {};

        if (source) {
            params.source = source;
        }

        if (from) {
            params.from = from;
        }

        if (to) {
            params.to = to;
        }

        router.get('/noticias', params, { preserveScroll: true });
    }

    function clear() {
        setSource('');
        setFrom('');
        setTo('');
        router.get('/noticias', {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/noticias">
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-end justify-between gap-6">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Notícias</p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            Fontes, datas e curadoria
                        </h1>
                        <p className="mt-2 text-sm text-slate-400">
                            {listing.total} {listing.total === 1 ? 'notícia publicada' : 'notícias publicadas'} · página{' '}
                            {listing.page}
                            {listing.totalPages ? ` de ${listing.totalPages}` : ''}
                        </p>
                    </div>

                    <form onSubmit={submit} className="grid w-full max-w-2xl gap-2 sm:grid-cols-[1fr_auto_auto_auto]">
                        <label className="block">
                            <span className="sr-only">Fonte</span>
                            <select
                                value={source}
                                onChange={(event) => setSource(event.target.value)}
                                className="w-full rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                            >
                                <option value="">Todas as fontes</option>
                                {sources.map((item) => (
                                    <option key={item.id} value={item.slug}>
                                        {item.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="sr-only">De</span>
                            <input
                                type="date"
                                value={from}
                                onChange={(event) => setFrom(event.target.value)}
                                className="w-full rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                            />
                        </label>
                        <label className="block">
                            <span className="sr-only">Até</span>
                            <input
                                type="date"
                                value={to}
                                onChange={(event) => setTo(event.target.value)}
                                className="w-full rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                            />
                        </label>
                        <button
                            type="submit"
                            className="rounded-full bg-emerald-400 px-5 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300"
                        >
                            Filtrar
                        </button>
                    </form>
                </div>

                {source || from || to ? (
                    <div className="mt-4 flex flex-wrap items-center gap-3 text-sm text-slate-400">
                        <span>Filtros ativos</span>
                        <button type="button" onClick={clear} className="text-emerald-300 hover:text-emerald-200">
                            limpar
                        </button>
                    </div>
                ) : null}

                {listing.items.length > 0 ? (
                    <div className="mt-8 grid gap-5 md:grid-cols-2 lg:grid-cols-3">
                        {listing.items.map((article) => (
                            <Link
                                key={article.id}
                                href={`/noticias/${encodeURIComponent(article.slug)}`}
                                className="group flex flex-col overflow-hidden rounded-3xl border border-white/10 bg-white/[0.03] transition hover:-translate-y-1 hover:border-emerald-300/30"
                            >
                                {article.imageUrl ? (
                                    <img
                                        src={article.imageUrl}
                                        alt=""
                                        loading="lazy"
                                        className="h-48 w-full object-cover"
                                    />
                                ) : (
                                    <div className="grid h-48 place-items-center bg-emerald-400/[0.04] text-4xl text-emerald-300/30">
                                        ✦
                                    </div>
                                )}
                                <div className="flex flex-1 flex-col p-5">
                                    <div className="flex items-center gap-2 text-xs text-slate-500">
                                        <span className="text-emerald-300">{article.sourceName}</span>
                                        <span>· {formatDate(article.publishedAt)}</span>
                                    </div>
                                    <h2 className="mt-2 text-lg font-semibold leading-snug text-white group-hover:text-emerald-100">
                                        {article.title}
                                    </h2>
                                    {article.summary ? (
                                        <p className="mt-2 line-clamp-3 text-sm leading-relaxed text-slate-400">
                                            {article.summary}
                                        </p>
                                    ) : null}
                                </div>
                            </Link>
                        ))}
                    </div>
                ) : (
                    <div className="mt-10 rounded-3xl border border-white/10 bg-white/[0.02] p-10 text-center">
                        <p className="text-lg font-semibold text-white">Nenhuma notícia publicada encontrada</p>
                        <p className="mx-auto mt-2 max-w-md text-sm text-slate-400">
                            Ajuste os filtros ou volte mais tarde. Só aparecem aqui matérias aprovadas pela curadoria.
                        </p>
                    </div>
                )}

                <Pagination
                    basePath="/noticias"
                    page={listing.page}
                    hasPrevious={listing.hasPrevious}
                    hasNext={listing.hasNext}
                    params={{ source: filters.source, from: filters.from, to: filters.to }}
                />
            </main>
        </AppLayout>
    );
}
