import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

import type { VisualChat } from '../DirectionSidebar';
import B2Sidebar from './B2Sidebar';

interface FrameContextValue {
    openSidebar: () => void;
}

const FrameContext = createContext<FrameContextValue | null>(null);

export function useB2Frame(): FrameContextValue {
    const value = useContext(FrameContext);

    if (!value) {
        throw new Error('useB2Frame must be used inside B2Frame');
    }

    return value;
}

interface Props {
    variant?: 'dex' | 'nav';
    active: string;
    chat: VisualChat | null;
    authenticated: boolean;
    children: ReactNode;
}

export default function B2Frame({ variant = 'dex', active, chat, authenticated, children }: Props) {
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

        const initial = panelRef.current?.querySelector<HTMLElement>(
            'a[href], button:not([disabled]), [tabindex]:not([tabindex="-1"])',
        );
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
                    'a[href], button:not([disabled]), [tabindex]:not([tabindex="-1"])',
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

    const sidebar = (
        <B2Sidebar
            variant={variant}
            active={active}
            chat={chat}
            authenticated={authenticated}
            onClose={closeSidebar}
            onCollapse={() => setCollapsed(true)}
            onNavigate={() => setOpen(false)}
        />
    );

    return (
        <FrameContext.Provider value={{ openSidebar }}>
            <div className={`b2-root b2-${variant}`} data-visual-direction="b2">
                <a className="b2-skip" href="#b2-main">
                    Pular para o conteúdo
                </a>

                <div className="b2-stage">
                    <div className="b2-shell">
                        <div className="b2-lid" aria-hidden>
                            <span className="b2-screw b2-screw-left" />
                            <span className="b2-speaker">
                                <span />
                                <span />
                                <span />
                                <span />
                                <span />
                            </span>
                            <span className="b2-lid-brand">{variant === 'nav' ? 'POKéNAV' : 'POKéDEX'}</span>
                            <span className="b2-lid-led" />
                            <span className="b2-screw b2-screw-right" />
                        </div>

                        <div className="b2-bezel">
                            <div className="b2-screen">
                                <div
                                    className={`b2-layout ${collapsed ? 'is-collapsed' : ''} ${open ? 'is-open' : ''}`}
                                >
                                    <aside
                                        id="b2-menu"
                                        ref={panelRef}
                                        className="b2-menu"
                                        aria-label="Menu principal"
                                        role={!isDesktop && open ? 'dialog' : undefined}
                                        aria-modal={!isDesktop && open ? true : undefined}
                                        aria-hidden={(isDesktop ? collapsed : !open) ? true : undefined}
                                        inert={isDesktop ? collapsed : !open}
                                    >
                                        {sidebar}
                                    </aside>

                                    {open ? (
                                        <button
                                            type="button"
                                            className="b2-scrim"
                                            aria-label="Fechar menu"
                                            onClick={closeSidebar}
                                        />
                                    ) : null}

                                    <div id="b2-main" className="b2-main" tabIndex={-1}>
                                        {children}
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div className="b2-deck" aria-hidden>
                            <span className="b2-hinge b2-hinge-left" />
                            <span className="b2-hinge b2-hinge-right" />
                            <div className="b2-dpad">
                                <span className="b2-dpad-vertical" />
                                <span className="b2-dpad-horizontal" />
                                <span className="b2-dpad-center" />
                            </div>
                            <div className="b2-deck-middle">
                                <span className="b2-deck-pill">START</span>
                                <span className="b2-deck-pill">SELECT</span>
                                <span className="b2-screw b2-screw-deck" />
                            </div>
                            <div className="b2-ab">
                                <span className="b2-hardware-button b2-hardware-b">B</span>
                                <span className="b2-hardware-button b2-hardware-a">A</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </FrameContext.Provider>
    );
}
