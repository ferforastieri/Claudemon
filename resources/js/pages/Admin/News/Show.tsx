import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../../components/AppLayout';
import StatusBanner from '../../../components/StatusBanner';
import { formatDate, plainText } from '../../../lib/pokemon';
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
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/admin/noticias" className="link text-sm font-semibold">
                    ← Voltar ao livro de registro
                </Link>

                <div className="mt-4">
                    <StatusBanner message={status} />
                </div>

                <div className="mt-5 grid grid-cols-1 gap-7 lg:grid-cols-[minmax(0,1fr)_20rem]">
                    <article className="paper-sheet p-5 sm:p-7">
                        <p className="t-label text-[0.58rem]">
                            {article.status} · {source.name} · {formatDate(article.published_at)}
                            {article.author ? ` · ${article.author}` : ''}
                        </p>
                        <h1 className="font-display mt-2 text-4xl leading-[0.95] sm:text-5xl">{article.title}</h1>
                        <a
                            href={article.url}
                            target="_blank"
                            rel="noreferrer"
                            className="link mt-2 inline-block text-sm font-semibold"
                        >
                            Abrir matéria original
                        </a>

                        {article.image_url ? (
                            <img
                                src={article.image_url}
                                alt=""
                                className="mt-5 max-h-80 w-full border border-ink/20 object-cover grayscale-[15%]"
                            />
                        ) : null}

                        {plainText(article.summary) ? (
                            <p className="mt-5 font-display text-xl leading-8 text-ink-soft">
                                {plainText(article.summary)}
                            </p>
                        ) : null}

                        <div
                            className="article-body mt-5"
                            dangerouslySetInnerHTML={{ __html: article.content ?? article.summary ?? 'Sem conteúdo.' }}
                        />

                        <p className="note mt-4 text-xs">
                            Conteúdo sanitizado na ingestão. A fonte original é sempre linkada acima.
                        </p>
                    </article>

                    <aside>
                        {article.status === 'draft' ? (
                            <div className="space-y-4">
                                <form onSubmit={submitPublish} className="paper-sheet p-4">
                                    <h2 className="font-display text-2xl leading-none">Publicar</h2>
                                    <p className="mt-1 text-xs text-ink-soft">
                                        A matéria passa a aparecer no portal público.
                                    </p>
                                    <label htmlFor="publish-note" className="t-label mt-3 block text-[0.55rem]">
                                        Nota de revisão (opcional)
                                    </label>
                                    <textarea
                                        id="publish-note"
                                        value={publish.data.note}
                                        onChange={(event) => publish.setData('note', event.target.value)}
                                        rows={2}
                                        className="field mt-1 text-sm"
                                    />
                                    {publish.errors.note ? (
                                        <p className="mt-1 text-xs text-margin">{publish.errors.note}</p>
                                    ) : null}
                                    <button
                                        type="submit"
                                        disabled={publish.processing}
                                        className="btn btn-primary mt-2 w-full"
                                    >
                                        Publicar notícia
                                    </button>
                                </form>

                                <form onSubmit={submitReject} className="paper-sheet p-4">
                                    <h2 className="font-display text-2xl leading-none text-margin">Rejeitar</h2>
                                    <p className="mt-1 text-xs text-ink-soft">
                                        A matéria não será publicada. Explique o motivo.
                                    </p>
                                    <label htmlFor="reject-note" className="t-label mt-3 block text-[0.55rem]">
                                        Motivo da rejeição
                                    </label>
                                    <textarea
                                        id="reject-note"
                                        value={reject.data.note}
                                        onChange={(event) => reject.setData('note', event.target.value)}
                                        rows={2}
                                        required
                                        className="field mt-1 text-sm"
                                    />
                                    {reject.errors.note ? (
                                        <p className="mt-1 text-xs text-margin">{reject.errors.note}</p>
                                    ) : null}
                                    <button
                                        type="submit"
                                        disabled={reject.processing}
                                        className="btn btn-danger mt-2 w-full"
                                    >
                                        Rejeitar notícia
                                    </button>
                                </form>
                            </div>
                        ) : null}

                        <section className="mt-6">
                            <h2 className="font-display text-2xl leading-none">Histórico de revisão</h2>
                            {reviews.length > 0 ? (
                                <div className="mt-2 border-t border-rule">
                                    {reviews.map((review, index) => (
                                        <div
                                            key={`${review.createdAt}-${index}`}
                                            className="border-b border-rule py-2 text-sm"
                                        >
                                            <p className="t-label text-[0.52rem]">
                                                {review.decision} · {review.reviewerName} ·{' '}
                                                {formatDate(review.createdAt)}
                                            </p>
                                            {review.note ? <p className="mt-1 text-ink-soft">{review.note}</p> : null}
                                        </div>
                                    ))}
                                </div>
                            ) : (
                                <p className="mt-2 text-sm text-ink-faint">Nenhuma revisão registrada.</p>
                            )}
                        </section>
                    </aside>
                </div>
            </main>
        </AppLayout>
    );
}
