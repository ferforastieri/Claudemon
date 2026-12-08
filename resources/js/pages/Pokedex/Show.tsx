import { Link } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../components/AppLayout';
import PokedexSprite from '../../components/pokedex/PokedexSprite';
import { PokedexBack, PokedexPage, PokedexTypes } from '../../components/pokedex/PokedexChrome';
import { pokemonNumber, statLabel, statPercent, titleCase } from '../../lib/pokemon';
import type { PokemonDetail } from '../../types/pokemon';

interface Props {
    pokemon: PokemonDetail;
}

export default function PokedexShow({ pokemon }: Props) {
    const [shiny, setShiny] = useState(false);
    const number = pokemonNumber(pokemon.id);

    return (
        <AppLayout active="/pokedex">
            <PokedexPage
                title={titleCase(pokemon.name).toUpperCase()}
                kicker="POKéDEX · FICHA DE ESPÉCIME"
                meta={number}
            >
                <PokedexBack href="/pokedex">Voltar ao índice</PokedexBack>

                <div className="dex-card-hero">
                    <div>
                        <div className="dex-panel dex-card-figure">
                            <div className="dex-spread" style={{ marginBottom: 6 }}>
                                <span className="dex-meta">{number}</span>
                                {pokemon.shinyImage ? (
                                    <button
                                        type="button"
                                        onClick={() => setShiny((current) => !current)}
                                        aria-pressed={shiny}
                                        className="dex-btn"
                                    >
                                        <span className={`dex-chip ${shiny ? 'dex-chip-ok' : ''}`}>SHINY</span>
                                    </button>
                                ) : null}
                            </div>
                            <div
                                style={{
                                    display: 'grid',
                                    placeItems: 'center',
                                    background: '#e7f3e4',
                                    border: '2px solid #c8d8cb',
                                    borderRadius: 10,
                                    padding: 10,
                                    minHeight: 200,
                                }}
                            >
                                <PokedexSprite
                                    id={pokemon.id}
                                    name={pokemon.name}
                                    decorative={false}
                                    loading="eager"
                                    className="dex-sprite dex-sprite-lg"
                                />
                            </div>
                            <p className="dex-meta" style={{ marginTop: 6 }}>
                                SPRITE LOCAL · POKéAPI
                            </p>
                        </div>
                        <p className="dex-note">
                            Dados de altura, peso, habilidades e estatísticas vêm da PokéAPI. O sprite usa o arquivo
                            local quando disponível e cai no placeholder se a rede falhar.
                        </p>
                    </div>

                    <article className="dex-panel">
                        <div className="dex-inline" style={{ marginBottom: 8 }}>
                            <PokedexTypes types={pokemon.types} />
                            {pokemon.genus ? <span className="dex-chip">{pokemon.genus}</span> : null}
                        </div>

                        {pokemon.flavorText ? (
                            <>
                                <p className="dex-meta" style={{ margin: '8px 0 0' }}>
                                    TEXTO ORIGINAL DA POKéAPI
                                </p>
                                <p className="dex-prose" style={{ marginTop: 2 }}>
                                    {pokemon.flavorText}
                                </p>
                            </>
                        ) : null}

                        <div className="dex-grid dex-grid-2" style={{ marginTop: 12 }}>
                            <div>
                                <h2 className="dex-section-title">MEDIDAS</h2>
                                <dl className="dex-dl" style={{ marginTop: 6 }}>
                                    <dt>ALTURA</dt>
                                    <dd>{pokemon.heightM.toLocaleString('pt-BR')} m</dd>
                                    <dt>PESO</dt>
                                    <dd>{pokemon.weightKg.toLocaleString('pt-BR')} kg</dd>
                                    <dt>EXP. BASE</dt>
                                    <dd>{pokemon.baseExperience ?? '—'}</dd>
                                </dl>
                            </div>
                            <div>
                                <h2 className="dex-section-title">HABILIDADES</h2>
                                <ul className="dex-list" style={{ marginTop: 6 }}>
                                    {pokemon.abilities.map((ability) => (
                                        <li
                                            key={ability.name}
                                            className="dex-row"
                                            style={{ gridTemplateColumns: 'minmax(0, 1fr) auto' }}
                                        >
                                            <span className="dex-row-sub">{titleCase(ability.name)}</span>
                                            {ability.isHidden ? <span className="dex-chip">OCULTA</span> : null}
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        </div>

                        <h2 className="dex-section-title" style={{ marginTop: 14 }}>
                            ESTATÍSTICAS BASE
                        </h2>
                        <div style={{ marginTop: 6 }}>
                            {pokemon.stats.map((stat) => (
                                <div key={stat.name} className="dex-stat-row">
                                    <span>{statLabel(stat.name)}</span>
                                    <span className="dex-stat-track" aria-hidden>
                                        <span
                                            className="dex-stat-bar"
                                            style={{ width: `${statPercent(stat.value)}%` }}
                                        />
                                    </span>
                                    <strong>{stat.value}</strong>
                                </div>
                            ))}
                        </div>

                        <div className="dex-inline" style={{ marginTop: 14 }}>
                            <Link href="/pokedex" className="dex-btn dex-btn-a">
                                <span className="dex-face">A</span>
                                VOLTAR AO ÍNDICE
                            </Link>
                            <Link href="/buscar" className="dex-btn">
                                BUSCAR OUTRO
                            </Link>
                        </div>
                    </article>
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
