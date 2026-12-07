import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import { typeLabel } from '../../lib/pokemon';
import { useStatus } from '../../lib/inertia';

interface Team {
    id: number;
    name: string;
    format: string;
    publicToken: string;
    slots: {
        slot: number;
        species: string;
        ability: string;
        item: string;
        nature: string;
        moves: string[];
        evs: Record<string, number>;
        ivs: Record<string, number>;
    }[];
}

interface SlotAnalysis {
    slot: number;
    species: string;
    types: string[];
    weaknesses: string[];
    resistances: string[];
    immunities: string[];
    speed: number;
    offensiveCoverage: string[];
}

interface Analysis {
    slots: SlotAnalysis[];
    speedTiers: { species: string; speed: number }[];
    coverage: string[];
}

interface DamageResult {
    attacker: string;
    defender: string;
    moveName: string;
    moveType: string;
    category: string;
    power: number;
    effectiveness: number;
    stab: number;
    critical: boolean;
    damageMin: number;
    damageMax: number;
    defenderHp: number;
    percentMin: number;
    percentMax: number;
    ko: boolean;
    notes: string[];
}

function typeList(types: string[], tone: string) {
    if (types.length === 0) {
        return <span className="text-xs text-slate-500">Nenhum</span>;
    }

    return (
        <div className="flex flex-wrap gap-1.5">
            {types.map((type) => (
                <span key={type} className={`rounded-full border px-2 py-0.5 text-[0.65rem] font-semibold ${tone}`}>
                    {typeLabel(type)}
                </span>
            ))}
        </div>
    );
}

