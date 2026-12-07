import { Form, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../../components/AppLayout';
import FormField from '../../../components/FormField';
import StatusBanner from '../../../components/StatusBanner';
import { formatDate, plainText } from '../../../lib/pokemon';
import { useStatus } from '../../../lib/inertia';

interface Source {
    id: number;
    name: string;
    slug: string;
    feed_url: string;
    site_url: string | null;
    active: boolean;
    last_fetched_at: string | null;
}

interface Run {
    id: number;
    source_id: number;
    status: string;
    started_at: string;
    finished_at: string | null;
    items_found: number;
    created_count: number;
    skipped_count: number;
    failed_count: number;
    error: string | null;
}

interface Article {
    id: number;
    title: string;
    slug: string;
    url: string;
    status: string;
    sourceName: string;
    publishedAt: string;
    summary: string | null;
    reviewNote: string | null;
    reviewedAt: string | null;
}

interface Props {
    sources: Source[];
    drafts: Article[];
    recent: Article[];
    runs: Run[];
}

function statusTone(status: string): string {
    if (status === 'published') {
        return 'text-ink';
    }

    if (status === 'rejected') {
        return 'text-margin';
    }

    return 'text-ink-soft';
}

function SourceRunStatus({ run }: { run?: Run }) {
    if (!run) {
        return <span className="text-ink-faint">Sem execução</span>;
    }

    return (
        <>
            <span
                className={`font-mono font-semibold uppercase ${statusTone(run.status === 'succeeded' ? 'published' : run.status === 'failed' ? 'rejected' : 'draft')}`}
            >
                {run.status}
            </span>
            <p className="mt-1 text-ink-soft">
                {run.items_found} itens · {run.created_count} criados · {run.skipped_count} ignorados ·{' '}
                {run.failed_count} falhas
            </p>
            {run.error ? <p className="mt-1 max-w-sm text-margin">{run.error}</p> : null}
        </>
    );
}

export default function AdminNewsIndex({ sources, drafts, recent, runs }: Props) {
    const status = useStatus();
    const form = useForm({ name: '', feed_url: '', site_url: '' });

    function addSource(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/fontes', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    return (
        <AppLayout>
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="border-b-2 border-ink pb-5">
                    <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl">Livro de registro</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Ingestão e moderação de notícias. Artigos novos entram como rascunho; só o que for publicado
                        aparece no portal público.
                    </p>
                </header>

                <div className="mt-4">
                    <StatusBanner message={status} />
                </div>

                <section className="mt-6">
                    <h2 className="font-display text-3xl leading-none">Fontes monitoradas</h2>
                    <p className="mt-1 text-sm text-ink-soft">Feeds RSS/Atom e saúde da última execução.</p>

                    {sources.length > 0 ? (
                        <>
                            <ul className="mt-3 space-y-3 sm:hidden">
                                {sources.map((source) => {
                                    const lastRun = runs.find((run) => run.source_id === source.id);

                                    return (
                                        <li key={source.id} className="border border-rule bg-paper-light p-3">
                                            <p className="font-semibold">{source.name}</p>
                                            <a
                                                href={source.feed_url}
                                                target="_blank"
                                                rel="noreferrer"
                                                className="link mt-0.5 block font-mono text-[0.68rem] break-all"
                                            >
                                                {source.feed_url}
                                            </a>
                                            <dl className="mt-3 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs">
                                                <dt className="t-label text-[0.55rem]">Última execução</dt>
                                                <dd className="text-ink-soft">
                                                    {lastRun ? formatDate(lastRun.started_at) : 'Nunca'}
                                                </dd>
                                                <dt className="t-label text-[0.55rem]">Resultado</dt>
                                                <dd>
                                                    <SourceRunStatus run={lastRun} />
                                                </dd>
                                            </dl>
                                            <Form action={`/admin/fontes/${source.id}/retry`} method="post">
                                                {({ processing }) => (
                                                    <button
                                                        type="submit"
                                                        disabled={processing}
                                                        className="btn mt-3 px-2 text-xs"
                                                    >
                                                        Retry
                                                    </button>
                                                )}
                                            </Form>
                                        </li>
                                    );
                                })}
                            </ul>
                            <div className="mt-3 hidden border-t-2 border-ink sm:block">
                                <table className="ledger">
                                    <thead>
                                        <tr>
                                            <th scope="col">Fonte</th>
                                            <th scope="col">Última execução</th>
                                            <th scope="col">Resultado</th>
                                            <th scope="col" className="text-right">
                                                Ação
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {sources.map((source) => {
                                            const lastRun = runs.find((run) => run.source_id === source.id);

                                            return (
                                                <tr key={source.id}>
                                                    <td>
                                                        <p className="font-semibold">{source.name}</p>
                                                        <a
                                                            href={source.feed_url}
                                                            target="_blank"
                                                            rel="noreferrer"
                                                            className="link mt-0.5 block max-w-xs font-mono text-[0.68rem] break-all"
                                                        >
                                                            {source.feed_url}
                                                        </a>
                                                    </td>
                                                    <td className="text-xs text-ink-soft">
                                                        {lastRun ? formatDate(lastRun.started_at) : 'Nunca'}
                                                    </td>
                                                    <td className="text-xs">
                                                        <SourceRunStatus run={lastRun} />
                                                    </td>
                                                    <td className="text-right">
                                                        <Form action={`/admin/fontes/${source.id}/retry`} method="post">
                                                            {({ processing }) => (
                                                                <button
                                                                    type="submit"
                                                                    disabled={processing}
                                                                    className="btn px-2 text-xs"
                                                                >
                                                                    Retry
                                                                </button>
                                                            )}
                                                        </Form>
                                                    </td>
                                                </tr>
                                            );
                                        })}
                                    </tbody>
                                </table>
                            </div>
                        </>
                    ) : (
                        <p className="note mt-3">Nenhuma fonte cadastrada.</p>
                    )}

                    <form
                        onSubmit={addSource}
                        className="paper-sheet mt-4 grid gap-3 p-4 md:grid-cols-[1fr_1.4fr_1.4fr_auto]"
                    >
                        <FormField
                            label="Nome"
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            error={form.errors.name}
                            required
                        />
                        <FormField
                            label="Feed RSS/Atom"
                            type="url"
                            value={form.data.feed_url}
                            onChange={(event) => form.setData('feed_url', event.target.value)}
                            error={form.errors.feed_url}
                            required
                        />
                        <FormField
                            label="Site (opcional)"
                            type="url"
                            value={form.data.site_url}
                            onChange={(event) => form.setData('site_url', event.target.value)}
                            error={form.errors.site_url}
                        />
                        <button type="submit" disabled={form.processing} className="btn btn-primary self-end">
                            Adicionar
                        </button>
                    </form>
                </section>

                <section className="mt-8">
                    <h2 className="font-display text-3xl leading-none">Rascunhos para revisão</h2>
                    {drafts.length > 0 ? (
                        <div className="mt-2 border-t border-rule">
                            {drafts.map((article) => (
                                <Link
                                    key={article.id}
                                    href={`/admin/noticias/${article.id}`}
                                    className="block border-b border-rule py-3 hover:bg-torchic-soft/25"
                                >
                                    <p className="t-label text-[0.55rem]">
                                        {article.sourceName} · {formatDate(article.publishedAt)} ·{' '}
                                        <span className={statusTone(article.status)}>{article.status}</span>
                                    </p>
                                    <h3 className="font-display mt-1 text-2xl leading-none">{article.title}</h3>
                                    {plainText(article.summary) ? (
                                        <p className="mt-1 line-clamp-2 text-sm text-ink-soft">
                                            {plainText(article.summary)}
                                        </p>
                                    ) : null}
                                </Link>
                            ))}
                        </div>
                    ) : (
                        <p className="note mt-3">Nenhum rascunho pendente.</p>
                    )}
                </section>

                <section className="mt-8">
                    <h2 className="font-display text-3xl leading-none">Revisões recentes</h2>
                    {recent.length > 0 ? (
                        <div className="mt-2 border-t border-rule">
                            {recent.map((article) => (
                                <Link
                                    key={article.id}
                                    href={`/admin/noticias/${article.id}`}
                                    className="flex flex-wrap items-baseline justify-between gap-2 border-b border-rule py-2 hover:bg-torchic-soft/25"
                                >
                                    <span className="text-sm font-medium">{article.title}</span>
                                    <span
                                        className={`font-mono text-[0.6rem] font-semibold uppercase ${statusTone(article.status)}`}
                                    >
                                        {article.status}
                                    </span>
                                </Link>
                            ))}
                        </div>
                    ) : (
                        <p className="mt-3 text-sm text-ink-faint">Nenhuma revisão recente.</p>
                    )}
                </section>
            </main>
        </AppLayout>
    );
}
