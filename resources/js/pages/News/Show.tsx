import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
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
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/noticias" className="link text-sm font-semibold">
                    ← Voltar aos recortes
                </Link>

                <div className="mt-5 grid grid-cols-1 gap-8 lg:grid-cols-[minmax(0,1fr)_16rem]">
                    <article>
                        <header className="border-b-2 border-ink pb-5">
                            <p className="t-label text-[0.6rem]">
                                <a href={article.sourceUrl} target="_blank" rel="noreferrer" className="link">
                                    {article.sourceName}
                                </a>{' '}
                                · {formatDate(article.publishedAt)}
                                {article.author ? ` · ${article.author}` : ''}
                            </p>
                            <h1 className="font-display mt-2 text-4xl leading-[0.95] sm:text-5xl lg:text-6xl">
                                {article.title}
                            </h1>
                            {plainText(article.summary) ? (
                                <p className="mt-4 max-w-3xl text-lg leading-8 text-ink-soft">
                                    {plainText(article.summary)}
                                </p>
                            ) : null}
                        </header>

                        {article.imageUrl ? (
                            <figure className="mt-5">
                                <img
                                    src={article.imageUrl}
                                    alt=""
                                    className="w-full border border-ink/25 object-cover grayscale-[15%]"
                                />
                                <figcaption className="t-label mt-2 text-[0.55rem]">
                                    Imagem: {article.sourceName}
                                </figcaption>
                            </figure>
                        ) : (
                            <div className="halftone mt-5 grid h-40 place-items-center border border-ink/20 bg-paper-deep">
                                <span className="t-label bg-paper-light px-3 py-1.5">recorte sem imagem</span>
                            </div>
                        )}

                        {hasFullBody && article.content ? (
                            <div
                                className="article-body mt-6 max-w-3xl"
                                dangerouslySetInnerHTML={{ __html: article.content }}
                            />
                        ) : (
                            <p className="note mt-6 max-w-3xl text-sm">
                                A fonte publica apenas o resumo deste recorte. Leia a matéria completa na{' '}
                                <a href={article.url} target="_blank" rel="noreferrer" className="link font-semibold">
                                    fonte original
                                </a>
                                .
                            </p>
                        )}

                        <p className="mt-4 max-w-3xl text-xs text-ink-faint">
                            Conteúdo sanitizado na ingestão. A fonte original é sempre o registro completo.
                        </p>
                    </article>

                    <aside className="lg:sticky lg:top-36 lg:self-start">
                        <div className="flex items-center gap-3 border-b border-rule pb-3">
                            <img
                                src="/brand/257-pixel.png"
                                alt=""
                                aria-hidden
                                className="sprite-pixel h-10 w-10 object-contain"
                            />
                            <p className="t-label text-[0.55rem]">Arquivo de recortes</p>
                        </div>
                        {article.related.length > 0 ? (
                            <section className="mt-4">
                                <h2 className="font-display text-2xl leading-none">Mais de {article.sourceName}</h2>
                                <div className="mt-2">
                                    {article.related.map((related) => (
                                        <Link
                                            key={related.id}
                                            href={`/noticias/${encodeURIComponent(related.slug)}`}
                                            className="block border-b border-rule py-2 hover:bg-torchic-soft/25"
                                        >
                                            <p className="t-label text-[0.52rem]">{formatDate(related.publishedAt)}</p>
                                            <p className="mt-0.5 text-sm font-semibold leading-5">{related.title}</p>
                                        </Link>
                                    ))}
                                </div>
                            </section>
                        ) : null}
                    </aside>
                </div>
            </main>
        </AppLayout>
    );
}