export default function TeamAnalysisPage({
    team,
    analysis,
    pokemon,
    result,
}: {
    team: Team;
    analysis: Analysis;
    pokemon: string[];
    result: DamageResult | null;
}) {
    const status = useStatus();
    const form = useForm({
        slot: team.slots[0]?.slot ?? 0,
        move_name: team.slots[0]?.moves[0] ?? '',
        defender: pokemon[0] ?? '',
        weather: 'none',
        terrain: 'none',
        critical: false,
    });
    const selectedSlot = team.slots.find((slot) => slot.slot === form.data.slot);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/times/${team.id}/analise`, { preserveScroll: true });
    }

    return (
        <AppLayout>
            <main className="mx-auto max-w-5xl px-4 py-10 sm:px-6 lg:px-8">
                <Link
                    href={`/times/${team.id}`}
                    className="text-sm font-semibold text-emerald-300 hover:text-emerald-200"
                >
                    ← Voltar para o time
                </Link>

                <div className="mt-4">
                    <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Análise</p>
                    <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">{team.name}</h1>
                    <p className="mt-2 text-sm text-slate-400">
                        {team.format} · fraquezas, cobertura, velocidade e cálculo determinístico de dano.
                    </p>
                </div>

                {status ? <p className="mt-4 text-sm text-emerald-200">{status}</p> : null}

                <section className="mt-8 grid gap-4 md:grid-cols-2">
                    {analysis.slots.map((slot) => (
                        <article key={slot.slot} className="rounded-3xl border border-white/10 bg-white/[0.03] p-5">
                            <div className="flex items-baseline justify-between gap-3">
                                <h2 className="text-lg font-semibold text-white">{slot.species}</h2>
                                <span className="font-mono text-xs text-slate-500">{slot.speed} Spe</span>
                            </div>
                            <div className="mt-2">{typeList(slot.types, 'border-white/10 text-slate-200')}</div>

                            <div className="mt-4 space-y-3 text-sm">
                                <div>
                                    <p className="text-[0.65rem] font-semibold tracking-wide text-rose-300 uppercase">
                                        Fraquezas
                                    </p>
                                    <div className="mt-1">
                                        {typeList(slot.weaknesses, 'border-rose-300/20 bg-rose-400/10 text-rose-200')}
                                    </div>
                                </div>
                                <div>
                                    <p className="text-[0.65rem] font-semibold tracking-wide text-emerald-300 uppercase">
                                        Resistências
                                    </p>
                                    <div className="mt-1">
                                        {typeList(
                                            slot.resistances,
                                            'border-emerald-300/20 bg-emerald-400/10 text-emerald-200',
                                        )}
                                    </div>
                                </div>
                                <div>
                                    <p className="text-[0.65rem] font-semibold tracking-wide text-slate-400 uppercase">
                                        Imunidades
                                    </p>
                                    <div className="mt-1">
                                        {typeList(slot.immunities, 'border-white/10 text-slate-300')}
                                    </div>
                                </div>
                                <div>
                                    <p className="text-[0.65rem] font-semibold tracking-wide text-yellow-200 uppercase">
                                        Cobertura ofensiva
                                    </p>
                                    <div className="mt-1">
                                        {typeList(
                                            slot.offensiveCoverage,
                                            'border-yellow-200/20 bg-yellow-200/10 text-yellow-100',
                                        )}
                                    </div>
                                </div>
                            </div>
                        </article>
                    ))}
                </section>

                <section className="mt-6 grid gap-4 md:grid-cols-2">
                    <div className="rounded-3xl border border-white/10 bg-white/[0.02] p-5">
                        <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">Velocidade</h2>
                        <ol className="mt-3 space-y-1.5 text-sm">
                            {analysis.speedTiers.map((tier, index) => (
                                <li key={tier.species} className="flex justify-between gap-3">
                                    <span className="text-slate-300">
                                        {index + 1}. {tier.species}
                                    </span>
                                    <span className="font-mono text-white">{tier.speed}</span>
                                </li>
                            ))}
                        </ol>
                    </div>
                    <div className="rounded-3xl border border-white/10 bg-white/[0.02] p-5">
                        <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                            Cobertura do time
                        </h2>
                        <div className="mt-3">
                            {typeList(analysis.coverage, 'border-emerald-300/20 bg-emerald-400/10 text-emerald-200')}
                        </div>
                    </div>
                </section>

                <section className="mt-8 rounded-3xl border border-white/10 bg-white/[0.03] p-5">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Calculadora de dano
                    </h2>
                    <p className="mt-1 text-xs text-slate-500">
                        Determinística, sem RNG. Usa nível 100 e stats do time.
                    </p>

                    <form onSubmit={submit} className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                        <label className="block">
                            <span className="text-xs text-slate-400">Atacante</span>
                            <select
                                value={form.data.slot}
                                onChange={(event) => {
                                    const slot = Number(event.target.value);
                                    const next = team.slots.find((item) => item.slot === slot);
                                    form.setData('slot', slot);
                                    form.setData('move_name', next?.moves[0] ?? '');
                                }}
                                className="mt-1 w-full rounded-xl border border-white/10 bg-[#070b12] px-3 py-2 text-sm text-white"
                            >
                                {team.slots.map((slot) => (
                                    <option key={slot.slot} value={slot.slot}>
                                        {slot.species}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="text-xs text-slate-400">Move</span>
                            <select
                                value={form.data.move_name}
                                onChange={(event) => form.setData('move_name', event.target.value)}
                                className="mt-1 w-full rounded-xl border border-white/10 bg-[#070b12] px-3 py-2 text-sm text-white"
                            >
                                {(selectedSlot?.moves ?? []).map((move) => (
                                    <option key={move} value={move}>
                                        {move}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="text-xs text-slate-400">Defensor</span>
                            <select
                                value={form.data.defender}
                                onChange={(event) => form.setData('defender', event.target.value)}
                                className="mt-1 w-full rounded-xl border border-white/10 bg-[#070b12] px-3 py-2 text-sm text-white"
                            >
                                {pokemon.map((name) => (
                                    <option key={name} value={name}>
                                        {name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="text-xs text-slate-400">Clima</span>
                            <select
                                value={form.data.weather}
                                onChange={(event) => form.setData('weather', event.target.value)}
                                className="mt-1 w-full rounded-xl border border-white/10 bg-[#070b12] px-3 py-2 text-sm text-white"
                            >
                                <option value="none">Nenhum</option>
                                <option value="sun">Sol</option>
                                <option value="rain">Chuva</option>
                                <option value="sand">Areia</option>
                                <option value="snow">Neve</option>
                            </select>
                        </label>
                        <label className="block">
                            <span className="text-xs text-slate-400">Terreno</span>
                            <select
                                value={form.data.terrain}
                                onChange={(event) => form.setData('terrain', event.target.value)}
                                className="mt-1 w-full rounded-xl border border-white/10 bg-[#070b12] px-3 py-2 text-sm text-white"
                            >
                                <option value="none">Nenhum</option>
                                <option value="electric">Elétrico</option>
                                <option value="grassy">Grama</option>
                                <option value="psychic">Psíquico</option>
                                <option value="misty">Névoa</option>
                            </select>
                        </label>
                        <label className="flex items-end gap-2 pb-2 text-sm text-slate-300">
                            <input
                                type="checkbox"
                                checked={form.data.critical}
                                onChange={(event) => form.setData('critical', event.target.checked)}
                                className="h-4 w-4 accent-emerald-400"
                            />
                            Crítico
                        </label>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-xl bg-emerald-400 px-4 py-2.5 text-sm font-semibold text-[#04110c] hover:bg-emerald-300 disabled:opacity-60"
                        >
                            {form.processing ? 'Calculando...' : 'Calcular dano'}
                        </button>
                    </form>

                    {result ? (
                        <div className="mt-5 rounded-2xl border border-emerald-300/20 bg-emerald-400/[0.05] p-4">
                            <p className="text-sm font-semibold text-white">
                                {result.attacker} · {result.moveName} → {result.defender}
                            </p>
                            <p className="mt-2 text-2xl font-semibold text-emerald-300">
                                {result.damageMin}–{result.damageMax} de {result.defenderHp} HP (
                                {result.percentMin.toFixed(1)}–{result.percentMax.toFixed(1)}%)
                            </p>
                            <p
                                className={`mt-1 text-sm font-semibold ${result.ko ? 'text-yellow-200' : 'text-slate-400'}`}
                            >
                                {result.ko ? 'KO garantido na faixa máxima' : 'Não garante KO'}
                            </p>
                            <p className="mt-2 text-xs text-slate-400">
                                {typeLabel(result.moveType)} · {result.category === 'physical' ? 'Físico' : 'Especial'}{' '}
                                · {result.power} BP · efetividade {result.effectiveness}x · STAB {result.stab}x
                            </p>
                            {result.notes.length > 0 ? (
                                <ul className="mt-2 space-y-1 text-xs text-slate-400">
                                    {result.notes.map((note) => (
                                        <li key={note}>· {note}</li>
                                    ))}
                                </ul>
                            ) : null}
                        </div>
                    ) : null}
                </section>
            </main>
        </AppLayout>
    );
}
