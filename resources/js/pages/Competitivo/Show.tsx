import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { PokedexBack, PokedexPage } from '../../components/pokedex/PokedexChrome';
import PokedexSprite from '../../components/pokedex/PokedexSprite';
import { formatDate } from '../../lib/pokemon';

interface Period {
    id: number;
    generation: string;
    format: string;
    month: string;
    rating: string;
    cutoff: number;
    battles: number;
    sourceUrl: string;
    fetchedAt: string;
}

interface Entry {
    name: string;
    percent: number;
}

interface Group {
    kind: string;
    entries: Entry[];
}

interface Detail {
    id: number;
    rank: number;
    name: string;
    pokemonId: number | null;
    usage: number;
    rawCount: number;
    delta: number | null;
    snapshot: Period;
    groups: Group[];
}

const GROUP_LABELS: Record<string, string> = {
    moves: 'Moves',
    items: 'Itens',
    abilities: 'Habilidades',
    partners: 'Parceiros',
    spreads: 'Spreads (natureza: EVs)',
};

function formatLabel(format: string): string {
    const match = format.match(/^gen(\d+)(.+)$/);

    return match ? `Gen ${match[1]} ${match[2].toUpperCase()}` : format;
}

function formatMonth(month: string): string {
    const date = new Date(`${month}-01T00:00:00Z`);

    return Number.isNaN(date.getTime())
        ? month
        : new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(date);
}

function formatDelta(delta: number | null): string | null {
    if (delta === null) {
        return null;
    }

    return `${delta > 0 ? '+' : ''}${delta.toFixed(2)} p.p.`;
}

export default function CompetitiveShow({ data }: { data: Detail }) {
    const delta = formatDelta(data.delta);
    const back = `/competitivo?format=${encodeURIComponent(data.snapshot.format)}&month=${encodeURIComponent(data.snapshot.month)}&rating=${encodeURIComponent(data.snapshot.rating)}`;

    return (
        <AppLayout active="/competitivo" variant="nav">
            <PokedexPage title={data.name.toUpperCase()} kicker="POKéNAV · DETALHE DE USO" meta={`#${data.rank}`}>
                <PokedexBack href={back}>Voltar ao PokéNav</PokedexBack>

                <div className="dex-panel">
                    <div className="dex-hero-line">
                        <span className="dex-sprite-frame">
                            <PokedexSprite
                                id={data.pokemonId}
                                name={data.name}
                                decorative={false}
                                loading="eager"
                                className="dex-sprite"
                            />
                        </span>
                        <div style={{ minWidth: 0 }}>
                            <p className="dex-meta">
                                {formatLabel(data.snapshot.format)} · {formatMonth(data.snapshot.month)} · RATING{' '}
                                {data.snapshot.rating}
                            </p>
                            <p className="dex-section-title" style={{ fontSize: 16, marginTop: 4 }}>
                                {data.usage.toFixed(2)}% DE USO
                            </p>
                            <p className="dex-row-sub">
                                {data.rawCount.toLocaleString('pt-BR')} usos em{' '}
                                {data.snapshot.battles.toLocaleString('pt-BR')} batalhas · corte {data.snapshot.cutoff}
                            </p>
                        </div>
                    </div>

                    <div className="dex-kpi-grid" style={{ marginTop: 10 }}>
                        <div className="dex-kpi">
                            <span>TENDÊNCIA</span>
                            <strong className={data.delta !== null && data.delta < 0 ? 'dex-chip-alert' : ''}>
                                {delta ?? 'SEM BASE'}
                            </strong>
                        </div>
                        <div className="dex-kpi">
                            <span>AMOSTRA</span>
                            <strong>{data.rawCount.toLocaleString('pt-BR')}</strong>
                        </div>
                        <div className="dex-kpi">
                            <span>IMPORTADO</span>
                            <strong>{formatDate(data.snapshot.fetchedAt)}</strong>
                        </div>
                    </div>

                    <p className="dex-note">
                        Dados públicos do Smogon.{' '}
                        <a href={data.snapshot.sourceUrl} target="_blank" rel="noreferrer" className="dex-link">
                            Abrir a fonte original
                        </a>
                        .
                    </p>
                </div>

                {data.groups.length > 0 ? (
                    <div className="dex-grid dex-grid-2" style={{ marginTop: 14 }}>
                        {data.groups.map((group) => (
                            <section key={group.kind} className="dex-panel">
                                <h2 className="dex-section-title">{GROUP_LABELS[group.kind] ?? group.kind}</h2>
                                <div className="dex-list" style={{ marginTop: 7 }}>
                                    {group.entries.map((entry) => (
                                        <div key={entry.name} className="dex-row">
                                            <span className="dex-row-sub" style={{ overflowWrap: 'anywhere' }}>
                                                {entry.name}
                                            </span>
                                            <span className="dex-inline">
                                                <span className="dex-stat-track" style={{ width: 86 }} aria-hidden>
                                                    <span
                                                        className="dex-stat-bar"
                                                        style={{ width: `${Math.min(100, entry.percent)}%` }}
                                                    />
                                                </span>
                                                <strong className="dex-meta">{entry.percent.toFixed(2)}%</strong>
                                            </span>
                                        </div>
                                    ))}
                                </div>
                            </section>
                        ))}
                    </div>
                ) : (
                    <p className="dex-note">Nenhum detalhe de uso disponível para este Pokémon.</p>
                )}

                <div className="dex-inline" style={{ marginTop: 14 }}>
                    <Link href={back} className="dex-btn dex-btn-a">
                        <span className="dex-face">B</span>
                        VOLTAR AO POKéNAV
                    </Link>
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
