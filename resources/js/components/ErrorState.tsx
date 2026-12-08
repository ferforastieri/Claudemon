import { Link } from '@inertiajs/react';

import { PokedexMenuButton } from './pokedex/PokedexChrome';

interface Props {
    status?: number;
    title: string;
    description?: string;
}

export default function ErrorState({ status, title, description }: Props) {
    return (
        <div className="dex-content-scroll">
            <div className="dex-page">
                <div className="dex-panel" style={{ marginTop: 24 }}>
                    <div className="dex-spread" style={{ marginBottom: 10 }}>
                        <PokedexMenuButton />
                        <span className="dex-meta">ARQUIVO · ERRO</span>
                    </div>
                    <div className="dex-hero-line">
                        <span className="dex-title-plaque">{status ?? 404}</span>
                        <div>
                            <h1 className="dex-section-title" style={{ fontSize: 18 }}>
                                {title}
                            </h1>
                            {description ? <p className="dex-section-sub">{description}</p> : null}
                        </div>
                    </div>
                    <div className="dex-inline" style={{ marginTop: 14 }}>
                        <Link href="/" className="dex-btn dex-btn-a">
                            <span className="dex-face">A</span>
                            VOLTAR AO INÍCIO
                        </Link>
                        <Link href="/pokedex" className="dex-btn">
                            ABRIR POKÉDEX
                        </Link>
                    </div>
                </div>
            </div>
        </div>
    );
}
