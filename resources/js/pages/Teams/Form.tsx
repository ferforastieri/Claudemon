import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import PokemonSprite from '../../components/PokemonSprite';
import { useStatus } from '../../lib/inertia';
import { titleCase } from '../../lib/pokemon';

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

interface PokemonOption {
    id: number;
    name: string;
}

interface Options {
    formats: string[];
    pokemon: PokemonOption[];
    moves: string[];
    items: string[];
    abilities: string[];
    natures: string[];
}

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

    function spriteFor(species: string) {
        return options.pokemon.find((pokemon) => pokemon.name.toLowerCase() === species.trim().toLowerCase()) ?? null;
    }

    return (
        <AppLayout active="/times">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/times" className="link text-sm font-semibold">
                    ← Voltar para as fichas
                </Link>

                <header className="mt-4 border-b-2 border-ink pb-5">
                    <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl">
                        {team ? team.name : 'Nova ficha de time'}
                    </h1>
                    <p className="mt-3 max-w-2xl text-sm leading-6 text-ink-soft">
                        Até seis Pokémon, quatro moves por slot e 508 EVs no total por Pokémon. O formato define os
                        limites e banimentos.
                    </p>
                </header>

                {status ? <p className="note mt-4 text-sm">{status}</p> : null}
                {Object.keys(errors).length > 0 ? (
                    <p role="alert" className="note mt-4 border-margin bg-margin/5 text-sm text-margin">
                        Revise os campos destacados antes de salvar.
                    </p>
                ) : null}

                <form onSubmit={submit} className="mt-5 space-y-5">
                    <section className="paper-sheet p-4 sm:p-5">
                        <h2 className="font-display text-2xl leading-none">Identificação</h2>
                        <div className="mt-3 grid gap-4 sm:grid-cols-2">
                            <label className="block">
                                <span className="t-label text-[0.6rem]">Nome do time</span>
                                <input
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    className="field mt-1"
                                    placeholder="Meu time"
                                    required
                                />
                                {errors.name ? (
                                    <span className="mt-1 block text-xs text-margin">{errors.name}</span>
                                ) : null}
                            </label>
                            <label className="block">
                                <span className="t-label text-[0.6rem]">Formato</span>
                                <select
                                    value={form.data.format}
                                    onChange={(event) => form.setData('format', event.target.value)}
                                    className="field mt-1"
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
                                    <span className="mt-1 block text-xs text-margin">{errors.format}</span>
                                ) : null}
                            </label>
                        </div>
                    </section>

                    <div className="space-y-5">
                        {form.data.slots.map((slot, index) => {
                            const sprite = spriteFor(slot.species);

                            return (
                                <section key={index} className="paper-sheet p-4 sm:p-5">
                                    <div className="flex items-start justify-between gap-3 border-b border-rule pb-3">
                                        <div className="flex items-center gap-3">
                                            <PokemonSprite
                                                id={sprite?.id ?? null}
                                                name={slot.species || 'desconhecido'}
                                                className="h-12 w-12"
                                                imageClassName="h-11 w-11"
                                            />
                                            <div>
                                                <p className="t-label text-[0.55rem]">Slot {index + 1}</p>
                                                <h2 className="font-display text-2xl leading-none">
                                                    {slot.species ? titleCase(slot.species) : 'Espécime vazio'}
                                                </h2>
                                            </div>
                                        </div>
                                        {form.data.slots.length > 1 ? (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    form.setData(
                                                        'slots',
                                                        form.data.slots.filter((_, current) => current !== index),
                                                    )
                                                }
                                                className="btn btn-danger px-2 text-xs"
                                            >
                                                Remover
                                            </button>
                                        ) : null}
                                    </div>

                                    <div className="mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                                        <label className="block">
                                            <span className="t-label text-[0.55rem]">Pokémon</span>
                                            <input
                                                list="pokemon-options"
                                                value={slot.species}
                                                onChange={(event) => patchSlot(index, { species: event.target.value })}
                                                className="field mt-1 text-sm"
                                                placeholder="pikachu"
                                                required
                                            />
                                            {errors[`slots.${index}.species`] ? (
                                                <span className="mt-1 block text-xs text-margin">
                                                    {errors[`slots.${index}.species`]}
                                                </span>
                                            ) : null}
                                        </label>
                                        <label className="block">
                                            <span className="t-label text-[0.55rem]">Habilidade</span>
                                            <input
                                                list="ability-options"
                                                value={slot.ability}
                                                onChange={(event) => patchSlot(index, { ability: event.target.value })}
                                                className="field mt-1 text-sm"
                                                required
                                            />
                                            {errors[`slots.${index}.ability`] ? (
                                                <span className="mt-1 block text-xs text-margin">
                                                    {errors[`slots.${index}.ability`]}
                                                </span>
                                            ) : null}
                                        </label>
                                        <label className="block">
                                            <span className="t-label text-[0.55rem]">Item</span>
                                            <input
                                                list="item-options"
                                                value={slot.item}
                                                onChange={(event) => patchSlot(index, { item: event.target.value })}
                                                className="field mt-1 text-sm"
                                                required
                                            />
                                            {errors[`slots.${index}.item`] ? (
                                                <span className="mt-1 block text-xs text-margin">
                                                    {errors[`slots.${index}.item`]}
                                                </span>
                                            ) : null}
                                        </label>
                                        <label className="block">
                                            <span className="t-label text-[0.55rem]">Natureza</span>
                                            <input
                                                list="nature-options"
                                                value={slot.nature}
                                                onChange={(event) => patchSlot(index, { nature: event.target.value })}
                                                className="field mt-1 text-sm"
                                                required
                                            />
                                            {errors[`slots.${index}.nature`] ? (
                                                <span className="mt-1 block text-xs text-margin">
                                                    {errors[`slots.${index}.nature`]}
                                                </span>
                                            ) : null}
                                        </label>
                                    </div>

                                    <div className="mt-3">
                                        <p className="t-label text-[0.55rem]">Moves (até 4)</p>
                                        <div className="mt-1 grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                                            {[0, 1, 2, 3].map((move) => (
                                                <input
                                                    key={move}
                                                    list="move-options"
                                                    value={slot.moves[move] ?? ''}
                                                    onChange={(event) => patchMove(index, move, event.target.value)}
                                                    className="field text-sm"
                                                    placeholder={move === 0 ? 'Move obrigatório' : 'Opcional'}
                                                />
                                            ))}
                                        </div>
                                        {errors[`slots.${index}.moves`] ? (
                                            <span className="mt-1 block text-xs text-margin">
                                                {errors[`slots.${index}.moves`]}
                                            </span>
                                        ) : null}
                                    </div>

                                    <div className="mt-3 grid gap-4 lg:grid-cols-2">
                                        <div>
                                            <p className="t-label text-[0.55rem]">EVs (0–252, total 508)</p>
                                            <div className="mt-1 grid grid-cols-3 gap-2">
                                                {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                                    <label key={stat} className="block">
                                                        <span className="font-mono text-[0.55rem] uppercase text-ink-soft">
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
                                                            className="field mt-0.5 text-sm"
                                                        />
                                                    </label>
                                                ))}
                                            </div>
                                            {errors[`slots.${index}.evs`] ? (
                                                <span className="mt-1 block text-xs text-margin">
                                                    {errors[`slots.${index}.evs`]}
                                                </span>
                                            ) : null}
                                        </div>
                                        <div>
                                            <p className="t-label text-[0.55rem]">IVs (0–31)</p>
                                            <div className="mt-1 grid grid-cols-3 gap-2">
                                                {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                                    <label key={stat} className="block">
                                                        <span className="font-mono text-[0.55rem] uppercase text-ink-soft">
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
                                                            className="field mt-0.5 text-sm"
                                                        />
                                                    </label>
                                                ))}
                                            </div>
                                        </div>
                                    </div>
                                </section>
                            );
                        })}
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-3 border-t-2 border-ink pt-4">
                        <button
                            type="button"
                            onClick={() => form.setData('slots', [...form.data.slots, blankSlot()])}
                            disabled={form.data.slots.length >= 6}
                            className="btn"
                        >
                            Adicionar Pokémon
                        </button>
                        <button type="submit" disabled={form.processing} className="btn btn-primary">
                            {form.processing ? 'Salvando...' : team ? 'Salvar alterações' : 'Criar time'}
                        </button>
                    </div>
                </form>

                <datalist id="pokemon-options">
                    {options.pokemon.map((pokemon) => (
                        <option key={pokemon.id} value={pokemon.name} />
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
