import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { formatDate } from '../../lib/pokemon';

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
    return (
        <AppLayout active="/noticias">
            <main className="mx-auto max-w-4xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href="/noticias" className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para as notícias
                </Link>

                <article className="mt-6">
                    <div className="flex flex-wrap items-center gap-2 text-xs text-slate-500">
                        <a
                            href={article.sourceUrl}
                            target="_blank"
                            rel="noreferrer"
                            className="font-semibold text-emerald-300 hover:text-emerald-200"
                        >
                            {article.sourceName}
                        </a>
                        <span>· {formatDate(article.publishedAt)}</span>
                        {article.author ? <span>· {article.author}</span> : null}
                    </div>

                    <h1 className="mt-3 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                        {article.title}
                    </h1>

                    {article.summary ? (
                        <p className="mt-4 border-l-2 border-emerald-300/40 pl-4 text-base leading-relaxed text-slate-300">
                            {article.summary}
                        </p>
                    ) : null}

                    {article.imageUrl ? (
                        <img
                            src={article.imageUrl}
                            alt=""
                            className="mt-6 w-full rounded-3xl border border-white/10 object-cover"
                        />
                    ) : null}

                    <div
                        className="prose prose-invert mt-6 max-w-none text-base leading-relaxed text-slate-300"
                        dangerouslySetInnerHTML={{ __html: article.content ?? article.summary ?? 'Sem conteúdo.' }}
                    />

                    <p className="mt-6 text-sm text-slate-500">
                        Conteúdo sanitizado na ingestão. Leia a matéria completa na{' '}
                        <a
                            href={article.url}
                            target="_blank"
                            rel="noreferrer"
                            className="font-semibold text-emerald-300 hover:text-emerald-200"
                        >
                            fonte original
                        </a>
                        .
                    </p>
                </article>

                {article.related.length > 0 ? (
                    <section className="mt-12">
                        <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                            Mais de {article.sourceName}
                        </h2>
                        <div className="mt-4 grid gap-4 md:grid-cols-3">
                            {article.related.map((related) => (
                                <Link
                                    key={related.id}
                                    href={`/noticias/${encodeURIComponent(related.slug)}`}
                                    className="rounded-2xl border border-white/10 bg-white/[0.03] p-4 transition hover:border-emerald-300/30"
                                >
                                    <p className="text-xs text-slate-500">{formatDate(related.publishedAt)}</p>
                                    <p className="mt-1 text-sm font-semibold text-white">{related.title}</p>
                                </Link>
                            ))}
                        </div>
                    </section>
                ) : null}
            </main>
        </AppLayout>
    );
}
