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

/**
 * Keep the chosen preview direction on every internal link and form query.
 */
export function withDirection(href: string, direction: VisualDirection): string {
    const [path, rawQuery = ''] = href.split('?');
    const params = new URLSearchParams(rawQuery);
    params.set('direction', direction);

    return `${path}?${params.toString()}`;
}
