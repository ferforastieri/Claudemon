import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import TeamSlots from '../../components/TeamSlots';

interface Team {
    name: string;
    format: string;
    slots: Parameters<typeof TeamSlots>[0]['slots'];
}

export default function PublicTeam({ team }: { team: Team }) {
    return (
        <AppLayout>
            <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6 lg:px-8">
                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Time compartilhado</p>
                <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">{team.name}</h1>
                <p className="mt-2 text-sm text-slate-400">{team.format} · somente leitura</p>

                <TeamSlots slots={team.slots} />

                <Link
                    href="/times"
                    className="mt-8 inline-block text-sm font-semibold text-emerald-300 hover:text-emerald-200"
                >
                    Ver meus times
                </Link>
            </main>
        </AppLayout>
    );
}
