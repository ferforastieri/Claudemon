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
    normal: 'bg-type-normal',
    fire: 'bg-type-fire',
    water: 'bg-type-water',
    electric: 'bg-type-electric',
    grass: 'bg-type-grass',
    ice: 'bg-type-ice',
    fighting: 'bg-type-fighting',
    poison: 'bg-type-poison',
    ground: 'bg-type-ground',
    flying: 'bg-type-flying',
    psychic: 'bg-type-psychic',
    bug: 'bg-type-bug',
    rock: 'bg-type-rock',
    ghost: 'bg-type-ghost',
    dragon: 'bg-type-dragon',
    dark: 'bg-type-dark',
    steel: 'bg-type-steel',
    fairy: 'bg-type-fairy',
    colorless: 'bg-type-colorless',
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

export function plainText(value: string | null): string | null {
    if (!value) {
        return null;
    }

    if (typeof document !== 'undefined') {
        const holder = document.createElement('div');
        holder.innerHTML = value;

        return holder.textContent?.replace(/\s+/g, ' ').trim() || null;
    }

    return (
        value
            .replace(/<[^>]*>/g, ' ')
            .replace(/&amp;/g, '&')
            .replace(/&lt;/g, '<')
            .replace(/&gt;/g, '>')
            .replace(/&quot;/g, '"')
            .replace(/&#39;/g, "'")
            .replace(/\s+/g, ' ')
            .trim() || null
    );
}
