import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { withDirection, type VisualDirection } from '../lib/direction';

export interface VisualCitation {
    source: string;
    url: string | null;
    label: string;
    retrievedAt: string;
}

export interface VisualMessage {
    role: string;
    content: string;
    model?: string | null;
    totalTokens?: number | null;
    citations?: VisualCitation[];
    createdAt?: string;
}

export interface VisualChat {
    conversationId: number;
    messages: VisualMessage[];
}

export const NAV_ITEMS = [
    { href: '/pokedex', label: 'Pokédex', short: 'Pokédex' },
    { href: '/cartas', label: 'Cartas & preços', short: 'Cartas' },
    { href: '/noticias', label: 'Notícias', short: 'Notícias' },
    { href: '/competitivo', label: 'Competitivo', short: 'Meta' },
    { href: '/times', label: 'Times', short: 'Times' },
    { href: '/perfil', label: 'Conta', short: 'Conta' },
];

export const LEGAL_LINKS = [
    { href: '/privacidade', label: 'Privacidade' },
    { href: '/termos', label: 'Termos' },
    { href: '/cookies', label: 'Cookies' },
    { href: '/contato', label: 'Contato' },
];

export const FAN_NOTICE =
    'Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou Game Freak.';

export function conversationTitle(chat: VisualChat | null): string {
    const first = chat?.messages.find((message) => message.role === 'user');

    if (!first) {
        return 'Conversa atual';
    }

    const text = first.content.replace(/\s+/g, ' ').trim();

    return text.length > 46 ? `${text.slice(0, 46)}…` : text;
}

export function conversationCount(chat: VisualChat | null): number {
    return chat?.messages.length ?? 0;
}

export function conversationTime(chat: VisualChat | null): string {
    const last = chat?.messages.at(-1);

    if (!last?.createdAt) {
        return '';
    }

    const date = new Date(last.createdAt);

    if (Number.isNaN(date.getTime())) {
        return '';
    }

    return new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: '2-digit' }).format(date);
}

interface Props {
    direction: VisualDirection;
    active: string;
    chat: VisualChat | null;
    authenticated: boolean;
    collapsed: boolean;
    onToggleCollapse: () => void;
    onClose: () => void;
    onNavigate?: () => void;
}

function NavLink({
    href,
    label,
    active,
    direction,
    className,
    children,
    onNavigate,
}: {
    href: string;
    label: string;
    active: boolean;
    direction: VisualDirection;
    className: string;
    children?: ReactNode;
    onNavigate?: () => void;
}) {
    return (
        <Link
            href={withDirection(href, direction)}
            title={label}
            aria-current={active ? 'page' : undefined}
            className={className}
            onClick={onNavigate}
        >
            {children}
            <span>{label}</span>
        </Link>
    );
}

function LegalLinks({ className }: { className?: string }) {
    return (
        <nav aria-label="Links legais" className={className}>
            {LEGAL_LINKS.map((item) => (
                <Link key={item.href} href={item.href} onClick={undefined}>
                    {item.label}
                </Link>
            ))}
        </nav>
    );
}

