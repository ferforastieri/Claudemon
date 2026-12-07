import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import TeamSlots from '../../components/TeamSlots';
import StatusBanner from '../../components/StatusBanner';
import { useStatus } from '../../lib/inertia';

interface Team {
    id: number;
    name: string;
    format: string;
    publicToken: string;
    slots: Parameters<typeof TeamSlots>[0]['slots'];
}

export default function TeamsShow({ team }: { team: Team }) {
    const status = useStatus();
    const shareUrl = typeof window !== 'undefined' ? `${window.location.origin}/times/publico/${team.publicToken}` : '';

    return (
        <AppLayout>
            <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href="/times" className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para meus times
                </Link>

                <div className="mt-4 flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">
                            {team.format}
                        </p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            {team.name}
                        </h1>
                    </div>
                    <div className="flex gap-2">
                        <Link
                            href={`/times/${team.id}/analise`}
                            className="rounded-full bg-emerald-400 px-4 py-2 text-sm font-semibold text-[#04110c] hover:bg-emerald-300"
                        >
                            Analisar
                        </Link>
                        <Link
                            href={`/times/${team.id}/editar`}
                            className="rounded-full border border-white/10 px-4 py-2 text-sm font-semibold text-slate-200 hover:border-emerald-300/40 hover:text-white"
                        >
                            Editar
                        </Link>
                        <Form action={`/times/${team.id}`} method="delete">
                            {({ processing }) => (
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-full border border-rose-300/30 px-4 py-2 text-sm font-semibold text-rose-100 hover:bg-rose-400/10 disabled:opacity-60"
                                >
                                    Excluir
                                </button>
                            )}
                        </Form>
                    </div>
                </div>

                <div className="mt-4">
                    <StatusBanner message={status} />
                </div>

                <div className="mt-4 rounded-2xl border border-white/10 bg-white/[0.02] p-4 text-sm">
                    <p className="text-xs font-semibold tracking-wide text-slate-500 uppercase">Link público</p>
                    <a href={shareUrl} className="mt-1 block break-all text-emerald-300 hover:text-emerald-200">
                        {shareUrl}
                    </a>
                    <p className="mt-1 text-xs text-slate-500">Somente leitura, sem dados da conta.</p>
                </div>

                <TeamSlots slots={team.slots} />
            </main>
        </AppLayout>
    );
}
