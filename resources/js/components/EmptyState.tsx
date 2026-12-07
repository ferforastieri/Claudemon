import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    action?: ReactNode;
}

export default function EmptyState({ title, description, action }: Props) {
    return (
        <div className="mt-10 rounded-3xl border border-white/10 bg-white/[0.02] p-10 text-center" role="status">
            <p className="text-lg font-semibold text-white">{title}</p>
            {description ? <p className="mx-auto mt-2 max-w-md text-sm text-slate-400">{description}</p> : null}
            {action ? <div className="mt-5">{action}</div> : null}
        </div>
    );
}
