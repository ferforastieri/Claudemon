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
                <section key={slot.slot} className="rounded-3xl border border-white/10 bg-white/[0.03] p-5">
                    <div className="flex items-baseline justify-between gap-3">
                        <h2 className="text-lg font-semibold text-white">{slot.species}</h2>
                        <span className="text-xs text-slate-500">Slot {slot.slot + 1}</span>
                    </div>
                    <p className="mt-1 text-sm text-slate-400">
                        {slot.item} · {slot.ability} · {slot.nature}
                    </p>
                    <div className="mt-3 flex flex-wrap gap-2">
                        {slot.moves.filter(Boolean).map((move) => (
                            <span
                                key={move}
                                className="rounded-full border border-white/10 px-2.5 py-1 text-xs text-slate-200"
                            >
                                {move}
                            </span>
                        ))}
                    </div>
                    <dl className="mt-4 grid grid-cols-6 gap-1 text-center text-[0.65rem]">
                        {(['hp', 'atk', 'def', 'spa', 'spd', 'spe'] as const).map((stat) => (
                            <div key={stat} className="rounded-lg bg-black/20 px-1 py-1.5">
                                <dt className="uppercase text-slate-500">{stat}</dt>
                                <dd className="font-mono text-slate-200">{slot.evs[stat]}</dd>
                            </div>
                        ))}
                    </dl>
                </section>
            ))}
        </div>
    );
}
