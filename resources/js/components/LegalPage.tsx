import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from './AppLayout';
import { PokedexPage } from './pokedex/PokedexChrome';

interface Props {
    title: string;
    updatedAt: string;
    children: ReactNode;
}

const DOCUMENTS = [
    { href: '/privacidade', label: 'Privacidade' },
    { href: '/termos', label: 'Termos' },
    { href: '/cookies', label: 'Cookies' },
    { href: '/contato', label: 'Contato' },
];

export default function LegalPage({ title, updatedAt, children }: Props) {
    const { url } = usePage();
    const path = url.split('?')[0];

    return (
        <AppLayout>
            <PokedexPage title="DOCUMENTOS" kicker={`LEGAL · ATUALIZADO EM ${updatedAt}`} meta="CLAUDEMON">
                <div className="dex-legal-layout">
                    <aside className="dex-legal-nav">
                        <p className="dex-meta">DOCUMENTO</p>
                        <nav aria-label="Documentos legais" style={{ marginTop: 6 }}>
                            {DOCUMENTS.map((document) => (
                                <Link
                                    key={document.href}
                                    href={document.href}
                                    aria-current={path === document.href ? 'page' : undefined}
                                >
                                    {path === document.href ? '▶ ' : ''}
                                    {document.label}
                                </Link>
                            ))}
                        </nav>
                    </aside>
                    <article className="dex-panel">
                        <h1 className="dex-section-title" style={{ fontSize: 18 }}>
                            {title}
                        </h1>
                        <p className="dex-meta" style={{ marginTop: 4 }}>
                            CLAUDEMON · ATUALIZADO EM {updatedAt}
                        </p>
                        <div className="dex-prose" style={{ marginTop: 12 }}>
                            {children}
                        </div>
                    </article>
                </div>
            </PokedexPage>
        </AppLayout>
    );
}
