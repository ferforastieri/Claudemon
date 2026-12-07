import { useState } from 'react';

import { SPRITE_FALLBACK, spriteUrl } from '../lib/sprites';
import { titleCase } from '../lib/pokemon';

interface Props {
    id: number | null;
    name: string;
    shiny?: boolean;
    className?: string;
    imageClassName?: string;
    decorative?: boolean;
    loading?: 'eager' | 'lazy';
}

export default function PokemonSprite({
    id,
    name,
    shiny = false,
    className = 'h-12 w-12',
    imageClassName = '',
    decorative = true,
    loading = 'lazy',
}: Props) {
    const [failed, setFailed] = useState(false);
    const source = id && !failed ? spriteUrl(id, shiny) : SPRITE_FALLBACK;

    return (
        <span className={`sprite-frame shrink-0 overflow-hidden ${className}`} aria-hidden={decorative}>
            <img
                src={source}
                alt={decorative ? '' : `Sprite de ${titleCase(name)}`}
                loading={loading}
                decoding="async"
                onError={() => setFailed(true)}
                className={`sprite-pixel object-contain ${imageClassName}`}
            />
        </span>
    );
}
