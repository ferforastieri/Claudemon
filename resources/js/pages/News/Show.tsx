import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { PokedexBack, PokedexPage } from '../../components/pokedex/PokedexChrome';
import { formatDate, plainText } from '../../lib/pokemon';

interface Article {
    id: number;
    title: string;
    slug: string;
    url: string;
    summary: string | null;
    content: string | null;
    imageUrl: string | null;
    author: string | null;
    sourceName: string;
    sourceSlug: string;
    sourceUrl: string;
    publishedAt: string;
    related: RelatedArticle[];
}

interface RelatedArticle {
    id: number;
    title: string;
    slug: string;
    imageUrl: string | null;
    sourceName: string;
    publishedAt: string;
}

export default function NewsShow({ article }: { article: Article }) {
    const summaryText = plainText(article.summary);
    const bodyText = plainText(article.content);
    const hasFullBody = Boolean(bodyText && bodyText.length > (summaryText?.length ?? 0) + 40);

    return (
        <AppLayout active="/noticias">
            <PokedexPage title="RECORTE" kicker="ARQUIVO DE NOTÍCIAS · FONTE ORIGINAL" meta={article.sourceName}>
                <PokedexBack href="/noticias">Voltar aos recortes</PokedexBack>

                <div className="dex-grid dex-grid-sidebar">
                    <article className="dex-panel">
                        <p className="dex-meta">
                            <a href={article.sourceUrl} target="_blank" rel="noreferrer" className="dex-link">
                                {article.sourceName}
                            </a>{' '}
                            · {formatDate(article.publishedAt)}
                            {article.author ? ` · ${article.author}` : ''}
                        </p>
                        <h1 className="dex-section-title" style={{ fontSize: 18, marginTop: 6 }}>
                            {article.title}
                        </h1>

                        {summaryText ? (
                            <p className="dex-prose" style={{ fontSize: 19, color: '#40584c' }}>
                                {summaryText}
                            </p>
                        ) : null}

                        {article.imageUrl ? (
                            <figure style={{ margin: '10px 0' }}>
                                <img
                                    src={article.imageUrl}
                                    alt=""
                                    style={{
                                        width: '100%',
                                        maxHeight: 300,
                                        objectFit: 'cover',
                                        border: '2px solid #3e7365',
                                        borderRadius: 10,
                                    }}
                                />
                                <figcaption className="dex-meta" style={{ marginTop: 4 }}>
                                    IMAGEM: {article.sourceName.toUpperCase()}
                                </figcaption>
                            </figure>
                        ) : null}

                        {hasFullBody && article.content ? (
                            <div className="dex-prose" dangerouslySetInnerHTML={{ __html: article.content }} />
                        ) : (
                            <p className="dex-note">
                                A fonte publica apenas o resumo deste recorte. Leia a matéria completa na{' '}
                                <a href={article.url} target="_blank" rel="noreferrer" className="dex-link">
                                    fonte original
                                </a>
                                .
                            </p>
                        )}

                        <p className="dex-meta" style={{ marginTop: 10 }}>
                            CONTEÚDO SANITIZADO NA INGESTÃO. A FONTE ORIGINAL É O REGISTRO COMPLETO.
                        </p>
                    </article>

                    <aside className="dex-panel" style={{ alignSelf: 'start' }}>
                        <h2 className="dex-section-title">MAIS DE {article.sourceName.toUpperCase()}</h2>
                        {article.related.length > 0 ? (
                            <div className="dex-list" style={{ marginTop: 8 }}>
                                {article.related.map((related) => (
                                    <Link
                                        key={related.id}
                                        href={`/noticias/${encodeURIComponent(related.slug)}`}
                                        className="dex-row"
                                    >
                                        <span style={{ minWidth: 0 }}>
                                            <span className="dex-meta">{formatDate(related.publishedAt)}</span>
                                            <span className="dex-row-sub" style={{ display: 'block', fontWeight: 700 }}>
                                                {related.title}
                                            </span>
                                        </span>
                                    </Link>
                                ))}
                            </div>
                        ) : (
                            <p className="dex-note">Nenhum recorte relacionado desta fonte.</p>
                        )}
                    </aside>
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
