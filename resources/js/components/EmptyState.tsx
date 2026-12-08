import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    action?: ReactNode;
}

export default function EmptyState({ title, description, action }: Props) {
    return (
        <div role="status" className="dex-empty-box">
            <p className="dex-empty-box-title">{title.toUpperCase()}</p>
            {description ? <p>{description}</p> : null}
            {action ? (
                <div className="dex-inline" style={{ marginTop: 9 }}>
                    {action}
                </div>
            ) : null}
        </div>
    );
}
