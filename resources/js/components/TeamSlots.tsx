import PokemonSprite from './PokemonSprite';
import { titleCase } from '../lib/pokemon';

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

export default function TeamSlots({ slots }: { slots: Slot[] }) {
    return (
        <div className="mt-6 grid gap-4 md:grid-cols-2">
            {slots.map((slot) => (
                <section key={slot.slot} className="paper-sheet p-4">
                    <div className="flex items-start gap-3">
                        <PokemonSprite
                            id={slot.pokemonId ?? null}
                            name={slot.species}
                            className="h-16 w-16"
                            imageClassName="h-14 w-14"
                        />
                        <div className="min-w-0 flex-1">
                            <p className="t-label text-[0.56rem]">Slot {slot.slot + 1}</p>
                            <h2 className="font-display truncate text-2xl leading-none">{titleCase(slot.species)}</h2>
                            <p className="mt-1 text-xs text-ink-soft">
                                {slot.item} · {slot.ability} · {slot.nature}
                            </p>
                        </div>
                    </div>

                    <div className="mt-3 flex flex-wrap gap-x-3 gap-y-1 border-t border-rule pt-2">
                        {slot.moves.filter(Boolean).map((move) => (
                            <span key={move} className="text-xs font-medium">
                                {move}
                            </span>
                        ))}
                    </div>

                    <table className="mt-3 w-full border-collapse text-center text-[0.62rem]">
                        <thead>
                            <tr>
                                {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                    <th
                                        key={stat}
                                        scope="col"
                                        className="border-b border-rule pb-1 font-mono uppercase text-ink-soft"
                                    >
                                        {stat}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                                    <td key={stat} className="pt-1 font-mono tabular-nums">
                                        {slot.evs[stat]}
                                    </td>
                                ))}
                            </tr>
                        </tbody>
                    </table>
                </section>
            ))}
        </div>
    );
}