export default function DirectionSidebar({
    direction,
    active,
    chat,
    authenticated,
    collapsed,
    onToggleCollapse,
    onClose,
    onNavigate,
}: Props) {
    const historyTitle = conversationTitle(chat);
    const count = conversationCount(chat);
    const time = conversationTime(chat);

    const history = chat ? (
        <span className="vd-history-row">
            <span className="vd-history-title">{historyTitle}</span>
            <span className="vd-history-meta">
                {count} {count === 1 ? 'mensagem' : 'mensagens'}
                {time ? ` · ${time}` : ''}
            </span>
        </span>
    ) : (
        <span className="vd-history-empty">
            {authenticated ? 'Nenhuma conversa ainda.' : 'Entre para guardar suas conversas.'}
        </span>
    );

    if (direction === 'a') {
        return (
            <div className={`va-spine-inner ${collapsed ? 'is-collapsed' : ''}`}>
                <div className="va-spine-head">
                    <p className="va-kicker">arquivo de campo · 001</p>
                    <p className="va-brand">Claudemon</p>
                    <p className="va-brand-sub">assistente pokémon</p>
                    <button
                        type="button"
                        className="va-collapse"
                        onClick={onToggleCollapse}
                        aria-label={collapsed ? 'Expandir índice' : 'Recolher índice'}
                        aria-expanded={!collapsed}
                    >
                        <span aria-hidden>{collapsed ? '»' : '«'}</span>
                    </button>
                    <button
                        type="button"
                        className="vd-drawer-close va-drawer-close"
                        onClick={onClose}
                        aria-label="Fechar índice"
                    >
                        ×
                    </button>
                </div>

                <Link href={withDirection('/', direction)} className="va-new" onClick={onNavigate}>
                    <span aria-hidden>+</span> Novo chat
                </Link>

                <nav aria-label="Seções do arquivo" className="va-tabs">
                    <p className="va-label">Índice</p>
                    {NAV_ITEMS.map((item, index) => (
                        <NavLink
                            key={item.href}
                            href={item.href}
                            label={item.label}
                            active={active === item.href}
                            direction={direction}
                            className="va-tab"
                            onNavigate={onNavigate}
                        >
                            <span className="va-tab-no" aria-hidden>
                                {String(index + 1).padStart(2, '0')}
                            </span>
                        </NavLink>
                    ))}
                </nav>

                <div className="va-history">
                    <p className="va-label">Ficha em uso</p>
                    {chat ? (
                        <Link href={withDirection('/', direction)} className="va-history-card" onClick={onNavigate}>
                            {history}
                        </Link>
                    ) : (
                        <p className="va-history-empty">{history}</p>
                    )}
                </div>

                <div className="va-legal">
                    <p>{FAN_NOTICE}</p>
                    <p className="va-legal-links">
                        {LEGAL_LINKS.map((item) => (
                            <Link key={item.href} href={item.href}>
                                {item.label}
                            </Link>
                        ))}
                    </p>
                </div>
            </div>
        );
    }

    if (direction === 'b') {
        return (
            <div className={`vb-panel-inner ${collapsed ? 'is-collapsed' : ''}`}>
                <div className="vb-panel-head">
                    <p className="vb-pixel">Histórico</p>
                    <div className="vb-panel-actions">
                        <button
                            type="button"
                            className="vb-icon-btn vb-collapse-btn"
                            onClick={onToggleCollapse}
                            aria-label={collapsed ? 'Expandir painel' : 'Recolher painel'}
                            aria-expanded={!collapsed}
                        >
                            <span aria-hidden>{collapsed ? '»' : '«'}</span>
                        </button>
                        <button
                            type="button"
                            className="vb-icon-btn vd-drawer-close"
                            onClick={onClose}
                            aria-label="Fechar menu"
                        >
                            ×
                        </button>
                    </div>
                </div>

                <Link href={withDirection('/', direction)} className="vb-new" onClick={onNavigate}>
                    <span className="vb-plus" aria-hidden>
                        +
                    </span>
                    <span>Novo chat</span>
                </Link>

                <div className="vb-history-block">
                    <p className="vb-pixel vb-muted">Última conversa</p>
                    {chat ? (
                        <Link href={withDirection('/', direction)} className="vb-history-row" onClick={onNavigate}>
                            <span className="vb-led" aria-hidden />
                            {history}
                        </Link>
                    ) : (
                        <p className="vb-history-empty">{history}</p>
                    )}
                </div>

                <nav aria-label="Navegação do aparelho" className="vb-nav">
                    <p className="vb-pixel vb-muted">Navegar</p>
                    {NAV_ITEMS.map((item) => (
                        <NavLink
                            key={item.href}
                            href={item.href}
                            label={item.short}
                            active={active === item.href}
                            direction={direction}
                            className="vb-nav-item"
                            onNavigate={onNavigate}
                        >
                            <span className="vb-nav-square" aria-hidden />
                        </NavLink>
                    ))}
                </nav>

                <div className="vb-legal">
                    <p>{FAN_NOTICE}</p>
                    <LegalLinks className="vb-legal-links" />
                </div>
            </div>
        );
    }

    return (
        <div className={`vc-sidebar-inner ${collapsed ? 'is-collapsed' : ''}`}>
            <div className="vc-brand">
                <span className="vc-brand-mark" aria-hidden />
                <div>
                    <p className="vc-brand-name">Claudemon</p>
                    <p className="vc-brand-sub">assistente pokémon</p>
                </div>
                <button
                    type="button"
                    className="vc-icon-btn vc-collapse"
                    onClick={onToggleCollapse}
                    aria-label={collapsed ? 'Expandir menu' : 'Recolher menu'}
                    aria-expanded={!collapsed}
                >
                    <span aria-hidden>{collapsed ? '»' : '«'}</span>
                </button>
                <button
                    type="button"
                    className="vc-icon-btn vd-drawer-close vc-drawer-close"
                    onClick={onClose}
                    aria-label="Fechar menu"
                >
                    ×
                </button>
            </div>

            <Link href={withDirection('/', direction)} className="vc-new" onClick={onNavigate}>
                <span className="vc-new-plus" aria-hidden>
                    +
                </span>
                Novo chat
            </Link>

            <div className="vc-history">
                <p className="vc-label">Histórico</p>
                {chat ? (
                    <Link href={withDirection('/', direction)} className="vc-history-item" onClick={onNavigate}>
                        <span className="vc-history-dot" aria-hidden />
                        {history}
                    </Link>
                ) : (
                    <p className="vc-history-empty">{history}</p>
                )}
            </div>

            <nav aria-label="Navegação principal" className="vc-nav">
                {NAV_ITEMS.map((item) => (
                    <NavLink
                        key={item.href}
                        href={item.href}
                        label={item.label}
                        active={active === item.href}
                        direction={direction}
                        className="vc-nav-item"
                        onNavigate={onNavigate}
                    />
                ))}
            </nav>

            <div className="vc-legal">
                <p>{FAN_NOTICE}</p>
                <LegalLinks className="vc-legal-links" />
            </div>
        </div>
    );
}
