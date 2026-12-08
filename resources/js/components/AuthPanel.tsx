import type { ReactNode } from 'react';

import { PokedexMenuButton } from './pokedex/PokedexChrome';

interface Props {
    title: string;
    subtitle?: string;
    children: ReactNode;
    footer?: ReactNode;
}

export default function AuthPanel({ title, subtitle, children, footer }: Props) {
    return (
        <main className="dex-auth-wrap">
            <div className="dex-auth">
                <div className="dex-panel">
                    <div className="dex-spread" style={{ marginBottom: 6 }}>
                        <PokedexMenuButton />
                        <span className="dex-meta">FICHA DO TREINADOR · ACESSO</span>
                    </div>
                    <h1 className="dex-auth-title" style={{ marginTop: 4 }}>
                        {title}
                    </h1>
                    {subtitle ? <p className="dex-auth-sub">{subtitle}</p> : null}
                    <div className="dex-auth-body">{children}</div>
                </div>
                {footer ? <div className="dex-auth-footer">{footer}</div> : null}
            </div>
        </main>
    );
}
