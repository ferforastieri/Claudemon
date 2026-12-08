import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { typeLabel } from '../../lib/pokemon';
import { FAN_NOTICE, LEGAL_LINKS } from '../DirectionSidebar';
import { useB2Frame } from './B2Frame';
import { MenuIcon } from './B2Icons';

export function B2PageHead({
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
    const { openSidebar } = useB2Frame();

    return (
        <header className="b2-page-head">
            <div className="b2-page-head-row">
                <button
                    type="button"
                    className="b2-header-menu"
                    onClick={openSidebar}
                    aria-controls="b2-menu"
                    aria-label="Abrir menu"
                >
                    <MenuIcon />
                    <span>MENU</span>
                </button>
                <div className="b2-page-title">
                    <h1 className="b2-title-plaque">{title}</h1>
                    <p className="b2-page-kicker">{kicker}</p>
                </div>
                {meta ? <p className="b2-page-meta">{meta}</p> : null}
            </div>
            {children}
        </header>
    );
}

export function B2LegalStrip() {
    return (
        <footer className="b2-legal-strip">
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

export function B2Types({ types, className = '' }: { types: string[]; className?: string }) {
    return (
        <span className={`b2-types ${className}`}>
            {types.map((type) => (
                <span key={type} className={`b2-type b2-type-${type.toLowerCase()}`}>
                    {typeLabel(type)}
                </span>
            ))}
        </span>
    );
}
