import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import PokemonSprite from '../../components/PokemonSprite';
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
        <AppLayout active="/competitivo">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href={back} className="link text-sm font-semibold">
                    ← Voltar ao caderno de batalha
                </Link>

                <header className="mt-5 flex flex-wrap items-start justify-between gap-5 border-b-2 border-ink pb-5">
                    <div className="flex items-start gap-4">
                        <PokemonSprite
                            id={data.pokemonId}
                            name={data.name}
                            className="h-24 w-24"
                            imageClassName="h-20 w-20"
                        />
                        <div>
                            <p className="t-label text-[0.58rem]">
                                #{data.rank} · {formatLabel(data.snapshot.format)} · {formatMonth(data.snapshot.month)}{' '}
                                · rating {data.snapshot.rating}
                            </p>
                            <h1 className="font-display mt-1 text-4xl leading-[0.95] sm:text-5xl">{data.name}</h1>
                            <p className="mt-2 font-mono text-2xl font-semibold tabular-nums">
                                {data.usage.toFixed(2)}%
                            </p>
                        </div>
                    </div>
                    <div className="max-w-md text-sm leading-6 text-ink-soft">
                        {delta ? (
                            <p>
                                <strong className={data.delta! >= 0 ? 'text-ink' : 'text-margin'}>{delta}</strong> vs.
                                mês anterior
                            </p>
                        ) : (
                            <p>Sem período anterior para comparação.</p>
                        )}
                        <p className="mt-1">
                            {data.rawCount.toLocaleString('pt-BR')} usos em{' '}
                            {data.snapshot.battles.toLocaleString('pt-BR')} batalhas · cutoff {data.snapshot.cutoff} ·
                            importado em {formatDate(data.snapshot.fetchedAt)} ·{' '}
                            <a href={data.snapshot.sourceUrl} target="_blank" rel="noreferrer" className="link">
                                fonte Smogon
                            </a>
                        </p>
                    </div>
                </header>

                {data.groups.length > 0 ? (
                    <div className="mt-6 grid gap-6 md:grid-cols-2">
                        {data.groups.map((group) => (
                            <section key={group.kind}>
                                <h2 className="font-display text-2xl leading-none">
                                    {GROUP_LABELS[group.kind] ?? group.kind}
                                </h2>
                                <div className="mt-2 border-t border-rule">
                                    {group.entries.map((entry) => (
                                        <div key={entry.name} className="border-b border-rule py-1.5">
                                            <div className="flex items-baseline justify-between gap-3 text-sm">
                                                <span className="truncate font-mono text-xs">{entry.name}</span>
                                                <span className="shrink-0 font-mono text-xs font-semibold tabular-nums">
                                                    {entry.percent.toFixed(2)}%
                                                </span>
                                            </div>
                                            <div className="mt-1 h-[5px] bg-rule/50" aria-hidden>
                                                <div
                                                    className="ink-bar h-[5px]"
                                                    style={{ width: `${Math.min(100, entry.percent)}%` }}
                                                />
                                            </div>
                                        </div>
                                    ))}
                                </div>
                            </section>
                        ))}
                    </div>
                ) : (
                    <p className="note mt-6">Nenhum detalhe de uso disponível para este Pokémon.</p>
                )}
            </main>
        </AppLayout>
    );
}
