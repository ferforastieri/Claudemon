import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    action?: ReactNode;
}

export default function EmptyState({ title, description, action }: Props) {
    return (
        <div role="status" className="relative mt-8 border border-dashed border-ink/35 bg-paper-light/60 px-5 py-8">
            <span className="stamp absolute -top-3 left-5 bg-paper">entrada em branco</span>
            <p className="font-display mt-2 text-3xl leading-none">{title}</p>
            {description ? <p className="mt-2 max-w-xl text-sm leading-6 text-ink-soft">{description}</p> : null}
            {action ? <div className="mt-5">{action}</div> : null}
        </div>
    );
}
