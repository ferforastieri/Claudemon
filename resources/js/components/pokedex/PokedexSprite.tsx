import { useState } from 'react';

import { SPRITE_FALLBACK, spriteUrl } from '../../lib/sprites';
import { titleCase } from '../../lib/pokemon';

interface Props {
    id: number | null;
    name: string;
    className?: string;
    decorative?: boolean;
    loading?: 'eager' | 'lazy';
}

export default function PokedexSprite({
    id,
    name,
    className = 'dex-sprite',
    decorative = true,
    loading = 'lazy',
}: Props) {
    const source = id ? spriteUrl(id) : SPRITE_FALLBACK;
    const [failedSource, setFailedSource] = useState<string | null>(null);
    const failed = failedSource === source;

    return (
        <img
            src={failed ? SPRITE_FALLBACK : source}
            alt={decorative ? '' : `Sprite de ${titleCase(name)}`}
            aria-hidden={decorative}
            loading={loading}
            decoding="async"
            className={className}
            onError={() => setFailedSource(source)}
        />
    );
}
