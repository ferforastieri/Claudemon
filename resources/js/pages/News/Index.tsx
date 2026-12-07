import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import Pagination from '../../components/Pagination';
import { formatDate, plainText } from '../../lib/pokemon';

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
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="flex flex-wrap items-start justify-between gap-5 border-b-2 border-ink pb-5">
                    <div className="max-w-2xl">
                        <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">
                            Recortes de notícias
                        </h1>
                        <p className="mt-3 text-sm leading-6 text-ink-soft">
                            Matérias aprovadas pela curadoria, com fonte original, data e resumo. Só o que passa pela
                            revisão aparece neste arquivo.
                        </p>
                        <p className="t-label mt-3 text-[0.6rem]">
                            {listing.total} {listing.total === 1 ? 'notícia publicada' : 'notícias publicadas'} · página{' '}
                            {listing.page}
                            {listing.totalPages ? ` de ${listing.totalPages}` : ''}
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <img
                            src="/brand/257-pixel.png"
                            alt=""
                            aria-hidden
                            className="sprite-pixel h-14 w-14 object-contain"
                        />
                        <span className="stamp">arquivo claudemon</span>
                    </div>
                </header>

                <div className="mt-6 grid gap-8 lg:grid-cols-[16rem_minmax(0,1fr)]">
                    <aside className="lg:sticky lg:top-36 lg:self-start">
                        <form onSubmit={submit} className="border border-ink/30 bg-paper-light p-3">
                            <p className="t-label text-[0.58rem]">Filtrar arquivo</p>
                            <label htmlFor="news-source" className="sr-only">
                                Fonte
                            </label>
                            <select
                                id="news-source"
                                value={source}
                                onChange={(event) => setSource(event.target.value)}
                                className="field mt-2 text-sm"
                            >
                                <option value="">Todas as fontes</option>
                                {sources.map((item) => (
                                    <option key={item.id} value={item.slug}>
                                        {item.name}
                                    </option>
                                ))}
                            </select>
                            <label htmlFor="news-from" className="t-label mt-3 block text-[0.55rem]">
                                De
                            </label>
                            <input
                                id="news-from"
                                type="date"
                                value={from}
                                onChange={(event) => setFrom(event.target.value)}
                                className="field mt-1 text-sm"
                            />
                            <label htmlFor="news-to" className="t-label mt-3 block text-[0.55rem]">
                                Até
                            </label>
                            <input
                                id="news-to"
                                type="date"
                                value={to}
                                onChange={(event) => setTo(event.target.value)}
                                className="field mt-1 text-sm"
                            />
                            <div className="mt-3 flex gap-2">
                                <button type="submit" className="btn btn-primary flex-1 px-2 text-xs">
                                    Filtrar
                                </button>
                                {source || from || to ? (
                                    <button type="button" onClick={clear} className="btn px-2 text-xs">
                                        Limpar
                                    </button>
                                ) : null}
                            </div>
                        </form>
                    </aside>

                    <section aria-label="Notícias publicadas">
                        {listing.items.length > 0 ? (
                            <div className="border-t-2 border-ink">
                                {listing.items.map((article) => (
                                    <Link
                                        key={article.id}
                                        href={`/noticias/${encodeURIComponent(article.slug)}`}
                                        className="group grid gap-4 border-b border-rule py-5 transition-colors hover:bg-torchic-soft/25 sm:grid-cols-[9rem_minmax(0,1fr)]"
                                    >
                                        {article.imageUrl ? (
                                            <img
                                                src={article.imageUrl}
                                                alt=""
                                                loading="lazy"
                                                className="h-28 w-full border border-ink/20 object-cover grayscale-[20%] sm:h-24"
                                            />
                                        ) : (
                                            <div className="halftone grid h-24 w-full place-items-center border border-ink/20 bg-paper-deep">
                                                <span className="t-label bg-paper-light px-2 py-1 text-[0.55rem]">
                                                    recorte
                                                </span>
                                            </div>
                                        )}
                                        <div>
                                            <p className="t-label text-[0.56rem]">
                                                {article.sourceName} · {formatDate(article.publishedAt)}
                                            </p>
                                            <h2 className="font-display mt-1 text-2xl leading-[1.05] group-hover:underline group-hover:decoration-combusken group-hover:underline-offset-4 sm:text-3xl">
                                                {article.title}
                                            </h2>
                                            {plainText(article.summary) ? (
                                                <p className="mt-2 line-clamp-2 max-w-3xl text-sm leading-6 text-ink-soft">
                                                    {plainText(article.summary)}
                                                </p>
                                            ) : null}
                                        </div>
                                    </Link>
                                ))}
                            </div>
                        ) : (
                            <div className="border border-dashed border-ink/35 bg-paper-light/60 p-6">
                                <p className="font-display text-3xl">Nenhum recorte encontrado</p>
                                <p className="mt-2 text-sm text-ink-soft">
                                    Ajuste os filtros ou volte mais tarde. Só aparecem aqui matérias aprovadas pela
                                    curadoria.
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
                    </section>
                </div>
            </main>
        </AppLayout>
    );
}
