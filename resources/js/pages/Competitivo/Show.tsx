import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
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
            <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href={back} className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para o competitivo
                </Link>

                <header className="mt-6 rounded-3xl border border-white/10 bg-white/[0.03] p-6 sm:p-8">
                    <div className="flex flex-wrap items-center gap-2 text-xs text-slate-500">
                        <span>#{data.rank}</span>
                        <span>· {formatLabel(data.snapshot.format)}</span>
                        <span>· {formatMonth(data.snapshot.month)}</span>
                        <span>· rating {data.snapshot.rating}</span>
                    </div>
                    <div className="mt-2 flex flex-wrap items-baseline gap-4">
                        <h1 className="text-4xl font-semibold tracking-tight text-white sm:text-5xl">{data.name}</h1>
                        <span className="text-2xl font-semibold text-emerald-300">{data.usage.toFixed(2)}%</span>
                        {delta ? (
                            <span
                                className={`text-sm font-semibold ${data.delta! >= 0 ? 'text-emerald-300' : 'text-rose-300'}`}
                            >
                                {delta} vs. mês anterior
                            </span>
                        ) : (
                            <span className="text-sm text-slate-500">Sem período anterior para comparação</span>
                        )}
                    </div>
                    <p className="mt-3 text-sm text-slate-400">
                        Amostra de {data.rawCount.toLocaleString('pt-BR')} usos em{' '}
                        {data.snapshot.battles.toLocaleString('pt-BR')} batalhas · cutoff {data.snapshot.cutoff} ·
                        importado em {formatDate(data.snapshot.fetchedAt)} ·{' '}
                        <a
                            href={data.snapshot.sourceUrl}
                            target="_blank"
                            rel="noreferrer"
                            className="font-semibold text-emerald-300 hover:text-emerald-200"
                        >
                            fonte: Smogon
                        </a>
                    </p>
                </header>

                {data.groups.length > 0 ? (
                    <div className="mt-8 grid gap-5 md:grid-cols-2">
                        {data.groups.map((group) => (
                            <section
                                key={group.kind}
                                className="rounded-3xl border border-white/10 bg-white/[0.02] p-5"
                            >
                                <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                    {GROUP_LABELS[group.kind] ?? group.kind}
                                </h2>
                                <div className="mt-4 space-y-3">
                                    {group.entries.map((entry) => (
                                        <div key={entry.name}>
                                            <div className="flex items-baseline justify-between gap-3 text-sm">
                                                <span className="truncate text-slate-200">{entry.name}</span>
                                                <span className="shrink-0 font-semibold text-white">
                                                    {entry.percent.toFixed(2)}%
                                                </span>
                                            </div>
                                            <div className="mt-1 h-1.5 overflow-hidden rounded-full bg-white/10">
                                                <div
                                                    className="h-full rounded-full bg-emerald-400"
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
                    <p className="mt-8 rounded-2xl border border-white/10 bg-white/[0.02] p-5 text-sm text-slate-400">
                        Nenhum detalhe de uso disponível para este Pokémon.
                    </p>
                )}
            </main>
        </AppLayout>
    );
}
