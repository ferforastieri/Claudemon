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
        <AppLayout active="/times">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="flex flex-wrap items-start justify-between gap-5 border-b-2 border-ink pb-5">
                    <div className="max-w-2xl">
                        <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">Fichas de time</h1>
                        <p className="mt-3 text-sm leading-6 text-ink-soft">
                            Monte até seis Pokémon, registre moves, item, natureza e EVs, e valide o conjunto contra as
                            regras do formato.
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <img
                            src="/brand/257-pixel.png"
                            alt=""
                            aria-hidden
                            className="sprite-pixel h-14 w-14 object-contain"
                        />
                        <Link href="/times/novo" className="btn btn-primary">
                            Novo time
                        </Link>
                    </div>
                </header>

                {teams.length > 0 ? (
                    <div className="mt-6 border-t-2 border-ink">
                        {teams.map((team) => (
                            <article
                                key={team.id}
                                className="grid gap-3 border-b border-rule py-4 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center"
                            >
                                <div>
                                    <p className="t-label text-[0.56rem]">
                                        {team.format} · {team.slotCount} {team.slotCount === 1 ? 'Pokémon' : 'Pokémon'}{' '}
                                        · atualizado em {formatDate(team.updatedAt)}
                                    </p>
                                    <h2 className="font-display mt-1 text-3xl leading-none">{team.name}</h2>
                                </div>
                                <div className="flex flex-wrap gap-2">
                                    <Link href={`/times/${team.id}`} className="btn px-3 text-xs">
                                        Abrir
                                    </Link>
                                    <Link href={`/times/${team.id}/editar`} className="btn px-3 text-xs">
                                        Editar
                                    </Link>
                                    <a href={`/times/publico/${team.publicToken}`} className="btn px-3 text-xs">
                                        Link público
                                    </a>
                                </div>
                            </article>
                        ))}
                    </div>
                ) : (
                    <EmptyState
                        title="Nenhum time criado"
                        description="Crie sua primeira ficha para comparar o time com o meta competitivo."
                        action={
                            <Link href="/times/novo" className="btn btn-primary">
                                Criar time
                            </Link>
                        }
                    />
                )}
            </main>
        </AppLayout>
    );
}
