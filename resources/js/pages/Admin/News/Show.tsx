import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../../components/AppLayout';
import StatusBanner from '../../../components/StatusBanner';
import { formatDate } from '../../../lib/pokemon';
import { useStatus } from '../../../lib/inertia';

interface Article {
    id: number;
    title: string;
    slug: string;
    url: string;
    summary: string | null;
    content: string | null;
    image_url: string | null;
    author: string | null;
    published_at: string;
    status: string;
    review_note: string | null;
    reviewed_at: string | null;
}

interface Source {
    id: number;
    name: string;
    feed_url: string;
    site_url: string | null;
}

interface Review {
    decision: string;
    note: string | null;
    reviewerName: string;
    createdAt: string;
}

interface Props {
    article: Article;
    source: Source;
    reviews: Review[];
}

export default function AdminNewsShow({ article, source, reviews }: Props) {
    const status = useStatus();
    const publish = useForm({ note: '' });
    const reject = useForm({ note: '' });

    function submitPublish(event: FormEvent) {
        event.preventDefault();
        publish.post(`/admin/noticias/${article.id}/publicar`, {
            preserveScroll: true,
            onSuccess: () => publish.reset(),
        });
    }

    function submitReject(event: FormEvent) {
        event.preventDefault();
        reject.post(`/admin/noticias/${article.id}/rejeitar`, {
            preserveScroll: true,
            onSuccess: () => reject.reset(),
        });
    }

    return (
        <AppLayout>
            <main className="mx-auto max-w-5xl px-4 py-12 sm:px-6 lg:px-8">
                <Link href="/admin/noticias" className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para a moderação
                </Link>

                <div className="mt-6">
                    <StatusBanner message={status} />
                </div>

                <article className="rounded-3xl border border-white/10 bg-white/[0.02] p-6 sm:p-8">
                    <div className="flex flex-wrap items-center gap-2 text-xs text-slate-500">
                        <span className="rounded-full border border-white/10 px-2 py-0.5 font-semibold uppercase">
                            {article.status}
                        </span>
                        <span>{source.name}</span>
                        <span>· {formatDate(article.published_at)}</span>
                        {article.author ? <span>· {article.author}</span> : null}
                    </div>

                    <h1 className="mt-3 text-3xl font-semibold tracking-tight text-white">{article.title}</h1>

                    <a
                        href={article.url}
                        target="_blank"
                        rel="noreferrer"
                        className="mt-2 inline-block text-sm text-emerald-300 hover:text-emerald-200"
                    >
                        Abrir matéria original
                    </a>

                    {article.image_url ? (
                        <img
                            src={article.image_url}
                            alt=""
                            className="mt-6 max-h-80 w-full rounded-2xl border border-white/10 object-cover"
                        />
                    ) : null}

                    {article.summary ? (
                        <p className="mt-5 border-l-2 border-emerald-300/40 pl-4 text-sm leading-relaxed text-slate-300">
                            {article.summary}
                        </p>
                    ) : null}

                    <div
                        className="prose prose-invert mt-6 max-w-none text-sm leading-relaxed text-slate-300"
                        dangerouslySetInnerHTML={{ __html: article.content ?? article.summary ?? 'Sem conteúdo.' }}
                    />

                    <p className="mt-4 text-xs text-slate-500">
                        Conteúdo sanitizado na ingestão. A fonte original é sempre linkada acima.
                    </p>
                </article>

                {article.status === 'draft' ? (
                    <section className="mt-8 grid gap-4 lg:grid-cols-2">
                        <form
                            onSubmit={submitPublish}
                            className="rounded-2xl border border-emerald-300/20 bg-emerald-400/[0.04] p-5"
                        >
                            <h2 className="text-sm font-semibold text-emerald-200">Publicar</h2>
                            <p className="mt-1 text-xs text-slate-400">A matéria passa a aparecer no portal público.</p>
                            <textarea
                                value={publish.data.note}
                                onChange={(event) => publish.setData('note', event.target.value)}
                                placeholder="Nota de revisão (opcional)"
                                rows={2}
                                className="mt-3 w-full rounded-xl border border-white/10 bg-[#070b12]/70 px-3 py-2 text-sm text-white outline-none focus:border-emerald-300/40"
                            />
                            {publish.errors.note ? (
                                <p className="mt-1 text-xs text-rose-300">{publish.errors.note}</p>
                            ) : null}
                            <button
                                type="submit"
                                disabled={publish.processing}
                                className="mt-3 w-full rounded-xl bg-emerald-400 px-4 py-2 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:opacity-60"
                            >
                                Publicar notícia
                            </button>
                        </form>

                        <form
                            onSubmit={submitReject}
                            className="rounded-2xl border border-rose-300/20 bg-rose-400/[0.04] p-5"
                        >
                            <h2 className="text-sm font-semibold text-rose-200">Rejeitar</h2>
                            <p className="mt-1 text-xs text-slate-400">
                                A matéria não será publicada. Explique o motivo.
                            </p>
                            <textarea
                                value={reject.data.note}
                                onChange={(event) => reject.setData('note', event.target.value)}
                                placeholder="Motivo da rejeição"
                                rows={2}
                                required
                                className="mt-3 w-full rounded-xl border border-white/10 bg-[#070b12]/70 px-3 py-2 text-sm text-white outline-none focus:border-rose-300/40"
                            />
                            {reject.errors.note ? (
                                <p className="mt-1 text-xs text-rose-300">{reject.errors.note}</p>
                            ) : null}
                            <button
                                type="submit"
                                disabled={reject.processing}
                                className="mt-3 w-full rounded-xl border border-rose-300/30 px-4 py-2 text-sm font-semibold text-rose-100 transition hover:bg-rose-400/10 disabled:opacity-60"
                            >
                                Rejeitar notícia
                            </button>
                        </form>
                    </section>
                ) : null}

                <section className="mt-8">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Histórico de revisão
                    </h2>

                    {reviews.length > 0 ? (
                        <div className="mt-3 space-y-2">
                            {reviews.map((review, index) => (
                                <div
                                    key={`${review.createdAt}-${index}`}
                                    className="rounded-xl border border-white/10 bg-white/[0.02] px-4 py-3 text-sm"
                                >
                                    <div className="flex flex-wrap items-center gap-2 text-xs text-slate-500">
                                        <span className="font-semibold text-slate-300">{review.decision}</span>
                                        <span>· {review.reviewerName}</span>
                                        <span>· {formatDate(review.createdAt)}</span>
                                    </div>
                                    {review.note ? <p className="mt-1 text-slate-300">{review.note}</p> : null}
                                </div>
                            ))}
                        </div>
                    ) : (
                        <p className="mt-3 text-sm text-slate-500">Nenhuma revisão registrada.</p>
                    )}
                </section>
            </main>
        </AppLayout>
    );
}
