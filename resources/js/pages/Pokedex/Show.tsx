import { Link } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../components/AppLayout';
import TypeBadge from '../../components/TypeBadge';
import { pokemonNumber, statLabel, statPercent, titleCase } from '../../lib/pokemon';
import type { PokemonDetail } from '../../types/pokemon';

interface Props {
    pokemon: PokemonDetail;
}

function statTone(value: number): string {
    if (value >= 110) {
        return 'bg-emerald-400';
    }

    if (value >= 70) {
        return 'bg-yellow-300';
    }

    return 'bg-rose-400';
}

export default function PokedexShow({ pokemon }: Props) {
    const [shiny, setShiny] = useState(false);
    const image = shiny && pokemon.shinyImage ? pokemon.shinyImage : pokemon.image;

    return (
        <AppLayout active="/pokedex">
            <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href="/pokedex" className="text-sm font-semibold text-emerald-300 hover:text-emerald-200">
                    ← Voltar para a Pokédex
                </Link>

                <div className="mt-6 grid gap-8 lg:grid-cols-[0.9fr_1.1fr]">
                    <section className="relative overflow-hidden rounded-[2rem] border border-white/10 bg-gradient-to-b from-emerald-400/[0.08] to-white/[0.02] p-6 sm:p-8">
                        <div
                            aria-hidden
                            className="absolute inset-x-10 top-12 h-56 rounded-full bg-emerald-300/10 blur-3xl"
                        />
                        <div className="relative flex items-center justify-between text-sm text-slate-400">
                            <span className="font-mono">{pokemonNumber(pokemon.id)}</span>
                            {pokemon.shinyImage ? (
                                <button
                                    type="button"
                                    onClick={() => setShiny((current) => !current)}
                                    className={`rounded-full border px-3 py-1.5 text-xs font-semibold transition ${
                                        shiny
                                            ? 'border-yellow-200/40 bg-yellow-200/10 text-yellow-100'
                                            : 'border-white/10 text-slate-300 hover:text-white'
                                    }`}
                                >
                                    ✦ shiny
                                </button>
                            ) : null}
                        </div>
                        <div className="relative mt-4 grid h-72 place-items-center sm:h-96">
                            <img
                                src={image}
                                alt={pokemon.name}
                                className="h-full w-full object-contain drop-shadow-[0_30px_40px_rgba(0,0,0,0.55)]"
                            />
                        </div>
                    </section>

                    <section>
                        <div className="flex flex-wrap items-center gap-3">
                            <h1 className="text-4xl font-semibold tracking-tight text-white sm:text-5xl">
                                {titleCase(pokemon.name)}
                            </h1>
                            <div className="flex flex-wrap gap-2">
                                {pokemon.types.map((type) => (
                                    <TypeBadge key={type} type={type} />
                                ))}
                            </div>
                        </div>

                        {pokemon.genus ? <p className="mt-2 text-sm text-emerald-300">{pokemon.genus}</p> : null}

                        {pokemon.flavorText ? (
                            <p className="mt-5 max-w-2xl text-sm leading-relaxed text-slate-300">
                                {pokemon.flavorText}
                            </p>
                        ) : null}

                        <dl className="mt-7 grid grid-cols-3 gap-3">
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Altura</dt>
                                <dd className="mt-1 text-lg font-semibold text-white">
                                    {pokemon.heightM.toLocaleString('pt-BR')} m
                                </dd>
                            </div>
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Peso</dt>
                                <dd className="mt-1 text-lg font-semibold text-white">
                                    {pokemon.weightKg.toLocaleString('pt-BR')} kg
                                </dd>
                            </div>
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Exp. base</dt>
                                <dd className="mt-1 text-lg font-semibold text-white">
                                    {pokemon.baseExperience ?? '—'}
                                </dd>
                            </div>
                        </dl>

                        <div className="mt-8">
                            <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                Habilidades
                            </h2>
                            <div className="mt-3 flex flex-wrap gap-2">
                                {pokemon.abilities.map((ability) => (
                                    <span
                                        key={ability.name}
                                        className="rounded-full border border-white/10 bg-white/[0.03] px-3 py-1.5 text-sm text-slate-200"
                                    >
                                        {titleCase(ability.name)}
                                        {ability.isHidden ? (
                                            <span className="ml-2 text-[0.65rem] font-semibold tracking-wide text-yellow-200 uppercase">
                                                oculta
                                            </span>
                                        ) : null}
                                    </span>
                                ))}
                            </div>
                        </div>

                        <div className="mt-8">
                            <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                Estatísticas base
                            </h2>
                            <div className="mt-4 space-y-3">
                                {pokemon.stats.map((stat) => (
                                    <div
                                        key={stat.name}
                                        className="grid grid-cols-[7.5rem_1fr_2.5rem] items-center gap-3"
                                    >
                                        <span className="text-sm text-slate-400">{statLabel(stat.name)}</span>
                                        <div className="h-2 overflow-hidden rounded-full bg-white/10">
                                            <div
                                                className={`h-full rounded-full ${statTone(stat.value)}`}
                                                style={{ width: `${statPercent(stat.value)}%` }}
                                            />
                                        </div>
                                        <span className="text-right text-sm font-semibold text-white">
                                            {stat.value}
                                        </span>
                                    </div>
                                ))}
                            </div>
                        </div>
                    </section>
                </div>
            </main>
        </AppLayout>
    );
}
