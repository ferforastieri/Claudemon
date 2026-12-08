import { typeLabel } from '../lib/pokemon';

export default function TypeBadge({ type }: { type: string }) {
    return <span className={`dex-type dex-type-${type.toLowerCase()}`}>{typeLabel(type)}</span>;
}
