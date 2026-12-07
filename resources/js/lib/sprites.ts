export const SPRITE_FALLBACK = '/brand/placeholder.svg';

export function spriteUrl(id: number, shiny = false): string {
    const folder = shiny ? 'shiny/' : '';

    return `https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/${folder}${id}.png`;
}
