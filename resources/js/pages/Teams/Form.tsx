import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import { useStatus } from '../../lib/inertia';

interface Spread {
    hp: number;
    atk: number;
    def: number;
    spa: number;
    spd: number;
    spe: number;
}

interface Slot {
    species: string;
    ability: string;
    item: string;
    nature: string;
    moves: string[];
    evs: Spread;
    ivs: Spread;
}

interface Team {
    id: number;
    name: string;
    format: string;
    publicToken: string;
    slots: Slot[];
}

interface Options {
    formats: string[];
    pokemon: string[];
    moves: string[];
    items: string[];
    abilities: string[];
    natures: string[];
}

const inputClass =
    'w-full rounded-xl border border-white/10 bg-[#070b12]/70 px-3 py-2 text-sm text-white outline-none placeholder:text-slate-600 focus:border-emerald-300/50';

const zeroSpread = (): Spread => ({ hp: 0, atk: 0, def: 0, spa: 0, spd: 0, spe: 0 });
const maxIvs = (): Spread => ({ hp: 31, atk: 31, def: 31, spa: 31, spd: 31, spe: 31 });
const blankSlot = (): Slot => ({
    species: '',
    ability: '',
    item: '',
    nature: '',
    moves: [''],
    evs: zeroSpread(),
    ivs: maxIvs(),
});

