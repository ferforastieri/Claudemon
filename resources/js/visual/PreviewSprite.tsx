import { titleCase } from '../lib/pokemon';

const LOCAL_PREVIEW_IDS = 50;

export function previewSpriteUrl(id: number): string {
    if (Number.isInteger(id) && id >= 1 && id <= LOCAL_PREVIEW_IDS) {
        return `/brand/preview/${id}.png`;
    }

    return '/brand/placeholder.svg';
}

interface Props {
    id: number;
    name: string;
    className?: string;
    decorative?: boolean;
    loading?: 'eager' | 'lazy';
}

/**
 * Sprites used by the visual-direction preview. They ship with the repo,
 * so the preview never hotlinks a new image host.
 */
export default function PreviewSprite({
    id,
    name,
    className = 'vd-sprite',
    decorative = true,
    loading = 'lazy',
}: Props) {
    return (
        <img
            src={previewSpriteUrl(id)}
            alt={decorative ? '' : `Sprite de ${titleCase(name)}`}
            aria-hidden={decorative}
            loading={loading}
            decoding="async"
            className={className}
            onError={(event) => {
                if (!event.currentTarget.src.endsWith('/brand/placeholder.svg')) {
                    event.currentTarget.src = '/brand/placeholder.svg';
                }
            }}
        />
    );
}
