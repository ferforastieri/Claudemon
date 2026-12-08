import { usePage } from '@inertiajs/react';
import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

import { withB3Direction, type B3Variation, useB3Variation } from '../../lib/direction';
import type { VisualChat } from '../DirectionSidebar';
import B3Sidebar from './B3Sidebar';

interface FrameContextValue {
    openSidebar: () => void;
    variation: B3Variation;
}

const FrameContext = createContext<FrameContextValue | null>(null);

export function useB3Frame(): FrameContextValue {
    const value = useContext(FrameContext);

    if (!value) {
        throw new Error('useB3Frame must be used inside B3Frame');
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

const SPEAKER_SLOTS = [0, 1, 2, 3, 4, 5, 6];

export default function B3Frame({ variant = 'dex', active, chat, authenticated, children }: Props) {
    const variation = useB3Variation();
    const page = usePage();
    const capture = new URLSearchParams(page.url.split('?')[1] ?? '').get('capture') === '1';
    const currentPath = page.url.split('?')[0] || '/';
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
                'a[href], button:not([disabled]), [tabindex]:not([tabindex="-1"])',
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
        <B3Sidebar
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
        <FrameContext.Provider value={{ openSidebar, variation }}>
            <div
                className={`b3-root ${variant === 'nav' ? 'b3-nav' : 'b3-dexshell'} b3-var-${variation}`}
                data-visual-direction="b3"
                data-variation={variation}
                data-capture={capture ? 'true' : undefined}
            >
                <a className="b3-skip" href="#b3-main">
                    Pular para o conteúdo
                </a>

                <div className="b3-stage">
                    <div className="b3-device">
                        <div className="b3-chassis">
                            <div className="b3-lid">
                                <span className="b3-screw b3-screw-lid-left" aria-hidden />
                                <span className="b3-lens" aria-hidden>
                                    <span className="b3-lens-rim">
                                        <span className="b3-lens-ring">
                                            <span className="b3-lens-glass">
                                                <span className="b3-lens-glint" />
                                            </span>
                                        </span>
                                    </span>
                                </span>
                                <span className="b3-lid-led" aria-hidden />
                                <span className="b3-lid-brand">
                                    <span className="b3-lid-model">HOENN</span>
                                    <span className="b3-lid-name">POKéDEX</span>
                                </span>
                                <span className="b3-speaker" aria-hidden>
                                    {SPEAKER_SLOTS.map((slot) => (
                                        <span key={slot} />
                                    ))}
                                </span>
                                <span className="b3-screw b3-screw-lid-right" aria-hidden />
                            </div>

                            <div className="b3-hinge-line" aria-hidden>
                                <span className="b3-hinge-barrel b3-hinge-barrel-left" />
                                <span className="b3-hinge-barrel b3-hinge-barrel-right" />
                                <span className="b3-hinge-groove" />
                            </div>

                            <div className="b3-body">
                                <div className="b3-bezel">
                                    <div className="b3-screen">
                                        <div
                                            className={`b3-layout ${collapsed ? 'is-collapsed' : ''} ${
                                                open ? 'is-open' : ''
                                            }`}
                                        >
                                            <aside
                                                id="b3-menu"
                                                ref={panelRef}
                                                className="b3-menu"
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
                                                    className="b3-scrim"
                                                    aria-label="Fechar menu"
                                                    onClick={closeSidebar}
                                                />
                                            ) : null}

                                            <div id="b3-main" className="b3-main" tabIndex={-1}>
                                                {children}
                                            </div>
                                        </div>

                                        <span className="b3-screen-glare" aria-hidden />
                                    </div>
                                </div>

                                <div className="b3-deck" aria-hidden>
                                    <span className="b3-screw b3-screw-deck-left" />

                                    <div className="b3-dpad">
                                        <span className="b3-dpad-arm b3-dpad-up" />
                                        <span className="b3-dpad-arm b3-dpad-right" />
                                        <span className="b3-dpad-arm b3-dpad-down" />
                                        <span className="b3-dpad-arm b3-dpad-left" />
                                        <span className="b3-dpad-center" />
                                    </div>

                                    <div className="b3-deck-center">
                                        <span className="b3-deck-pill">START</span>
                                        <span className="b3-deck-pill">SELECT</span>
                                        <span className="b3-vents">
                                            <span />
                                            <span />
                                            <span />
                                            <span />
                                        </span>
                                    </div>

                                    <div className="b3-ab">
                                        <span className="b3-hardware-button b3-hardware-b">B</span>
                                        <span className="b3-hardware-button b3-hardware-a">A</span>
                                    </div>

                                    <span className="b3-speaker b3-speaker-deck" aria-hidden>
                                        {SPEAKER_SLOTS.slice(0, 5).map((slot) => (
                                            <span key={slot} />
                                        ))}
                                    </span>

                                    <span className="b3-screw b3-screw-deck-right" />
                                </div>
                            </div>

                            <span className="b3-chassis-screw b3-chassis-screw-tl" aria-hidden />
                            <span className="b3-chassis-screw b3-chassis-screw-tr" aria-hidden />
                            <span className="b3-chassis-screw b3-chassis-screw-bl" aria-hidden />
                            <span className="b3-chassis-screw b3-chassis-screw-br" aria-hidden />
                        </div>
                    </div>

                    {!capture ? (
                        <nav className="b3-var-switch" aria-label="Variação do aparelho">
                            <span className="b3-var-label">APARELHO</span>
                            <a
                                href={withB3Direction(currentPath, 'v1')}
                                className={variation === 'v1' ? 'is-active' : ''}
                                aria-current={variation === 'v1' ? 'page' : undefined}
                            >
                                V1 · MESA
                            </a>
                            <a
                                href={withB3Direction(currentPath, 'v2')}
                                className={variation === 'v2' ? 'is-active' : ''}
                                aria-current={variation === 'v2' ? 'page' : undefined}
                            >
                                V2 · TELA
                            </a>
                        </nav>
                    ) : null}
                </div>
            </div>
        </FrameContext.Provider>
    );
}
