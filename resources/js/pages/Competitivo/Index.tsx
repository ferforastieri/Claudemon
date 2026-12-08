import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import EmptyState from '../../components/EmptyState';
import PokemonSprite from '../../components/PokemonSprite';
import { useB2Direction, useB3Direction } from '../../lib/direction';
import { formatDate } from '../../lib/pokemon';
import B2Competitive from '../../visual/b2/B2Competitive';
import B3Competitive from '../../visual/b3/B3Competitive';
import type { VisualChat } from '../../visual/DirectionSidebar';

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

interface Usage {
    id: number;
    rank: number;
    name: string;
    pokemonId: number | null;
    usage: number;
    rawCount: number;
    delta: number | null;
}

interface Data {
    periods: Period[];
    selected: Period | null;
    usage: Usage[];
}

interface Filters {
    generation: string;
    format: string;
    month: string;
    rating: string;
}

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

    const sign = delta > 0 ? '+' : '';

    return `${sign}${delta.toFixed(2)} p.p.`;
}

export default function CompetitiveIndex({
    data,
    filters,
    chat = null,
    authenticated = false,
}: {
    data: Data;
    filters: Filters;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    const b2 = useB2Direction();
    const b3 = useB3Direction();
    const [generation, setGeneration] = useState(filters.generation);
    const [format, setFormat] = useState(filters.format);
    const [month, setMonth] = useState(filters.month);
    const [rating, setRating] = useState(filters.rating);

    const generations = [...new Set(data.periods.map((period) => period.generation))];
    const formats = [...new Set(data.periods.map((period) => period.format))];
    const months = [...new Set(data.periods.map((period) => period.month))];
    const ratings = [...new Set(data.periods.map((period) => period.rating))];

    if (b3) {
        return <B3Competitive data={data} filters={filters} chat={chat} authenticated={authenticated} />;
    }

    if (b2) {
        return <B2Competitive data={data} filters={filters} chat={chat} authenticated={authenticated} />;
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        const params: Record<string, string> = {};

        if (generation) params.generation = generation;
        if (format) params.format = format;
        if (month) params.month = month;
        if (rating) params.rating = rating;

        router.get('/competitivo', params, { preserveScroll: true });
    }

    function clear() {
        setGeneration('');
        setFormat('');
        setMonth('');
        setRating('');
        router.get('/competitivo', {}, { preserveScroll: true });
    }

    return (
        <AppLayout active="/competitivo">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <header className="flex flex-wrap items-start justify-between gap-5 border-b-2 border-ink pb-5">
                    <div className="max-w-2xl">
                        <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">
                            Caderno de batalha
                        </h1>
                        <p className="mt-3 text-sm leading-6 text-ink-soft">
                            Uso mensal do Smogon por geração, formato, mês e rating. Os filtros ficam na URL; a amostra
                            e o cutoff acompanham cada recorte.
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <img
                            src="/brand/256-pixel.png"
                            alt=""
                            aria-hidden
                            className="sprite-pixel h-14 w-14 object-contain"
                        />
                        <span className="stamp">meta · smogon</span>
                    </div>
                </header>

                <div className="mt-6 grid min-w-0 grid-cols-1 gap-8 lg:grid-cols-[16rem_minmax(0,1fr)]">
                    <aside className="lg:sticky lg:top-36 lg:self-start">
                        <form onSubmit={submit} className="border border-ink/30 bg-paper-light p-3">
                            <p className="t-label text-[0.58rem]">Recorte do meta</p>
                            {[
                                {
                                    id: 'generation',
                                    label: 'Geração',
                                    value: generation,
                                    set: setGeneration,
                                    options: generations,
                                    format: (value: string) => value,
                                },
                                {
                                    id: 'format',
                                    label: 'Formato',
                                    value: format,
                                    set: setFormat,
                                    options: formats,
                                    format: formatLabel,
                                },
                                {
                                    id: 'month',
                                    label: 'Mês',
                                    value: month,
                                    set: setMonth,
                                    options: months,
                                    format: formatMonth,
                                },
                                {
                                    id: 'rating',
                                    label: 'Rating',
                                    value: rating,
                                    set: setRating,
                                    options: ratings,
                                    format: (value: string) => value,
                                },
                            ].map((field) => (
                                <div key={field.id}>
                                    <label
                                        htmlFor={`competitive-${field.id}`}
                                        className="t-label mt-3 block text-[0.55rem]"
                                    >
                                        {field.label}
                                    </label>
                                    <select
                                        id={`competitive-${field.id}`}
                                        value={field.value}
                                        onChange={(event) => field.set(event.target.value)}
                                        className="field mt-1 text-sm"
                                    >
                                        <option value="">Todos</option>
                                        {field.options.map((value) => (
                                            <option key={value} value={value}>
                                                {field.format(value)}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                            ))}
                            <div className="mt-3 flex gap-2">
                                <button type="submit" className="btn btn-primary flex-1 px-2 text-xs">
                                    Filtrar
                                </button>
                                {generation || format || month || rating ? (
                                    <button type="button" onClick={clear} className="btn px-2 text-xs">
                                        Limpar
                                    </button>
                                ) : null}
                            </div>
                        </form>
                    </aside>

                    <section aria-label="Uso competitivo" className="min-w-0">
                        {data.selected ? (
                            <>
                                <p className="t-label text-[0.58rem]">
                                    {formatLabel(data.selected.format)} · {formatMonth(data.selected.month)} · rating{' '}
                                    {data.selected.rating} · {data.selected.battles.toLocaleString('pt-BR')} batalhas ·
                                    cutoff {data.selected.cutoff} · importado em {formatDate(data.selected.fetchedAt)} ·{' '}
                                    <a href={data.selected.sourceUrl} target="_blank" rel="noreferrer" className="link">
                                        fonte Smogon
                                    </a>
                                </p>

                                <div className="mt-3 max-w-full overflow-x-auto border-t-2 border-ink">
                                    <table className="ledger min-w-[640px]">
                                        <thead>
                                            <tr>
                                                <th scope="col">#</th>
                                                <th scope="col">Pokémon</th>
                                                <th scope="col">Uso</th>
                                                <th scope="col" className="text-right">
                                                    Tendência
                                                </th>
                                                <th scope="col" className="text-right">
                                                    Amostra
                                                </th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {data.usage.map((usage) => {
                                                const delta = formatDelta(usage.delta);

                                                return (
                                                    <tr key={usage.id}>
                                                        <td className="num text-ink-soft">{usage.rank}</td>
                                                        <td>
                                                            <div className="flex items-center gap-2.5">
                                                                <PokemonSprite
                                                                    id={usage.pokemonId}
                                                                    name={usage.name}
                                                                    className="h-10 w-10"
                                                                    imageClassName="h-9 w-9"
                                                                />
                                                                <Link
                                                                    href={`/competitivo/${usage.id}`}
                                                                    className="font-semibold hover:underline hover:decoration-combusken hover:underline-offset-4"
                                                                >
                                                                    {usage.name}
                                                                </Link>
                                                            </div>
                                                        </td>
                                                        <td>
                                                            <div className="flex items-center gap-2">
                                                                <span className="h-[7px] w-24 bg-rule/50" aria-hidden>
                                                                    <span
                                                                        className="ink-bar-soft block"
                                                                        style={{
                                                                            width: `${Math.min(100, usage.usage * 2)}%`,
                                                                        }}
                                                                    />
                                                                </span>
                                                                <span className="font-mono text-xs font-semibold tabular-nums">
                                                                    {usage.usage.toFixed(2)}%
                                                                </span>
                                                            </div>
                                                        </td>
                                                        <td className="num text-xs">
                                                            {delta ? (
                                                                <span
                                                                    className={
                                                                        usage.delta! >= 0 ? 'text-ink' : 'text-margin'
                                                                    }
                                                                >
                                                                    {delta}
                                                                </span>
                                                            ) : (
                                                                <span className="text-ink-faint">—</span>
                                                            )}
                                                        </td>
                                                        <td className="num text-xs text-ink-soft">
                                                            {usage.rawCount.toLocaleString('pt-BR')}
                                                        </td>
                                                    </tr>
                                                );
                                            })}
                                        </tbody>
                                    </table>
                                </div>
                            </>
                        ) : (
                            <EmptyState
                                title="Nenhum período competitivo"
                                description="Importe um recorte mensal do Smogon para começar."
                                action={
                                    <code className="block border border-ink/25 bg-paper-light px-3 py-2 font-mono text-xs">
                                        cargo run -- competitive:sync 2024-01 gen9ou 1825
                                    </code>
                                }
                            />
                        )}
                    </section>
                </div>
            </main>
        </AppLayout>
    );
}
