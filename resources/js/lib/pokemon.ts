const TYPE_LABELS: Record<string, string> = {
    normal: 'Normal',
    fire: 'Fogo',
    water: 'Água',
    electric: 'Elétrico',
    grass: 'Planta',
    ice: 'Gelo',
    fighting: 'Lutador',
    poison: 'Veneno',
    ground: 'Terra',
    flying: 'Voador',
    psychic: 'Psíquico',
    bug: 'Inseto',
    rock: 'Pedra',
    ghost: 'Fantasma',
    dragon: 'Dragão',
    dark: 'Sombrio',
    steel: 'Aço',
    fairy: 'Fada',
    colorless: 'Incolor',
};

const TYPE_STYLES: Record<string, string> = {
    normal: 'bg-stone-400/15 text-stone-200 ring-stone-300/25',
    fire: 'bg-orange-500/15 text-orange-200 ring-orange-400/30',
    water: 'bg-sky-500/15 text-sky-200 ring-sky-400/30',
    electric: 'bg-yellow-400/15 text-yellow-200 ring-yellow-300/30',
    grass: 'bg-emerald-500/15 text-emerald-200 ring-emerald-400/30',
    ice: 'bg-cyan-400/15 text-cyan-100 ring-cyan-300/30',
    fighting: 'bg-red-500/15 text-red-200 ring-red-400/30',
    poison: 'bg-fuchsia-500/15 text-fuchsia-200 ring-fuchsia-400/30',
    ground: 'bg-amber-600/15 text-amber-200 ring-amber-500/30',
    flying: 'bg-indigo-400/15 text-indigo-200 ring-indigo-300/30',
    psychic: 'bg-pink-500/15 text-pink-200 ring-pink-400/30',
    bug: 'bg-lime-500/15 text-lime-200 ring-lime-400/30',
    rock: 'bg-yellow-700/15 text-yellow-200 ring-yellow-600/30',
    ghost: 'bg-violet-500/15 text-violet-200 ring-violet-400/30',
    dragon: 'bg-blue-500/15 text-blue-200 ring-blue-400/30',
    dark: 'bg-slate-600/25 text-slate-200 ring-slate-500/40',
    steel: 'bg-slate-400/15 text-slate-200 ring-slate-300/30',
    fairy: 'bg-rose-400/15 text-rose-200 ring-rose-300/30',
    colorless: 'bg-slate-400/15 text-slate-200 ring-slate-300/30',
};

const STAT_LABELS: Record<string, string> = {
    hp: 'HP',
    attack: 'Ataque',
    defense: 'Defesa',
    'special-attack': 'Ataque Esp.',
    'special-defense': 'Defesa Esp.',
    speed: 'Velocidade',
};

export function typeLabel(type: string): string {
    return TYPE_LABELS[type.toLowerCase()] ?? titleCase(type);
}

export function typeStyle(type: string): string {
    return TYPE_STYLES[type.toLowerCase()] ?? TYPE_STYLES.normal;
}

export function statLabel(stat: string): string {
    return STAT_LABELS[stat.toLowerCase()] ?? titleCase(stat);
}

export function titleCase(value: string): string {
    return value
        .split(/[-_\s]+/)
        .filter(Boolean)
        .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
        .join(' ');
}

export function pokemonNumber(id: number): string {
    return `#${String(id).padStart(3, '0')}`;
}

export function formatMoney(value: number | null, currency: 'USD' | 'EUR'): string | null {
    if (value === null) {
        return null;
    }

    return new Intl.NumberFormat('pt-BR', { style: 'currency', currency }).format(value);
}

export function formatDate(value: string | null): string | null {
    if (!value) {
        return null;
    }

    const date = new Date(value.length === 10 ? `${value}T00:00:00` : value);

    if (Number.isNaN(date.getTime())) {
        return null;
    }

    return new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: 'short', year: 'numeric' }).format(date);
}

export function statPercent(value: number): number {
    return Math.min(100, Math.round((value / 180) * 100));
}
