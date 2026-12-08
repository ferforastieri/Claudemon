import { usePage } from '@inertiajs/react';
import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

import type { ChatData } from './types';
import { activeHref } from './types';
import PokedexSidebar from './PokedexSidebar';

interface LayoutContextValue {
    openSidebar: () => void;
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

const SPEAKER_SLOTS = [0, 1, 2, 3, 4, 5, 6];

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
        <LayoutContext.Provider value={{ openSidebar }}>
            <div
                className={`dex-root dex-var-v1 ${variant === 'nav' ? 'dex-nav' : ''}`}
                data-pokedex-layout="v1"
                data-path={currentPath}
            >
                <a className="dex-skip" href="#dex-main">
                    Pular para o conteúdo
                </a>

                <div className="dex-stage">
                    <div className="dex-device">
                        <div className="dex-chassis">
                            <div className="dex-lid">
                                <span className="dex-screw dex-screw-lid-left" aria-hidden />
                                <span className="dex-lens" aria-hidden>
                                    <span className="dex-lens-rim">
                                        <span className="dex-lens-ring">
                                            <span className="dex-lens-glass">
                                                <span className="dex-lens-glint" />
                                            </span>
                                        </span>
                                    </span>
                                </span>
                                <span className="dex-lid-led" aria-hidden />
                                <span className="dex-lid-brand">
                                    <span className="dex-lid-model">HOENN</span>
                                    <span className="dex-lid-name">POKéDEX</span>
                                </span>
                                <span className="dex-speaker" aria-hidden>
                                    {SPEAKER_SLOTS.map((slot) => (
                                        <span key={slot} />
                                    ))}
                                </span>
                                <span className="dex-screw dex-screw-lid-right" aria-hidden />
                            </div>

                            <div className="dex-hinge-line" aria-hidden>
                                <span className="dex-hinge-barrel dex-hinge-barrel-left" />
                                <span className="dex-hinge-barrel dex-hinge-barrel-right" />
                                <span className="dex-hinge-groove" />
                            </div>

                            <div className="dex-body">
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

                                <div className="dex-deck" aria-hidden>
                                    <span className="dex-screw dex-screw-deck-left" />

                                    <div className="dex-dpad">
                                        <span className="dex-dpad-arm dex-dpad-up" />
                                        <span className="dex-dpad-arm dex-dpad-right" />
                                        <span className="dex-dpad-arm dex-dpad-down" />
                                        <span className="dex-dpad-arm dex-dpad-left" />
                                        <span className="dex-dpad-center" />
                                    </div>

                                    <div className="dex-deck-center">
                                        <span className="dex-deck-pill">START</span>
                                        <span className="dex-deck-pill">SELECT</span>
                                        <span className="dex-vents">
                                            <span />
                                            <span />
                                            <span />
                                            <span />
                                        </span>
                                    </div>

                                    <div className="dex-ab">
                                        <span className="dex-hardware-button dex-hardware-b">B</span>
                                        <span className="dex-hardware-button dex-hardware-a">A</span>
                                    </div>

                                    <span className="dex-speaker dex-speaker-deck" aria-hidden>
                                        {SPEAKER_SLOTS.slice(0, 5).map((slot) => (
                                            <span key={slot} />
                                        ))}
                                    </span>

                                    <span className="dex-screw dex-screw-deck-right" />
                                </div>
                            </div>

                            <span className="dex-chassis-screw dex-chassis-screw-tl" aria-hidden />
                            <span className="dex-chassis-screw dex-chassis-screw-tr" aria-hidden />
                            <span className="dex-chassis-screw dex-chassis-screw-bl" aria-hidden />
                            <span className="dex-chassis-screw dex-chassis-screw-br" aria-hidden />
                        </div>
                    </div>
                </div>
            </div>
        </LayoutContext.Provider>
    );
}
