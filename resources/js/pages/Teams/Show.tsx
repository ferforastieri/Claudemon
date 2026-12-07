import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import StatusBanner from '../../components/StatusBanner';
import TeamSlots from '../../components/TeamSlots';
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
        <AppLayout active="/times">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/times" className="link text-sm font-semibold">
                    ← Voltar para as fichas
                </Link>

                <header className="mt-4 flex flex-wrap items-start justify-between gap-5 border-b-2 border-ink pb-5">
                    <div className="flex items-start gap-3">
                        <img
                            src="/brand/257-pixel.png"
                            alt=""
                            aria-hidden
                            className="sprite-pixel h-16 w-16 object-contain"
                        />
                        <div>
                            <p className="t-label text-[0.58rem]">{team.format} · ficha de time</p>
                            <h1 className="font-display mt-1 text-5xl leading-[0.9] sm:text-6xl">{team.name}</h1>
                        </div>
                    </div>
                    <div className="flex flex-wrap gap-2">
                        <Link href={`/times/${team.id}/analise`} className="btn btn-primary">
                            Analisar
                        </Link>
                        <Link href={`/times/${team.id}/editar`} className="btn">
                            Editar
                        </Link>
                        <Form action={`/times/${team.id}`} method="delete">
                            {({ processing }) => (
                                <button type="submit" disabled={processing} className="btn btn-danger">
                                    Excluir
                                </button>
                            )}
                        </Form>
                    </div>
                </header>

                <div className="mt-4">
                    <StatusBanner message={status} />
                </div>

                <div className="note mt-4 text-sm">
                    <p className="t-label text-[0.55rem]">Link público · somente leitura</p>
                    <a href={shareUrl} className="link mt-1 block break-all font-mono text-xs">
                        {shareUrl}
                    </a>
                    <p className="mt-1 text-xs text-ink-soft">Sem dados da conta.</p>
                </div>

                <TeamSlots slots={team.slots} />
            </main>
        </AppLayout>
    );
}
