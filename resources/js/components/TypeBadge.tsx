import { typeLabel, typeStyle } from '../lib/pokemon';

export default function TypeBadge({ type }: { type: string }) {
    return (
        <span
            className={`inline-flex items-center rounded-full px-2.5 py-1 text-[0.68rem] font-semibold tracking-wide ring-1 ring-inset ${typeStyle(type)}`}
        >
            {typeLabel(type)}
        </span>
    );
}
