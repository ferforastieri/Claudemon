import { usePage } from '@inertiajs/react';
import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

import type { ChatData } from './types';
import { activeHref } from './types';
import PokedexSidebar from './PokedexSidebar';

interface LayoutContextValue {
    openSidebar: () => void;
    menuExpanded: boolean;
}

const LayoutContext = createContext<LayoutContextValue | null>(null);

export function usePokedexLayout(): LayoutContextValue {
    const value = useContext(LayoutContext);

    if (!value) {
        throw new Error('usePokedexLayout must be used inside PokedexLayout');
    }

    return value;
}

interface Props {
    active?: string;
    variant?: 'dex' | 'nav';
    children: ReactNode;
}

function LensUnit({ small = false }: { small?: boolean }) {
    return (
        <span className={`dex-lens-unit ${small ? 'dex-lens-unit-small' : ''}`} aria-hidden>
            <span className="dex-lens-unit-rim">
                <span className="dex-lens-unit-glass">
                    <span className="dex-lens-unit-glint" />
                </span>
            </span>
        </span>
    );
}

function SpeakerUnit({ slots, className = '' }: { slots: number; className?: string }) {
    return (
        <span className={`dex-speaker-unit ${className}`} aria-hidden>
            {Array.from({ length: slots }, (_, index) => (
                <span key={index} />
            ))}
        </span>
    );
}

function DPadUnit() {
    return (
        <span className="dex-dpad-unit" aria-hidden>
            <span className="dex-dpad-unit-arm dex-dpad-unit-up" />
            <span className="dex-dpad-unit-arm dex-dpad-unit-right" />
            <span className="dex-dpad-unit-arm dex-dpad-unit-down" />
            <span className="dex-dpad-unit-arm dex-dpad-unit-left" />
            <span className="dex-dpad-unit-center" />
        </span>
    );
}

function EdgeDeck() {
    return (
        <div className="dex-edge-deck" aria-hidden>
            <p className="dex-edge-deck-brand">
                <span>HOENN</span>
                <strong>POKéDEX</strong>
            </p>
            <div className="dex-edge-deck-row">
                <DPadUnit />
                <span className="dex-edge-deck-ab">
                    <span className="dex-edge-button dex-edge-button-b">B</span>
                    <span className="dex-edge-button dex-edge-button-a">A</span>
                </span>
                <span className="dex-edge-deck-pills">
                    <span>START</span>
                    <span>SELECT</span>
                </span>
                <SpeakerUnit slots={4} className="dex-speaker-unit-deck" />
            </div>
        </div>
    );
}

