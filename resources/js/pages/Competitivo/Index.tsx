import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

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

interface Usage {
    id: number;
    rank: number;
    name: string;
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

export default function CompetitiveIndex({ data, filters }: { data: Data; filters: Filters }) {
    const [generation, setGeneration] = useState(filters.generation);
    const [format, setFormat] = useState(filters.format);
    const [month, setMonth] = useState(filters.month);
    const [rating, setRating] = useState(filters.rating);

    const generations = [...new Set(data.periods.map((period) => period.generation))];
    const formats = [...new Set(data.periods.map((period) => period.format))];
    const months = [...new Set(data.periods.map((period) => period.month))];
    const ratings = [...new Set(data.periods.map((period) => period.rating))];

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
            <main className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-end justify-between gap-6">
                    <div>
                        <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">
                            Competitivo
                        </p>
                        <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                            Uso do meta por período
                        </h1>
                        <p className="mt-2 text-sm text-slate-400">
                            Dados mensais do Smogon, com cutoff de rating e filtros preservados na URL.
                        </p>
                    </div>

                    <form
                        onSubmit={submit}
                        className="grid w-full max-w-3xl gap-2 sm:grid-cols-2 lg:grid-cols-[1fr_1fr_1fr_1fr_auto]"
                    >
                        <select
                            value={generation}
                            onChange={(event) => setGeneration(event.target.value)}
                            aria-label="Geração"
                            className="rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                        >
                            <option value="">Geração</option>
                            {generations.map((value) => (
                                <option key={value} value={value}>
                                    {value}
                                </option>
                            ))}
                        </select>
                        <select
                            value={format}
                            onChange={(event) => setFormat(event.target.value)}
                            aria-label="Formato"
                            className="rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                        >
                            <option value="">Formato</option>
                            {formats.map((value) => (
                                <option key={value} value={value}>
                                    {formatLabel(value)}
                                </option>
                            ))}
                        </select>
                        <select
                            value={month}
                            onChange={(event) => setMonth(event.target.value)}
                            aria-label="Mês"
                            className="rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                        >
                            <option value="">Mês</option>
                            {months.map((value) => (
                                <option key={value} value={value}>
                                    {formatMonth(value)}
                                </option>
                            ))}
                        </select>
                        <select
                            value={rating}
                            onChange={(event) => setRating(event.target.value)}
                            aria-label="Rating"
                            className="rounded-full border border-white/10 bg-[#070b12] px-4 py-2.5 text-sm text-white outline-none focus:border-emerald-300/40"
                        >
                            <option value="">Rating</option>
                            {ratings.map((value) => (
                                <option key={value} value={value}>
                                    {value}
                                </option>
                            ))}
                        </select>
                        <button
                            type="submit"
                            className="rounded-full bg-emerald-400 px-5 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300"
                        >
                            Filtrar
                        </button>
                    </form>
                </div>

                {generation || format || month || rating ? (
                    <div className="mt-4 flex items-center gap-3 text-sm text-slate-400">
                        <span>Filtros ativos</span>
                        <button type="button" onClick={clear} className="text-emerald-300 hover:text-emerald-200">
                            limpar
                        </button>
                    </div>
                ) : null}

                {data.selected ? (
                    <>
                        <div className="mt-6 rounded-2xl border border-white/10 bg-white/[0.02] px-5 py-4 text-sm text-slate-400">
                            <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
                                <span className="font-semibold text-white">
                                    {formatLabel(data.selected.format)} · {formatMonth(data.selected.month)} · rating{' '}
                                    {data.selected.rating}
                                </span>
                                <span>{data.selected.battles.toLocaleString('pt-BR')} batalhas</span>
                                <span>cutoff {data.selected.cutoff}</span>
                                <span>Importado em {formatDate(data.selected.fetchedAt)}</span>
                                <a
                                    href={data.selected.sourceUrl}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="font-semibold text-emerald-300 hover:text-emerald-200"
                                >
                                    Fonte: Smogon
                                </a>
                            </div>
                        </div>

                        <div className="mt-4 overflow-x-auto rounded-3xl border border-white/10 bg-white/[0.02]">
                            <table className="w-full min-w-[620px] border-collapse text-left text-sm">
                                <thead>
                                    <tr className="text-xs tracking-wide text-slate-500 uppercase">
                                        <th className="border-b border-white/10 px-4 py-3 font-medium">#</th>
                                        <th className="border-b border-white/10 px-4 py-3 font-medium">Pokémon</th>
                                        <th className="border-b border-white/10 px-4 py-3 text-right font-medium">
                                            Uso
                                        </th>
                                        <th className="border-b border-white/10 px-4 py-3 text-right font-medium">
                                            Tendência
                                        </th>
                                        <th className="border-b border-white/10 px-4 py-3 text-right font-medium">
                                            Amostra
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {data.usage.map((usage) => {
                                        const delta = formatDelta(usage.delta);

                                        return (
                                            <tr key={usage.id} className="transition hover:bg-white/[0.03]">
                                                <td className="border-b border-white/5 px-4 py-3 font-mono text-xs text-slate-500">
                                                    {usage.rank}
                                                </td>
                                                <td className="border-b border-white/5 px-4 py-3">
                                                    <Link
                                                        href={`/competitivo/${usage.id}`}
                                                        className="font-semibold text-white hover:text-emerald-200"
                                                    >
                                                        {usage.name}
                                                    </Link>
                                                </td>
                                                <td className="border-b border-white/5 px-4 py-3 text-right font-semibold text-emerald-300">
                                                    {usage.usage.toFixed(2)}%
                                                </td>
                                                <td className="border-b border-white/5 px-4 py-3 text-right text-xs">
                                                    {delta ? (
                                                        <span
                                                            className={
                                                                usage.delta! >= 0 ? 'text-emerald-300' : 'text-rose-300'
                                                            }
                                                        >
                                                            {delta}
                                                        </span>
                                                    ) : (
                                                        <span className="text-slate-600">—</span>
                                                    )}
                                                </td>
                                                <td className="border-b border-white/5 px-4 py-3 text-right text-xs text-slate-500">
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
                    <div className="mt-10 rounded-3xl border border-white/10 bg-white/[0.02] p-10 text-center">
                        <p className="text-lg font-semibold text-white">Nenhum período competitivo disponível</p>
                        <p className="mx-auto mt-2 max-w-md text-sm text-slate-400">
                            Importe um recorte mensal do Smogon para começar.
                        </p>
                        <code className="mt-4 inline-block rounded-xl border border-white/10 bg-black/30 px-3 py-2 text-xs text-emerald-200">
                            cargo run -- competitive:sync 2024-01 gen9ou 1825
                        </code>
                    </div>
                )}
            </main>
        </AppLayout>
    );
}
