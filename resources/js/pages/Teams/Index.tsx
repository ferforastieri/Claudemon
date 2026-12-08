import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { PokedexPage } from '../../components/pokedex/PokedexChrome';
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
            <PokedexPage
                title="TIMES"
                kicker="FICHAS DE TREINADOR · FORMATO E EVS"
                meta={`${teams.length} ${teams.length === 1 ? 'TIME' : 'TIMES'}`}
            >
                <div className="dex-spread">
                    <p className="dex-section-sub" style={{ margin: 0, maxWidth: '62ch' }}>
                        Monte até seis Pokémon, registre moves, item, natureza e EVs, e valide o conjunto contra as
                        regras do formato.
                    </p>
                    <Link href="/times/novo" className="dex-btn dex-btn-a">
                        <span className="dex-face">A</span>
                        NOVO TIME
                    </Link>
                </div>

                {teams.length > 0 ? (
                    <div className="dex-panel" style={{ marginTop: 12 }}>
                        <div className="dex-list">
                            {teams.map((team) => (
                                <article key={team.id} className="dex-row">
                                    <div style={{ minWidth: 0 }}>
                                        <p className="dex-meta">
                                            {team.format} · {team.slotCount}{' '}
                                            {team.slotCount === 1 ? 'POKÉMON' : 'POKÉMON'} · ATUALIZADO EM{' '}
                                            {formatDate(team.updatedAt)}
                                        </p>
                                        <h2 className="dex-row-title" style={{ marginTop: 2 }}>
                                            {team.name}
                                        </h2>
                                    </div>
                                    <div className="dex-row-actions">
                                        <Link href={`/times/${team.id}`} className="dex-btn">
                                            ABRIR
                                        </Link>
                                        <Link href={`/times/${team.id}/editar`} className="dex-btn">
                                            EDITAR
                                        </Link>
                                        <a href={`/times/publico/${team.publicToken}`} className="dex-btn">
                                            LINK PÚBLICO
                                        </a>
                                    </div>
                                </article>
                            ))}
                        </div>
                    </div>
                ) : (
                    <div className="dex-empty-box" style={{ marginTop: 12 }}>
                        <p className="dex-empty-box-title">NENHUM TIME CRIADO</p>
                        <p>Crie sua primeira ficha para comparar o time com o meta competitivo.</p>
                        <div className="dex-inline" style={{ marginTop: 8 }}>
                            <Link href="/times/novo" className="dex-btn dex-btn-a">
                                <span className="dex-face">A</span>
                                CRIAR TIME
                            </Link>
                        </div>
                    </div>
                )}
            </PokedexPage>
        </AppLayout>
    );
}