export default function PokedexLayout({ active, variant = 'dex', children }: Props) {
    const page = usePage();
    const chat = (page.props.chat as ChatData | null | undefined) ?? null;
    const authenticated = page.props.authenticated === true;
    const currentPath = page.url.split('?')[0] || '/';
    const selected = active ?? activeHref(page.url);
    const [open, setOpen] = useState(false);
    const [collapsed, setCollapsed] = useState(false);
    const [isDesktop, setIsDesktop] = useState(() =>
        typeof window === 'undefined' ? true : window.matchMedia('(min-width: 1024px)').matches,
    );
    const panelRef = useRef<HTMLDivElement>(null);
    const openerRef = useRef<HTMLElement | null>(null);

    const closeSidebar = useCallback(() => {
        setOpen(false);
        openerRef.current?.focus();
    }, []);

    const openSidebar = useCallback(() => {
        if (window.matchMedia('(min-width: 1024px)').matches) {
            setCollapsed((value) => !value);
            return;
        }

        openerRef.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
        setOpen(true);
    }, []);

    useEffect(() => {
        const query = window.matchMedia('(min-width: 1024px)');
        const update = () => setIsDesktop(query.matches);
        update();
        query.addEventListener('change', update);

        return () => query.removeEventListener('change', update);
    }, []);

    useEffect(() => {
        if (!open) {
            return;
        }

        const initial = Array.from(
            panelRef.current?.querySelectorAll<HTMLElement>(
                'a[href], button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])',
            ) ?? [],
        ).find((element) => element.offsetParent !== null);
        initial?.focus();

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                event.preventDefault();
                closeSidebar();
                return;
            }

            if (event.key !== 'Tab' || !panelRef.current) {
                return;
            }

            const focusable = Array.from(
                panelRef.current.querySelectorAll<HTMLElement>(
                    'a[href], button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])',
                ),
            ).filter((element) => element.offsetParent !== null);

            if (focusable.length === 0) {
                return;
            }

            const first = focusable[0];
            const last = focusable[focusable.length - 1];

            if (event.shiftKey && document.activeElement === first) {
                event.preventDefault();
                last.focus();
            } else if (!event.shiftKey && document.activeElement === last) {
                event.preventDefault();
                first.focus();
            }
        }

        document.addEventListener('keydown', onKeyDown);

        return () => document.removeEventListener('keydown', onKeyDown);
    }, [open, closeSidebar]);

    return (
        <LayoutContext.Provider value={{ openSidebar, menuExpanded: isDesktop ? !collapsed : open }}>
            <div
                className={`dex-root dex-edge ${variant === 'nav' ? 'dex-nav' : ''} ${
                    collapsed ? 'is-menu-collapsed' : ''
                }`}
                data-pokedex-layout="edge"
                data-path={currentPath}
            >
                <a className="dex-skip" href="#dex-main">
                    Pular para o conteúdo
                </a>

                <div className="dex-stage">
                    <div className="dex-device">
                        <div className="dex-chassis">
                            <div className="dex-edge-ribbon" aria-hidden>
                                <LensUnit small />
                                <span className="dex-edge-ribbon-led" />
                                <span className="dex-edge-ribbon-brand">
                                    <span>HOENN</span>
                                    <strong>POKéDEX</strong>
                                </span>
                                <SpeakerUnit slots={5} className="dex-speaker-unit-ribbon" />
                                <span className="dex-edge-ribbon-hinge">
                                    <span />
                                    <span />
                                </span>
                            </div>

                            <div className="dex-bezel">
                                <div className="dex-screen">
                                    <div
                                        className={`dex-layout ${collapsed ? 'is-collapsed' : ''} ${
                                            open ? 'is-open' : ''
                                        }`}
                                    >
                                        <aside
                                            id="dex-menu"
                                            ref={panelRef}
                                            className="dex-menu"
                                            aria-label="Menu principal"
                                            role={!isDesktop && open ? 'dialog' : undefined}
                                            aria-modal={!isDesktop && open ? true : undefined}
                                            aria-hidden={(isDesktop ? collapsed : !open) ? true : undefined}
                                            inert={isDesktop ? collapsed : !open}
                                        >
                                            <PokedexSidebar
                                                variant={variant}
                                                active={selected}
                                                chat={chat}
                                                authenticated={authenticated}
                                                onClose={closeSidebar}
                                                onCollapse={() => setCollapsed(true)}
                                                onNavigate={() => setOpen(false)}
                                            />
                                            <EdgeDeck />
                                        </aside>

                                        {open ? (
                                            <button
                                                type="button"
                                                className="dex-scrim"
                                                aria-label="Fechar menu"
                                                onClick={closeSidebar}
                                            />
                                        ) : null}

                                        <div id="dex-main" className="dex-main" tabIndex={-1}>
                                            {children}
                                        </div>
                                    </div>

                                    <span className="dex-screen-glare" aria-hidden />
                                </div>
                            </div>

                            <div className="dex-hardware" aria-hidden>
                                <span className="dex-hardware-lens">
                                    <LensUnit />
                                    <span className="dex-hardware-led" />
                                </span>
                                <span className="dex-hardware-hinge">
                                    <span className="dex-hardware-hinge-barrel" />
                                    <span className="dex-hardware-hinge-barrel" />
                                </span>
                                <span className="dex-screw dex-screw-tl" />
                                <span className="dex-screw dex-screw-tr" />
                                <span className="dex-screw dex-screw-bl" />
                                <span className="dex-screw dex-screw-br" />
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </LayoutContext.Provider>
    );
}
