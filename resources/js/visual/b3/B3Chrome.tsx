import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { typeLabel } from '../../lib/pokemon';
import { FAN_NOTICE, LEGAL_LINKS } from '../DirectionSidebar';
import { useB3Frame } from './B3Frame';
import { MenuIcon } from './B3Icons';

export function B3PageHead({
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
    const { openSidebar } = useB3Frame();

    return (
        <header className="b3-page-head">
            <div className="b3-page-head-row">
                <button
                    type="button"
                    className="b3-header-menu"
                    onClick={openSidebar}
                    aria-controls="b3-menu"
                    aria-label="Abrir menu"
                >
                    <MenuIcon />
                    <span>MENU</span>
                </button>
                <div className="b3-page-title">
                    <h1 className="b3-title-plaque">{title}</h1>
                    <p className="b3-page-kicker">{kicker}</p>
                </div>
                {meta ? <p className="b3-page-meta">{meta}</p> : null}
            </div>
            {children}
        </header>
    );
}

export function B3LegalStrip() {
    return (
        <footer className="b3-legal-strip">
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

export function B3Types({ types, className = '' }: { types: string[]; className?: string }) {
    return (
        <span className={`b3-types ${className}`}>
            {types.map((type) => (
                <span key={type} className={`b3-type b3-type-${type.toLowerCase()}`}>
                    {typeLabel(type)}
                </span>
            ))}
        </span>
    );
}
