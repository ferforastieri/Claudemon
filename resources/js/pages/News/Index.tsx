import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import { PokedexPage } from '../../components/pokedex/PokedexChrome';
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

        if (source) params.source = source;
        if (from) params.from = from;
        if (to) params.to = to;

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
            <PokedexPage
                title="NOTÍCIAS"
                kicker="ARQUIVO DE RECORTES · CURADORIA"
                meta={`${listing.total} ${listing.total === 1 ? 'NOTÍCIA' : 'NOTÍCIAS'}`}
            >
                <div className="dex-grid dex-grid-sidebar-left">
                    <aside className="dex-panel" style={{ alignSelf: 'start' }}>
                        <h2 className="dex-section-title">FILTRAR ARQUIVO</h2>
                        <form onSubmit={submit} className="dex-stack" style={{ marginTop: 8 }}>
                            <label className="dex-field">
                                <span>FONTE</span>
                                <select
                                    value={source}
                                    onChange={(event) => setSource(event.target.value)}
                                    className="dex-select"
                                >
                                    <option value="">Todas as fontes</option>
                                    {sources.map((item) => (
                                        <option key={item.id} value={item.slug}>
                                            {item.name}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label className="dex-field">
                                <span>DE</span>
                                <input
                                    type="date"
                                    value={from}
                                    onChange={(event) => setFrom(event.target.value)}
                                    className="dex-input"
                                />
                            </label>
                            <label className="dex-field">
                                <span>ATÉ</span>
                                <input
                                    type="date"
                                    value={to}
                                    onChange={(event) => setTo(event.target.value)}
                                    className="dex-input"
                                />
                            </label>
                            <div className="dex-inline">
                                <button type="submit" className="dex-btn dex-btn-a">
                                    <span className="dex-face">A</span>
                                    FILTRAR
                                </button>
                                {source || from || to ? (
                                    <button type="button" onClick={clear} className="dex-btn">
                                        <span className="dex-face dex-face-b">B</span>
                                        LIMPAR
                                    </button>
                                ) : null}
                            </div>
                        </form>
                    </aside>

                    <section className="dex-panel" aria-label="Notícias publicadas">
                        <div className="dex-panel-head">
                            <h2 className="dex-section-title">RECORTES PUBLICADOS</h2>
                            <span className="dex-meta">
                                PÁGINA {listing.page}
                                {listing.totalPages ? ` DE ${listing.totalPages}` : ''}
                            </span>
                        </div>

                        {listing.items.length > 0 ? (
                            <div className="dex-list" style={{ marginTop: 8 }}>
                                {listing.items.map((article) => (
                                    <Link
                                        key={article.id}
                                        href={`/noticias/${encodeURIComponent(article.slug)}`}
                                        className="dex-row"
                                    >
                                        <span style={{ minWidth: 0 }}>
                                            <span className="dex-meta">
                                                {article.sourceName} · {formatDate(article.publishedAt)}
                                            </span>
                                            <span className="dex-row-title" style={{ display: 'block', marginTop: 3 }}>
                                                {article.title}
                                            </span>
                                            {plainText(article.summary) ? (
                                                <span className="dex-row-sub" style={{ display: 'block' }}>
                                                    {plainText(article.summary)}
                                                </span>
                                            ) : null}
                                        </span>
                                        {article.imageUrl ? (
                                            <img
                                                src={article.imageUrl}
                                                alt=""
                                                loading="lazy"
                                                style={{
                                                    width: 96,
                                                    height: 66,
                                                    objectFit: 'cover',
                                                    border: '2px solid #3e7365',
                                                    borderRadius: 8,
                                                }}
                                            />
                                        ) : (
                                            <span className="dex-chip">RECORTE</span>
                                        )}
                                    </Link>
                                ))}
                            </div>
                        ) : (
                            <div className="dex-empty-box" style={{ marginTop: 8 }}>
                                <p className="dex-empty-box-title">NENHUM RECORTE ENCONTRADO</p>
                                <p>Ajuste os filtros ou volte mais tarde. Só aparecem matérias aprovadas.</p>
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
            </PokedexPage>
        </AppLayout>
    );
}
