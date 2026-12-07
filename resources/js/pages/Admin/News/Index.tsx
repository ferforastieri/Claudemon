import { Form, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../../components/AppLayout';
import FormField from '../../../components/FormField';
import StatusBanner from '../../../components/StatusBanner';
import { formatDate } from '../../../lib/pokemon';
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
        return 'border-emerald-300/25 bg-emerald-400/10 text-emerald-200';
    }

    if (status === 'rejected') {
        return 'border-rose-300/25 bg-rose-400/10 text-rose-200';
    }

    return 'border-yellow-200/25 bg-yellow-200/10 text-yellow-100';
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
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Administração</p>
                <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                    Ingestão e moderação de notícias
                </h1>
                <p className="mt-2 max-w-3xl text-sm text-slate-400">
                    Novos artigos entram como rascunho. Só o que for publicado aparece no portal público.
                </p>

                <div className="mt-6">
                    <StatusBanner message={status} />
                </div>

                <section className="mt-8 rounded-3xl border border-white/10 bg-white/[0.02] p-5">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        <div>
                            <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">Fontes</h2>
                            <p className="mt-1 text-xs text-slate-500">
                                Feeds RSS/Atom monitorados e saúde da última execução.
                            </p>
                        </div>
                    </div>

                    {sources.length > 0 ? (
                        <div className="mt-4 overflow-x-auto">
                            <table className="w-full min-w-[760px] border-collapse text-left text-sm">
                                <thead>
                                    <tr className="text-xs tracking-wide text-slate-500 uppercase">
                                        <th className="border-b border-white/10 px-2 py-2 font-medium">Fonte</th>
                                        <th className="border-b border-white/10 px-2 py-2 font-medium">
                                            Última execução
                                        </th>
                                        <th className="border-b border-white/10 px-2 py-2 font-medium">Resultado</th>
                                        <th className="border-b border-white/10 px-2 py-2 text-right font-medium">
                                            Ação
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {sources.map((source) => {
                                        const lastRun = runs.find((run) => run.source_id === source.id);

                                        return (
                                            <tr key={source.id} className="align-top">
                                                <td className="border-b border-white/5 px-2 py-3">
                                                    <p className="font-semibold text-white">{source.name}</p>
                                                    <a
                                                        href={source.feed_url}
                                                        target="_blank"
                                                        rel="noreferrer"
                                                        className="mt-1 block max-w-xs truncate text-xs text-emerald-300 hover:text-emerald-200"
                                                    >
                                                        {source.feed_url}
                                                    </a>
                                                </td>
                                                <td className="border-b border-white/5 px-2 py-3 text-xs text-slate-400">
                                                    {lastRun ? formatDate(lastRun.started_at) : 'Nunca'}
                                                </td>
                                                <td className="border-b border-white/5 px-2 py-3 text-xs">
                                                    {lastRun ? (
                                                        <>
                                                            <span
                                                                className={`inline-flex rounded-full border px-2 py-0.5 font-semibold ${statusTone(lastRun.status === 'succeeded' ? 'published' : lastRun.status === 'failed' ? 'rejected' : 'draft')}`}
                                                            >
                                                                {lastRun.status}
                                                            </span>
                                                            <p className="mt-1 text-slate-400">
                                                                {lastRun.items_found} itens · {lastRun.created_count}{' '}
                                                                criados · {lastRun.skipped_count} ignorados ·{' '}
                                                                {lastRun.failed_count} falhas
                                                            </p>
                                                            {lastRun.error ? (
                                                                <p className="mt-1 max-w-sm text-rose-300">
                                                                    {lastRun.error}
                                                                </p>
                                                            ) : null}
                                                        </>
                                                    ) : (
                                                        <span className="text-slate-500">Sem execução</span>
                                                    )}
                                                </td>
                                                <td className="border-b border-white/5 px-2 py-3 text-right">
                                                    <Form action={`/admin/fontes/${source.id}/retry`} method="post">
                                                        {({ processing }) => (
                                                            <button
                                                                type="submit"
                                                                disabled={processing}
                                                                className="rounded-full border border-white/10 px-3 py-1.5 text-xs font-semibold text-slate-200 transition hover:border-emerald-300/40 hover:text-white disabled:opacity-60"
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
                    ) : (
                        <p className="mt-4 text-sm text-slate-400">Nenhuma fonte cadastrada.</p>
                    )}

                    <form
                        onSubmit={addSource}
                        className="mt-5 grid gap-3 border-t border-white/10 pt-5 md:grid-cols-[1fr_1.4fr_1.4fr_auto]"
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
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="h-[42px] self-end rounded-xl bg-emerald-400 px-4 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:opacity-60"
                        >
                            Adicionar
                        </button>
                    </form>
                </section>

                <section className="mt-8">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Rascunhos para revisão
                    </h2>

                    {drafts.length > 0 ? (
                        <div className="mt-4 grid gap-3">
                            {drafts.map((article) => (
                                <Link
                                    key={article.id}
                                    href={`/admin/noticias/${article.id}`}
                                    className="rounded-2xl border border-white/10 bg-white/[0.03] p-4 transition hover:border-emerald-300/30 hover:bg-emerald-400/[0.04]"
                                >
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span
                                            className={`rounded-full border px-2 py-0.5 text-[0.65rem] font-semibold uppercase ${statusTone(article.status)}`}
                                        >
                                            {article.status}
                                        </span>
                                        <span className="text-xs text-slate-500">{article.sourceName}</span>
                                        <span className="text-xs text-slate-500">
                                            · {formatDate(article.publishedAt)}
                                        </span>
                                    </div>
                                    <h3 className="mt-2 text-base font-semibold text-white">{article.title}</h3>
                                    {article.summary ? (
                                        <p className="mt-1 line-clamp-2 text-sm text-slate-400">{article.summary}</p>
                                    ) : null}
                                </Link>
                            ))}
                        </div>
                    ) : (
                        <p className="mt-4 rounded-2xl border border-white/10 bg-white/[0.02] p-5 text-sm text-slate-400">
                            Nenhum rascunho pendente.
                        </p>
                    )}
                </section>

                <section className="mt-10">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Revisões recentes
                    </h2>

                    {recent.length > 0 ? (
                        <div className="mt-4 grid gap-3">
                            {recent.map((article) => (
                                <Link
                                    key={article.id}
                                    href={`/admin/noticias/${article.id}`}
                                    className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-white/10 bg-white/[0.02] px-4 py-3 transition hover:border-white/20"
                                >
                                    <span className="text-sm font-medium text-white">{article.title}</span>
                                    <span
                                        className={`rounded-full border px-2 py-0.5 text-[0.65rem] font-semibold uppercase ${statusTone(article.status)}`}
                                    >
                                        {article.status}
                                    </span>
                                </Link>
                            ))}
                        </div>
                    ) : (
                        <p className="mt-4 text-sm text-slate-500">Nenhuma revisão recente.</p>
                    )}
                </section>
            </main>
        </AppLayout>
    );
}
