import { typeLabel, typeStyle } from '../lib/pokemon';

export default function TypeBadge({ type }: { type: string }) {
    return (
        <span className="inline-flex items-center gap-1.5 border border-ink/25 bg-paper-light px-2 py-0.5 text-[0.68rem] font-semibold tracking-[0.04em] text-ink">
            <span aria-hidden className={`h-1.5 w-1.5 rounded-full ${typeStyle(type)}`} />
            {typeLabel(type)}
        </span>
    );
}
