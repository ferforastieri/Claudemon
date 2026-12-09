import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { typeLabel } from '../../lib/pokemon';
import { MenuIcon } from './PokedexIcons';
import { usePokedexLayout } from './PokedexLayout';
import { FAN_NOTICE, LEGAL_LINKS } from './types';

export function PokedexPageHead({
    title,
    kicker,
    meta,
    children,
}: {
    title: string;
    kicker: string;
    meta?: ReactNode;
    children?: ReactNode;
}) {
    const { openSidebar, menuExpanded } = usePokedexLayout();

    return (
        <header className="dex-page-head">
            <div className="dex-page-head-row">
                <button
                    type="button"
                    className="dex-header-menu"
                    onClick={openSidebar}
                    aria-controls="dex-menu"
                    aria-expanded={menuExpanded}
                    aria-label="Abrir menu"
                >
                    <MenuIcon />
                    <span>MENU</span>
                </button>
                <div className="dex-page-title">
                    <h1 className="dex-title-plaque">{title}</h1>
                    <p className="dex-page-kicker">{kicker}</p>
                </div>
                {meta ? <p className="dex-page-meta">{meta}</p> : null}
            </div>
            {children}
        </header>
    );
}

export function PokedexMenuButton() {
    const { openSidebar, menuExpanded } = usePokedexLayout();

    return (
        <button
            type="button"
            className="dex-header-menu"
            onClick={openSidebar}
            aria-controls="dex-menu"
            aria-expanded={menuExpanded}
            aria-label="Abrir menu"
        >
            <MenuIcon />
            <span>MENU</span>
        </button>
    );
}

export function PokedexPage({
    title,
    kicker,
    meta,
    children,
    legal = true,
    head,
}: {
    title: string;
    kicker: string;
    meta?: ReactNode;
    children: ReactNode;
    legal?: boolean;
    head?: ReactNode;
}) {
    return (
        <div className="dex-content-scroll">
            <div className="dex-page">
                <PokedexPageHead title={title} kicker={kicker} meta={meta}>
                    {head}
                </PokedexPageHead>
                {children}
                {legal ? <PokedexLegalStrip /> : null}
            </div>
        </div>
    );
}

export function PokedexBack({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link href={href} className="dex-back">
            ← {children}
        </Link>
    );
}

export function PokedexLegalStrip() {
    return (
        <footer className="dex-legal-strip">
            <p>{FAN_NOTICE}</p>
            <nav aria-label="Links legais">
                {LEGAL_LINKS.map((item) => (
                    <Link key={item.href} href={item.href}>
                        {item.label}
                    </Link>
                ))}
            </nav>
        </footer>
    );
}

export function PokedexTypes({ types, className = '' }: { types: string[]; className?: string }) {
    return (
        <span className={`dex-types ${className}`}>
            {types.map((type) => (
                <span key={type} className={`dex-type dex-type-${type.toLowerCase()}`}>
                    {typeLabel(type)}
                </span>
            ))}
        </span>
    );
}
