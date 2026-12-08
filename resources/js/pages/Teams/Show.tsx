import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import PokedexSprite from '../../components/pokedex/PokedexSprite';
import { PokedexBack, PokedexPage } from '../../components/pokedex/PokedexChrome';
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
            <PokedexPage
                title={team.name.toUpperCase()}
                kicker="FICHA DE TIME · SOMENTE LEITURA NO LINK"
                meta={team.format}
            >
                <PokedexBack href="/times">Voltar para as fichas</PokedexBack>

                <div className="dex-panel">
                    <div className="dex-hero-line">
                        <span className="dex-sprite-frame">
                            <PokedexSprite id={null} name={team.name} className="dex-sprite" />
                        </span>
                        <div style={{ minWidth: 0 }}>
                            <p className="dex-meta">
                                {team.format} · {team.slots.length} SLOTS
                            </p>
                            <h1 className="dex-section-title" style={{ fontSize: 16, marginTop: 2 }}>
                                {team.name}
                            </h1>
                        </div>
                    </div>

                    <StatusBanner message={status} />

                    <div className="dex-inline" style={{ marginTop: 10 }}>
                        <Link href={`/times/${team.id}/analise`} className="dex-btn dex-btn-a">
                            <span className="dex-face">A</span>
                            ANALISAR
                        </Link>
                        <Link href={`/times/${team.id}/editar`} className="dex-btn">
                            EDITAR
                        </Link>
                        <Form action={`/times/${team.id}`} method="delete">
                            {({ processing }) => (
                                <button type="submit" disabled={processing} className="dex-btn dex-btn-danger">
                                    EXCLUIR
                                </button>
                            )}
                        </Form>
                    </div>

                    <div className="dex-note" style={{ marginTop: 10 }}>
                        <p className="dex-meta">LINK PÚBLICO · SOMENTE LEITURA</p>
                        <a href={shareUrl} className="dex-link" style={{ display: 'block', marginTop: 3 }}>
                            {shareUrl}
                        </a>
                        <p style={{ margin: '3px 0 0' }}>Sem dados da conta.</p>
                    </div>
                </div>

                <div style={{ marginTop: 12 }}>
                    <TeamSlots slots={team.slots} />
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
