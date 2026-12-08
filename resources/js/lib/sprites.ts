export const SPRITE_FALLBACK = '/brand/placeholder.svg';

export function spriteUrl(id: number, shiny = false): string {
    if (!shiny && Number.isInteger(id) && id >= 1 && id <= 50) {
        return `/brand/preview/${id}.png`;
    }

    const folder = shiny ? 'shiny/' : '';

    return `https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/${folder}${id}.png`;
}
