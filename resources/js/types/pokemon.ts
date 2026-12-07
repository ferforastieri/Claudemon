export interface PokemonSummary {
    id: number;
    name: string;
    image: string;
    types: string[];
}

export interface PokemonListing {
    items: PokemonSummary[];
    page: number;
    perPage: number;
    total: number;
    totalPages: number;
    hasPrevious: boolean;
    hasNext: boolean;
}

export interface PokemonAbility {
    name: string;
    isHidden: boolean;
}

export interface PokemonStat {
    name: string;
    value: number;
}

export interface PokemonDetail {
    id: number;
    name: string;
    image: string;
    shinyImage: string | null;
    types: string[];
    abilities: PokemonAbility[];
    stats: PokemonStat[];
    heightM: number;
    weightKg: number;
    baseExperience: number | null;
    genus: string | null;
    flavorText: string | null;
}

export interface Card {
    id: string;
    name: string;
    image: string;
    setName: string;
    setId: string;
    rarity: string | null;
    category: string | null;
    hp: number | null;
    types: string[];
    priceUsd: number | null;
    priceEur: number | null;
    priceUpdated: string | null;
}

export interface CardPricePoint {
    observedOn: string;
    amount: number;
}

export interface CardVariantPrice {
    source: string;
    currency: string;
    amount: number;
    observedOn: string;
}

export interface CardVariantDetail {
    key: string;
    kind: string | null;
    subtype: string | null;
    size: string | null;
    stamp: string | null;
    prices: CardVariantPrice[];
}

export interface CardDetail extends Card {
    setReleaseDate: string | null;
    localId: string | null;
    variants: CardVariantDetail[];
    usdHistory: CardPricePoint[];
    eurHistory: CardPricePoint[];
    related: Card[];
}

export interface CardListing {
    items: Card[];
    page: number;
    perPage: number;
    total: number | null;
    totalPages: number | null;
    hasPrevious: boolean;
    hasNext: boolean;
    setName: string | null;
    setReleaseDate: string | null;
    query: string | null;
    domain: string;
}
