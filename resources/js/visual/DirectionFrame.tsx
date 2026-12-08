import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

import type { VisualDirection } from '../lib/direction';
import DirectionSidebar, { type VisualChat } from './DirectionSidebar';

interface FrameContextValue {
    openSidebar: () => void;
}

const FrameContext = createContext<FrameContextValue | null>(null);

export function useDirectionFrame(): FrameContextValue {
    const value = useContext(FrameContext);

    if (!value) {
        throw new Error('useDirectionFrame must be used inside DirectionFrame');
    }

    return value;
}

interface Props {
    direction: VisualDirection;
    active: string;
    chat: VisualChat | null;
    authenticated: boolean;
    fit?: boolean;
    children: ReactNode;
}

export default function DirectionFrame({ direction, active, chat, authenticated, fit = false, children }: Props) {
    const [open, setOpen] = useState(false);
    const [collapsed, setCollapsed] = useState(false);
    const [isDesktop, setIsDesktop] = useState(true);
    const panelRef = useRef<HTMLDivElement>(null);
    const openerRef = useRef<HTMLElement | null>(null);

    const closeSidebar = useCallback(() => {
        setOpen(false);
        openerRef.current?.focus();
    }, []);

    const handleNavigate = useCallback(() => {
        setOpen(false);
    }, []);

    const openSidebar = useCallback(() => {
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
            'a[href], button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])',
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

    const sidebar = (
        <DirectionSidebar
            direction={direction}
            active={active}
            chat={chat}
            authenticated={authenticated}
            collapsed={collapsed}
            onToggleCollapse={() => setCollapsed((value) => !value)}
            onClose={closeSidebar}
            onNavigate={handleNavigate}
        />
    );

    const overlay = open ? (
        <button type="button" className="vd-overlay" aria-label="Fechar menu" onClick={closeSidebar} />
    ) : null;

    return (
        <FrameContext.Provider value={{ openSidebar }}>
            <div
                className={`vd-root vd-${direction} ${fit ? 'vd-fit' : 'vd-scroll'} ${collapsed ? 'vd-collapsed' : ''}`}
                data-visual-direction={direction}
            >
                <a className="vd-skip" href="#vd-main">
                    Pular para o conteúdo
                </a>

                {direction === 'a' ? (
                    <div className="va-binder">
                        <aside
                            id="vd-sidebar"
                            ref={panelRef}
                            className={`va-spine ${open ? 'is-open' : ''}`}
                            aria-label="Índice do fichário"
                            role={!isDesktop && open ? 'dialog' : undefined}
                            aria-modal={!isDesktop && open ? true : undefined}
                            aria-hidden={!isDesktop && !open ? true : undefined}
                            inert={!isDesktop && !open}
                        >
                            {sidebar}
                        </aside>
                        <div className="va-pages">
                            <div className="va-rings" aria-hidden>
                                <span />
                                <span />
                                <span />
                            </div>
                            <div className="va-sheet">{children}</div>
                        </div>
                        {overlay}
                    </div>
                ) : null}

                {direction === 'b' ? (
                    <div className="vb-stage">
                        <div className="vb-device">
                            <div className="vb-plate">
                                <div className="vb-plate-left">
                                    <span className="vb-camera" aria-hidden />
                                    <span className="vb-plate-brand">CLAUDEMON</span>
                                    <span className="vb-pixel vb-plate-model">DEX-02 · POCKET</span>
                                </div>
                                <div className="vb-plate-right" aria-hidden>
                                    <span className="vb-led" />
                                    <span className="vb-vents" />
                                </div>
                            </div>

                            <div className="vb-body">
                                <div className="vb-edge" aria-hidden>
                                    <span className="vb-edge-button" />
                                    <span className="vb-edge-button vb-edge-button-alt" />
                                </div>

                                <div className="vb-screen">
                                    <div className="vb-statusbar">
                                        <span className="vb-pixel">DEX-OS 2.6</span>
                                        <span className="vb-pixel vb-status-mid">ARQUIVO LOCAL</span>
                                        <span className="vb-pixel vb-battery" aria-hidden>
                                            <span />
                                            <span />
                                            <span />
                                            <span />
                                        </span>
                                    </div>

                                    <aside
                                        id="vd-sidebar"
                                        ref={panelRef}
                                        className={`vb-panel ${open ? 'is-open' : ''}`}
                                        aria-label="Menu do aparelho"
                                        role={!isDesktop && open ? 'dialog' : undefined}
                                        aria-modal={!isDesktop && open ? true : undefined}
                                        aria-hidden={!isDesktop && !open ? true : undefined}
                                        inert={!isDesktop && !open}
                                    >
                                        {sidebar}
                                    </aside>

                                    <div className="vb-screen-main">{children}</div>
                                </div>
                            </div>

                            <div className="vb-underplate" aria-hidden>
                                <span className="vb-speaker" />
                                <span className="vb-pixel vb-underplate-text">CLAUDEMON · FEITO POR TREINADORES</span>
                                <span className="vb-screw" />
                            </div>
                        </div>
                        {overlay}
                    </div>
                ) : null}

                {direction === 'c' ? (
                    <div className="vc-layout">
                        <aside
                            id="vd-sidebar"
                            ref={panelRef}
                            className={`vc-sidebar ${open ? 'is-open' : ''}`}
                            aria-label="Menu principal"
                            role={!isDesktop && open ? 'dialog' : undefined}
                            aria-modal={!isDesktop && open ? true : undefined}
                            aria-hidden={!isDesktop && !open ? true : undefined}
                            inert={!isDesktop && !open}
                        >
                            {sidebar}
                        </aside>
                        <div className="vc-main">{children}</div>
                        {overlay}
                    </div>
                ) : null}
            </div>
        </FrameContext.Provider>
    );
}
