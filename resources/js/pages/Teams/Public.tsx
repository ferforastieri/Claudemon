import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { PokedexPage } from '../../components/pokedex/PokedexChrome';
import TeamSlots from '../../components/TeamSlots';

interface Team {
    name: string;
    format: string;
    slots: Parameters<typeof import('../../components/TeamSlots').default>[0]['slots'];
}

export default function PublicTeam({ team }: { team: Team }) {
    return (
        <AppLayout active="/times">
            <PokedexPage
                title={team.name.toUpperCase()}
                kicker="TIME COMPARTILHADO · SOMENTE LEITURA"
                meta={team.format}
            >
                <div className="dex-panel">
                    <p className="dex-section-sub" style={{ margin: 0 }}>
                        Esta ficha foi compartilhada sem dados da conta. Para criar e editar o seu time, entre na sua
                        conta.
                    </p>
                </div>

                <div style={{ marginTop: 12 }}>
                    <TeamSlots slots={team.slots} />
                </div>

                <div className="dex-inline" style={{ marginTop: 14 }}>
                    <Link href="/times" className="dex-btn dex-btn-a">
                        <span className="dex-face">A</span>
                        VER MEUS TIMES
                    </Link>
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
