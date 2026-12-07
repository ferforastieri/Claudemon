import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';
import { formatDate } from '../../lib/pokemon';

interface Team {
    id: number;
    name: string;
    format: string;
    publicToken: string;
    updatedAt: string;
    slotCount: number;
}

export default function TeamsIndex({ teams }: { teams: Team[] }) {
    return (
        <AppLayout>
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Times</p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            Meus times
                        </h1>
                        <p className="mt-2 text-sm text-slate-400">
                            Monte até seis Pokémon e valide o conjunto contra as regras do formato.
                        </p>
                    </div>
                    <Link
                        href="/times/novo"
                        className="rounded-full bg-emerald-400 px-5 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300"
                    >
                        Novo time
                    </Link>
                </div>

                {teams.length > 0 ? (
                    <div className="mt-8 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
                        {teams.map((team) => (
                            <article key={team.id} className="rounded-3xl border border-white/10 bg-white/[0.03] p-5">
                                <p className="text-xs text-slate-500">{team.format}</p>
                                <h2 className="mt-1 text-lg font-semibold text-white">{team.name}</h2>
                                <p className="mt-2 text-sm text-slate-400">
                                    {team.slotCount} {team.slotCount === 1 ? 'Pokémon' : 'Pokémon'} · atualizado em{' '}
                                    {formatDate(team.updatedAt)}
                                </p>
                                <div className="mt-4 flex flex-wrap gap-2">
                                    <Link
                                        href={`/times/${team.id}`}
                                        className="rounded-full border border-white/10 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-emerald-300/40 hover:text-white"
                                    >
                                        Abrir
                                    </Link>
                                    <Link
                                        href={`/times/${team.id}/editar`}
                                        className="rounded-full border border-white/10 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-emerald-300/40 hover:text-white"
                                    >
                                        Editar
                                    </Link>
                                    <a
                                        href={`/times/publico/${team.publicToken}`}
                                        className="rounded-full border border-white/10 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-emerald-300/40 hover:text-white"
                                    >
                                        Link público
                                    </a>
                                </div>
                            </article>
                        ))}
                    </div>
                ) : (
                    <EmptyState
                        title="Nenhum time criado"
                        description="Crie seu primeiro time para comparar com o meta competitivo."
                        action={
                            <Link
                                href="/times/novo"
                                className="inline-block rounded-full bg-emerald-400 px-5 py-2.5 text-sm font-semibold text-[#04110c]"
                            >
                                Criar time
                            </Link>
                        }
                    />
                )}
            </main>
        </AppLayout>
    );
}
