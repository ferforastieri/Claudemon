import { titleCase } from '../lib/pokemon';
import PokedexSprite from './pokedex/PokedexSprite';

interface Spread {
    hp: number;
    atk: number;
    def: number;
    spa: number;
    spd: number;
    spe: number;
}

interface Slot {
    slot: number;
    species: string;
    pokemonId?: number | null;
    ability: string;
    item: string;
    nature: string;
    moves: string[];
    evs: Spread;
    ivs: Spread;
}

const STATS = ['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const;

export default function TeamSlots({ slots }: { slots: Slot[] }) {
    return (
        <div className="dex-grid dex-grid-2">
            {slots.map((slot) => (
                <section key={slot.slot} className="dex-panel">
                    <div className="dex-hero-line">
                        <span className="dex-sprite-frame">
                            <PokedexSprite id={slot.pokemonId ?? null} name={slot.species} className="dex-sprite" />
                        </span>
                        <div style={{ minWidth: 0 }}>
                            <p className="dex-meta">SLOT {slot.slot + 1}</p>
                            <h2 className="dex-row-title" style={{ marginTop: 2 }}>
                                {titleCase(slot.species)}
                            </h2>
                            <p className="dex-row-sub">
                                {slot.item} · {slot.ability} · {slot.nature}
                            </p>
                        </div>
                    </div>

                    <div className="dex-inline" style={{ marginTop: 8 }}>
                        {slot.moves.filter(Boolean).map((move) => (
                            <span key={move} className="dex-chip">
                                {move}
                            </span>
                        ))}
                    </div>

                    <div style={{ marginTop: 8 }}>
                        {STATS.map((stat) => (
                            <div key={stat} className="dex-stat-row">
                                <span>{stat.toUpperCase()}</span>
                                <span className="dex-stat-track" aria-hidden>
                                    <span
                                        className="dex-stat-bar"
                                        style={{ width: `${Math.min(100, (slot.evs[stat] / 252) * 100)}%` }}
                                    />
                                </span>
                                <strong>{slot.evs[stat]}</strong>
                            </div>
                        ))}
                    </div>
                </section>
            ))}
        </div>
    );
}
