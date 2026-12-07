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
    const key = `${id ?? 'none'}-${shiny ? 'shiny' : 'normal'}`;
    const [failedKey, setFailedKey] = useState<string | null>(null);
    const [loadedKey, setLoadedKey] = useState<string | null>(null);
    const failed = failedKey === key;
    const loaded = loadedKey === key;
    const isFallback = !id || failed;
    const source = isFallback ? SPRITE_FALLBACK : spriteUrl(id, shiny);
    const showImage = isFallback || loaded;

    return (
        <span
            className={`sprite-frame shrink-0 overflow-hidden ${!isFallback && !loaded ? 'sprite-loading' : ''} ${className}`}
            aria-hidden={decorative}
        >
            <img
                src={source}
                alt={decorative ? '' : `Sprite de ${titleCase(name)}`}
                loading={loading}
                decoding="async"
                onLoad={() => setLoadedKey(key)}
                onError={() => setFailedKey(key)}
                className={`sprite-pixel object-contain transition-opacity duration-150 motion-reduce:transition-none ${showImage ? 'opacity-100' : 'opacity-0'} ${imageClassName}`}
            />
        </span>
    );
}