export default function TeamForm({ options, team }: { options: Options; team: Team | null }) {
    const status = useStatus();
    const form = useForm({
        name: team?.name ?? '',
        format: team?.format ?? options.formats[0] ?? '',
        slots: team?.slots.length ? team.slots : [blankSlot()],
    });
    const errors = form.errors as Record<string, string | undefined>;

    function patchSlot(index: number, patch: Partial<Slot>) {
        form.setData(
            'slots',
            form.data.slots.map((slot, current) => (current === index ? { ...slot, ...patch } : slot)),
        );
    }

    function patchEv(index: number, stat: keyof Spread, value: number) {
        const slot = form.data.slots[index];
        patchSlot(index, { evs: { ...slot.evs, [stat]: value } });
    }

    function patchIv(index: number, stat: keyof Spread, value: number) {
        const slot = form.data.slots[index];
        patchSlot(index, { ivs: { ...slot.ivs, [stat]: value } });
    }

    function patchMove(index: number, move: number, value: string) {
        const slot = form.data.slots[index];
        const moves = [...slot.moves];
        moves[move] = value;
        patchSlot(index, { moves });
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        if (team) {
            form.put(`/times/${team.id}`, { preserveScroll: true });
        } else {
            form.post('/times');
        }
    }

    return (
        <AppLayout>
            <main className="mx-auto max-w-6xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href="/times" className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para meus times
                </Link>

                <div className="mt-4">
                    <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">
                        {team ? 'Editar time' : 'Novo time'}
                    </p>
                    <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">
                        {team ? team.name : 'Monte seu time'}
                    </h1>
                    <p className="mt-2 text-sm text-slate-400">
                        Até seis Pokémon, quatro moves por slot e 508 EVs no total por Pokémon.
                    </p>
                </div>

                {status ? <p className="mt-4 text-sm text-emerald-200">{status}</p> : null}
                {Object.keys(errors).length > 0 ? (
                    <p
                        role="alert"
                        className="mt-4 rounded-2xl border border-rose-300/20 bg-rose-400/10 px-4 py-3 text-sm text-rose-100"
                    >
                        Revise os campos destacados antes de salvar.
                    </p>
                ) : null}

                <form onSubmit={submit} className="mt-6 space-y-5">
                    <div className="grid gap-4 rounded-3xl border border-white/10 bg-white/[0.03] p-5 sm:grid-cols-2">
                        <label className="block">
                            <span className="text-xs font-semibold tracking-wide text-slate-300 uppercase">Nome</span>
                            <input
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                className={`${inputClass} mt-1.5`}
                                placeholder="Meu time"
                                required
                            />
                            {errors.name ? (
                                <span className="mt-1 block text-xs text-rose-300">{errors.name}</span>
                            ) : null}
                        </label>
                        <label className="block">
                            <span className="text-xs font-semibold tracking-wide text-slate-300 uppercase">
                                Formato
                            </span>
                            <select
                                value={form.data.format}
                                onChange={(event) => form.setData('format', event.target.value)}
                                className={`${inputClass} mt-1.5`}
                                required
                            >
                                <option value="">Selecione</option>
                                {options.formats.map((format) => (
                                    <option key={format} value={format}>
                                        {format}
                                    </option>
                                ))}
                            </select>
                            {errors.format ? (
                                <span className="mt-1 block text-xs text-rose-300">{errors.format}</span>
                            ) : null}
                        </label>
                    </div>

                    <div className="space-y-5">
                        {form.data.slots.map((slot, index) => (
                            <section key={index} className="rounded-3xl border border-white/10 bg-white/[0.02] p-5">
                                <div className="flex items-center justify-between gap-3">
                                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                        Slot {index + 1}
                                    </h2>
                                    {form.data.slots.length > 1 ? (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                form.setData(
                                                    'slots',
                                                    form.data.slots.filter((_, current) => current !== index),
                                                )
                                            }
                                            className="text-xs font-semibold text-rose-300 hover:text-rose-200"
                                        >
                                            Remover
                                        </button>
                                    ) : null}
                                </div>

                                <div className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                                    <label className="block">
                                        <span className="text-xs text-slate-400">Pokémon</span>
                                        <input
                                            list="pokemon-options"
                                            value={slot.species}
                                            onChange={(event) => patchSlot(index, { species: event.target.value })}
                                            className={`${inputClass} mt-1`}
                                            placeholder="pikachu"
                                            required
                                        />
                                        {errors[`slots.${index}.species`] ? (
                                            <span className="mt-1 block text-xs text-rose-300">
                                                {errors[`slots.${index}.species`]}
                                            </span>
                                        ) : null}
                                    </label>
                                    <label className="block">
                                        <span className="text-xs text-slate-400">Habilidade</span>
                                        <input
                                            list="ability-options"
                                            value={slot.ability}
                                            onChange={(event) => patchSlot(index, { ability: event.target.value })}
                                            className={`${inputClass} mt-1`}
                                            required
                                        />
                                        {errors[`slots.${index}.ability`] ? (
                                            <span className="mt-1 block text-xs text-rose-300">
                                                {errors[`slots.${index}.ability`]}
                                            </span>
                                        ) : null}
                                    </label>
                                    <label className="block">
                                        <span className="text-xs text-slate-400">Item</span>
                                        <input
                                            list="item-options"
                                            value={slot.item}
                                            onChange={(event) => patchSlot(index, { item: event.target.value })}
                                            className={`${inputClass} mt-1`}
                                            required
                                        />
                                        {errors[`slots.${index}.item`] ? (
                                            <span className="mt-1 block text-xs text-rose-300">
                                                {errors[`slots.${index}.item`]}
                                            </span>
                                        ) : null}
                                    </label>
                                    <label className="block">
                                        <span className="text-xs text-slate-400">Natureza</span>
                                        <input
                                            list="nature-options"
                                            value={slot.nature}
                                            onChange={(event) => patchSlot(index, { nature: event.target.value })}
                                            className={`${inputClass} mt-1`}
                                            required
                                        />
                                        {errors[`slots.${index}.nature`] ? (
                                            <span className="mt-1 block text-xs text-rose-300">
                                                {errors[`slots.${index}.nature`]}
                                            </span>
                                        ) : null}
                                    </label>
                                </div>

                                <div className="mt-4">
                                    <p className="text-xs text-slate-400">Moves (até 4)</p>
                                    <div className="mt-2 grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                                        {[0, 1, 2, 3].map((move) => (
                                            <input
                                                key={move}
                                                list="move-options"
                                                value={slot.moves[move] ?? ''}
                                                onChange={(event) => patchMove(index, move, event.target.value)}
                                                className={inputClass}
                                                placeholder={move === 0 ? 'Move obrigatório' : 'Opcional'}
                                            />
                                        ))}
                                    </div>
                                    {errors[`slots.${index}.moves`] ? (
                                        <span className="mt-1 block text-xs text-rose-300">
                                            {errors[`slots.${index}.moves`]}
                                        </span>
                                    ) : null}
                                </div>

                                <div className="mt-4 grid gap-4 lg:grid-cols-2">
                                    <div>
                                        <p className="text-xs text-slate-400">EVs (0–252, total 508)</p>
                                        <div className="mt-2 grid grid-cols-3 gap-2">
                                            {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                                <label key={stat} className="block">
                                                    <span className="text-[0.65rem] uppercase text-slate-500">
                                                        {stat}
                                                    </span>
                                                    <input
                                                        type="number"
                                                        min={0}
                                                        max={252}
                                                        value={slot.evs[stat]}
                                                        onChange={(event) =>
                                                            patchEv(index, stat, Number(event.target.value) || 0)
                                                        }
                                                        className={inputClass}
                                                    />
                                                </label>
                                            ))}
                                        </div>
                                        {errors[`slots.${index}.evs`] ? (
                                            <span className="mt-1 block text-xs text-rose-300">
                                                {errors[`slots.${index}.evs`]}
                                            </span>
                                        ) : null}
                                    </div>
                                    <div>
                                        <p className="text-xs text-slate-400">IVs (0–31)</p>
                                        <div className="mt-2 grid grid-cols-3 gap-2">
                                            {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                                <label key={stat} className="block">
                                                    <span className="text-[0.65rem] uppercase text-slate-500">
                                                        {stat}
                                                    </span>
                                                    <input
                                                        type="number"
                                                        min={0}
                                                        max={31}
                                                        value={slot.ivs[stat]}
                                                        onChange={(event) =>
                                                            patchIv(index, stat, Number(event.target.value) || 0)
                                                        }
                                                        className={inputClass}
                                                    />
                                                </label>
                                            ))}
                                        </div>
                                    </div>
                                </div>
                            </section>
                        ))}
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <button
                            type="button"
                            onClick={() => form.setData('slots', [...form.data.slots, blankSlot()])}
                            disabled={form.data.slots.length >= 6}
                            className="rounded-full border border-white/10 px-4 py-2 text-sm font-semibold text-slate-200 transition hover:border-emerald-300/40 hover:text-white disabled:opacity-50"
                        >
                            Adicionar Pokémon
                        </button>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="rounded-full bg-emerald-400 px-6 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:opacity-60"
                        >
                            {form.processing ? 'Salvando...' : team ? 'Salvar alterações' : 'Criar time'}
                        </button>
                    </div>
                </form>

                <datalist id="pokemon-options">
                    {options.pokemon.map((pokemon) => (
                        <option key={pokemon} value={pokemon} />
                    ))}
                </datalist>
                <datalist id="move-options">
                    {options.moves.map((move) => (
                        <option key={move} value={move} />
                    ))}
                </datalist>
                <datalist id="item-options">
                    {options.items.map((item) => (
                        <option key={item} value={item} />
                    ))}
                </datalist>
                <datalist id="ability-options">
                    {options.abilities.map((ability) => (
                        <option key={ability} value={ability} />
                    ))}
                </datalist>
                <datalist id="nature-options">
                    {options.natures.map((nature) => (
                        <option key={nature} value={nature} />
                    ))}
                </datalist>
            </main>
        </AppLayout>
    );
}
