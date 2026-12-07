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
        <AppLayout active="/times">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="border-b-2 border-ink pb-5">
                    <p className="t-label text-[0.58rem]">{team.format} · ficha compartilhada · somente leitura</p>
                    <h1 className="font-display mt-1 text-5xl leading-[0.9] sm:text-6xl">{team.name}</h1>
                </header>

                <TeamSlots slots={team.slots} />

                <Link href="/times" className="link mt-8 inline-block text-sm font-semibold">
                    Ver minhas fichas de time
                </Link>
            </main>
        </AppLayout>
    );
}
