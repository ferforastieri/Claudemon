import { usePage } from '@inertiajs/react';

export type VisualDirection = 'a' | 'b' | 'c';

export const VISUAL_DIRECTIONS: VisualDirection[] = ['a', 'b', 'c'];

export const DIRECTION_NAMES: Record<VisualDirection, string> = {
    a: 'Fichário de verdade',
    b: 'Pokédex de bolso',
    c: 'Editorial de treinador',
};

export function isVisualDirection(value: string | null): value is VisualDirection {
    return value === 'a' || value === 'b' || value === 'c';
}

export function directionFromUrl(url: string): VisualDirection | null {
    const query = url.split('?')[1] ?? '';

    if (!query) {
        return null;
    }

    const value = new URLSearchParams(query).get('direction');

    return isVisualDirection(value) ? value : null;
}

export function useVisualDirection(): VisualDirection | null {
    const { url } = usePage();

    return directionFromUrl(url);
}

export const B2_DIRECTION = 'b2' as const;

/**
 * The B2 preview lives beside the three original directions, so it has its
 * own opt-in instead of widening VisualDirection and changing A/B/C.
 */
export function isB2Direction(url: string): boolean {
    const query = url.split('?')[1] ?? '';

    return new URLSearchParams(query).get('direction') === B2_DIRECTION;
}

export function useB2Direction(): boolean {
    const { url } = usePage();

    return isB2Direction(url);
}

export function withB2Direction(href: string): string {
    const [path, rawQuery = ''] = href.split('?');
    const params = new URLSearchParams(rawQuery);
    params.set('direction', B2_DIRECTION);

    return `${path}?${params.toString()}`;
}

export const B3_DIRECTION = 'b3' as const;
export const B3_VARIATIONS = ['v1', 'v2'] as const;
export type B3Variation = (typeof B3_VARIATIONS)[number];

export function isB3Direction(url: string): boolean {
    const query = url.split('?')[1] ?? '';

    return new URLSearchParams(query).get('direction') === B3_DIRECTION;
}

export function b3VariationFromUrl(url: string): B3Variation {
    const query = url.split('?')[1] ?? '';

    return new URLSearchParams(query).get('variation') === 'v2' ? 'v2' : 'v1';
}

export function useB3Direction(): boolean {
    const { url } = usePage();

    return isB3Direction(url);
}

export function useB3Variation(): B3Variation {
    const { url } = usePage();

    return b3VariationFromUrl(url);
}

export function withB3Direction(href: string, variation?: B3Variation): string {
    const [path, rawQuery = ''] = href.split('?');
    const params = new URLSearchParams(rawQuery);
    params.set('direction', B3_DIRECTION);
    params.set('variation', variation ?? (params.get('variation') === 'v2' ? 'v2' : 'v1'));

    return `${path}?${params.toString()}`;
}

/**
 * Keep the chosen preview direction on every internal link and form query.
 */
export function withDirection(href: string, direction: VisualDirection): string {
    const [path, rawQuery = ''] = href.split('?');
    const params = new URLSearchParams(rawQuery);
    params.set('direction', direction);

    return `${path}?${params.toString()}`;
}
