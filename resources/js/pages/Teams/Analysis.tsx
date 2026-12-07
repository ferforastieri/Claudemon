import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import PokemonSprite from '../../components/PokemonSprite';
import { titleCase, typeLabel } from '../../lib/pokemon';
import { useStatus } from '../../lib/inertia';

interface Team {
    id: number;
    name: string;
    format: string;
    publicToken: string;
    slots: {
        slot: number;
        species: string;
        pokemonId?: number | null;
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
    pokemonId: number | null;
    types: string[];
    weaknesses: string[];
    resistances: string[];
    immunities: string[];
    speed: number;
    offensiveCoverage: string[];
}

interface Analysis {
    slots: SlotAnalysis[];
    speedTiers: { species: string; pokemonId: number | null; speed: number }[];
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

interface PokemonOption {
    id: number;
    name: string;
}

function typeList(types: string[], tone: string) {
    if (types.length === 0) {
        return <span className="text-xs text-ink-faint">Nenhum</span>;
    }

    return (
        <div className="flex flex-wrap gap-x-3 gap-y-1">
            {types.map((type) => (
                <span key={type} className={`border-b pb-0.5 text-xs font-semibold ${tone}`}>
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
    pokemon: PokemonOption[];
    result: DamageResult | null;
}) {
    const status = useStatus();
    const form = useForm({
        slot: team.slots[0]?.slot ?? 0,
        move_name: team.slots[0]?.moves[0] ?? '',
        defender: pokemon[0]?.name ?? '',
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
        <AppLayout active="/times">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href={`/times/${team.id}`} className="link text-sm font-semibold">
                    ← Voltar para a ficha do time
                </Link>

                <header className="mt-4 border-b-2 border-ink pb-5">
                    <p className="t-label text-[0.58rem]">{team.format} · análise de campo</p>
                    <h1 className="font-display mt-1 text-5xl leading-[0.9] sm:text-6xl">{team.name}</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Fraquezas, resistências, cobertura, velocidade e um cálculo determinístico de dano. Sem RNG.
                    </p>
                </header>

                {status ? <p className="note mt-4 text-sm">{status}</p> : null}

                <section className="mt-6 grid gap-4 md:grid-cols-2" aria-label="Análise por espécime">
                    {analysis.slots.map((slot) => (
                        <article key={slot.slot} className="paper-sheet p-4">
                            <div className="flex items-start gap-3 border-b border-rule pb-2">
                                <PokemonSprite
                                    id={slot.pokemonId}
                                    name={slot.species}
                                    className="h-14 w-14"
                                    imageClassName="h-12 w-12"
                                />
                                <div className="min-w-0 flex-1">
                                    <h2 className="font-display truncate text-2xl leading-none">
                                        {titleCase(slot.species)}
                                    </h2>
                                    <p className="t-label mt-1 text-[0.55rem]">{slot.speed} Spe</p>
                                </div>
                            </div>
                            <div className="mt-2">{typeList(slot.types, 'border-ink/40 text-ink')}</div>

                            <div className="mt-3 space-y-3 text-sm">
                                <div>
                                    <p className="t-label text-[0.55rem] text-margin">Fraquezas</p>
                                    <div className="mt-1">
                                        {typeList(slot.weaknesses, 'border-margin/40 text-margin')}
                                    </div>
                                </div>
                                <div>
                                    <p className="t-label text-[0.55rem]">Resistências</p>
                                    <div className="mt-1">
                                        {typeList(slot.resistances, 'border-ink/30 text-ink-soft')}
                                    </div>
                                </div>
                                <div>
                                    <p className="t-label text-[0.55rem]">Imunidades</p>
                                    <div className="mt-1">
                                        {typeList(slot.immunities, 'border-rule text-ink-faint')}
                                    </div>
                                </div>
                                <div>
                                    <p className="t-label text-[0.55rem]">Cobertura ofensiva</p>
                                    <div className="mt-1">
                                        {typeList(slot.offensiveCoverage, 'border-combusken/50 text-combusken-ink')}
                                    </div>
                                </div>
                            </div>
                        </article>
                    ))}
                </section>

                <section className="mt-6 grid gap-5 md:grid-cols-2">
                    <div>
                        <h2 className="font-display text-3xl leading-none">Velocidade</h2>
                        <ol className="mt-2 border-t border-rule">
                            {analysis.speedTiers.map((tier, index) => (
                                <li
                                    key={tier.species}
                                    className="flex items-center gap-2 border-b border-rule py-1.5 text-sm"
                                >
                                    <span className="font-mono text-xs text-ink-faint">{index + 1}.</span>
                                    <PokemonSprite
                                        id={tier.pokemonId}
                                        name={tier.species}
                                        className="h-8 w-8"
                                        imageClassName="h-7 w-7"
                                    />
                                    <span className="flex-1">{titleCase(tier.species)}</span>
                                    <span className="font-mono font-semibold tabular-nums">{tier.speed}</span>
                                </li>
                            ))}
                        </ol>
                    </div>
                    <div>
                        <h2 className="font-display text-3xl leading-none">Cobertura do time</h2>
                        <div className="mt-2 border-t border-rule pt-2">
                            {typeList(analysis.coverage, 'border-combusken/50 text-combusken-ink')}
                        </div>
                    </div>
                </section>

                <section className="mt-8">
                    <h2 className="font-display text-3xl leading-none">Calculadora de dano</h2>
                    <p className="mt-1 text-sm text-ink-soft">
                        Determinística, sem RNG. Usa nível 100 e stats do time.
                    </p>

                    <form onSubmit={submit} className="mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                        <label className="block">
                            <span className="t-label text-[0.55rem]">Atacante</span>
                            <select
                                value={form.data.slot}
                                onChange={(event) => {
                                    const slot = Number(event.target.value);
                                    const next = team.slots.find((item) => item.slot === slot);
                                    form.setData('slot', slot);
                                    form.setData('move_name', next?.moves[0] ?? '');
                                }}
                                className="field mt-1 text-sm"
                            >
                                {team.slots.map((slot) => (
                                    <option key={slot.slot} value={slot.slot}>
                                        {slot.species}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="t-label text-[0.55rem]">Move</span>
                            <select
                                value={form.data.move_name}
                                onChange={(event) => form.setData('move_name', event.target.value)}
                                className="field mt-1 text-sm"
                            >
                                {(selectedSlot?.moves ?? []).map((move) => (
                                    <option key={move} value={move}>
                                        {move}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="t-label text-[0.55rem]">Defensor</span>
                            <select
                                value={form.data.defender}
                                onChange={(event) => form.setData('defender', event.target.value)}
                                className="field mt-1 text-sm"
                            >
                                {pokemon.map((item) => (
                                    <option key={item.id} value={item.name}>
                                        {item.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="block">
                            <span className="t-label text-[0.55rem]">Clima</span>
                            <select
                                value={form.data.weather}
                                onChange={(event) => form.setData('weather', event.target.value)}
                                className="field mt-1 text-sm"
                            >
                                <option value="none">Nenhum</option>
                                <option value="sun">Sol</option>
                                <option value="rain">Chuva</option>
                                <option value="sand">Areia</option>
                                <option value="snow">Neve</option>
                            </select>
                        </label>
                        <label className="block">
                            <span className="t-label text-[0.55rem]">Terreno</span>
                            <select
                                value={form.data.terrain}
                                onChange={(event) => form.setData('terrain', event.target.value)}
                                className="field mt-1 text-sm"
                            >
                                <option value="none">Nenhum</option>
                                <option value="electric">Elétrico</option>
                                <option value="grassy">Grama</option>
                                <option value="psychic">Psíquico</option>
                                <option value="misty">Névoa</option>
                            </select>
                        </label>
                        <label className="flex items-end gap-2 pb-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.critical}
                                onChange={(event) => form.setData('critical', event.target.checked)}
                                className="h-4 w-4 accent-combusken"
                            />
                            Crítico
                        </label>
                        <button type="submit" disabled={form.processing} className="btn btn-primary">
                            {form.processing ? 'Calculando...' : 'Calcular dano'}
                        </button>
                    </form>

                    {result ? (
                        <div className="note mt-4">
                            <p className="t-label text-[0.55rem]">Resultado</p>
                            <p className="mt-1 font-display text-2xl leading-tight">
                                {result.attacker} · {result.moveName} → {result.defender}
                            </p>
                            <p className="mt-1 font-mono text-xl font-semibold tabular-nums">
                                {result.damageMin}–{result.damageMax} de {result.defenderHp} HP (
                                {result.percentMin.toFixed(1)}–{result.percentMax.toFixed(1)}%)
                            </p>
                            <p className={`mt-1 text-sm font-semibold ${result.ko ? 'text-margin' : 'text-ink-soft'}`}>
                                {result.ko ? 'KO garantido na faixa máxima' : 'Não garante KO'}
                            </p>
                            <p className="mt-1 text-xs text-ink-soft">
                                {typeLabel(result.moveType)} · {result.category === 'physical' ? 'Físico' : 'Especial'}{' '}
                                · {result.power} BP · efetividade {result.effectiveness}x · STAB {result.stab}x
                            </p>
                            {result.notes.length > 0 ? (
                                <ul className="mt-2 space-y-1 text-xs text-ink-soft">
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
