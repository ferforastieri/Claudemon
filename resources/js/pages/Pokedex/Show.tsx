import { Link } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../components/AppLayout';
import PokemonSprite from '../../components/PokemonSprite';
import TypeBadge from '../../components/TypeBadge';
import { pokemonNumber, statLabel, statPercent, titleCase } from '../../lib/pokemon';
import type { PokemonDetail } from '../../types/pokemon';

interface Props {
    pokemon: PokemonDetail;
}

export default function PokedexShow({ pokemon }: Props) {
    const [shiny, setShiny] = useState(false);

    return (
        <AppLayout active="/pokedex">
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/pokedex" className="link text-sm font-semibold">
                    ← Voltar ao índice
                </Link>

                <div className="mt-5 grid grid-cols-1 gap-8 lg:grid-cols-[24rem_minmax(0,1fr)]">
                    <div>
                        <figure className="specimen relative p-4 pb-3">
                            <span aria-hidden className="tape -top-3 left-1/2 -translate-x-1/2 rotate-[-2deg]" />
                            <div className="flex items-start justify-between gap-3">
                                <p className="t-label text-[0.6rem]">{pokemonNumber(pokemon.id)}</p>
                                {pokemon.shinyImage ? (
                                    <button
                                        type="button"
                                        onClick={() => setShiny((current) => !current)}
                                        aria-pressed={shiny}
                                        className={`stamp cursor-pointer ${shiny ? 'bg-torchic-soft/50' : 'opacity-70'}`}
                                    >
                                        shiny
                                    </button>
                                ) : null}
                            </div>

                            <div className="mt-3 grid min-h-[15rem] place-items-center bg-paper-light">
                                <PokemonSprite
                                    id={pokemon.id}
                                    name={pokemon.name}
                                    shiny={shiny}
                                    decorative={false}
                                    className="h-56 w-56"
                                    imageClassName="h-52 w-52"
                                />
                            </div>
                            <figcaption className="t-label mt-2 flex items-center justify-between text-[0.56rem]">
                                <span>Espécime catalogado</span>
                                <span>PokéAPI</span>
                            </figcaption>
                        </figure>

                        <div className="mt-3 flex items-center gap-3 border-t border-rule pt-3">
                            <img
                                src="/brand/257-pixel.png"
                                alt=""
                                aria-hidden
                                className="sprite-pixel h-10 w-10 object-contain"
                            />
                            <p className="text-xs leading-5 text-ink-soft">
                                Ficha do arquivo Blaziken. Dados de altura, peso, habilidades e stats vêm da PokéAPI.
                            </p>
                        </div>
                    </div>

                    <article>
                        <div className="flex flex-wrap items-end gap-3">
                            <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl lg:text-7xl">
                                {titleCase(pokemon.name)}
                            </h1>
                            <div className="mb-1 flex flex-wrap gap-1.5">
                                {pokemon.types.map((type) => (
                                    <TypeBadge key={type} type={type} />
                                ))}
                            </div>
                        </div>

                        {pokemon.genus ? (
                            <p className="font-display mt-2 text-xl italic text-ink-soft">{pokemon.genus}</p>
                        ) : null}

                        {pokemon.flavorText ? (
                            <p className="mt-4 max-w-2xl text-[0.95rem] leading-7 text-ink">{pokemon.flavorText}</p>
                        ) : null}

                        <table className="mt-6 w-full max-w-xl border-collapse text-sm">
                            <caption className="sr-only">Medidas e experiência base de {pokemon.name}</caption>
                            <tbody>
                                <tr className="border-b border-rule">
                                    <th
                                        scope="row"
                                        className="py-2 text-left font-mono text-[0.62rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                    >
                                        Altura
                                    </th>
                                    <td className="py-2 text-right font-mono tabular-nums">
                                        {pokemon.heightM.toLocaleString('pt-BR')} m
                                    </td>
                                </tr>
                                <tr className="border-b border-rule">
                                    <th
                                        scope="row"
                                        className="py-2 text-left font-mono text-[0.62rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                    >
                                        Peso
                                    </th>
                                    <td className="py-2 text-right font-mono tabular-nums">
                                        {pokemon.weightKg.toLocaleString('pt-BR')} kg
                                    </td>
                                </tr>
                                <tr className="border-b border-rule">
                                    <th
                                        scope="row"
                                        className="py-2 text-left font-mono text-[0.62rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                    >
                                        Experiência base
                                    </th>
                                    <td className="py-2 text-right font-mono tabular-nums">
                                        {pokemon.baseExperience ?? '—'}
                                    </td>
                                </tr>
                            </tbody>
                        </table>

                        <h2 className="font-display mt-7 text-3xl leading-none">Habilidades</h2>
                        <ul className="mt-2 max-w-xl border-t border-rule">
                            {pokemon.abilities.map((ability) => (
                                <li
                                    key={ability.name}
                                    className="flex items-baseline justify-between gap-3 border-b border-rule py-1.5 text-sm"
                                >
                                    <span>{titleCase(ability.name)}</span>
                                    {ability.isHidden ? <span className="t-label text-[0.55rem]">oculta</span> : null}
                                </li>
                            ))}
                        </ul>

                        <h2 className="font-display mt-7 text-3xl leading-none">Estatísticas base</h2>
                        <div className="mt-2 max-w-xl border-t border-rule">
                            {pokemon.stats.map((stat) => (
                                <div
                                    key={stat.name}
                                    className="grid grid-cols-[7.5rem_minmax(0,1fr)_2.5rem] items-center gap-3 border-b border-rule py-1.5"
                                >
                                    <span className="text-sm text-ink-soft">{statLabel(stat.name)}</span>
                                    <span className="h-[7px] bg-rule/50" aria-hidden>
                                        <span
                                            className="ink-bar block"
                                            style={{ width: `${statPercent(stat.value)}%` }}
                                        />
                                    </span>
                                    <span className="font-mono text-right text-sm font-semibold tabular-nums">
                                        {stat.value}
                                    </span>
                                </div>
                            ))}
                        </div>
                    </article>
                </div>
            </main>
        </AppLayout>
    );
}
