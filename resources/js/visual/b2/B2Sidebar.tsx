import { Link } from '@inertiajs/react';

import { withB2Direction } from '../../lib/direction';
import {
    FAN_NOTICE,
    LEGAL_LINKS,
    NAV_ITEMS,
    conversationCount,
    conversationTime,
    conversationTitle,
    type VisualChat,
} from '../DirectionSidebar';
import {
    AccountIcon,
    CardsIcon,
    ChartIcon,
    ChatIcon,
    ChevronIcon,
    CloseIcon,
    DexIcon,
    NewsIcon,
    PlusIcon,
    TeamIcon,
} from './B2Icons';

const NAV_ICONS: Record<string, typeof ChatIcon> = {
    '/pokedex': DexIcon,
    '/cartas': CardsIcon,
    '/noticias': NewsIcon,
    '/competitivo': ChartIcon,
    '/times': TeamIcon,
    '/perfil': AccountIcon,
};

interface Props {
    variant: 'dex' | 'nav';
    active: string;
    chat: VisualChat | null;
    authenticated: boolean;
    onClose: () => void;
    onCollapse: () => void;
    onNavigate: () => void;
}

export default function B2Sidebar({ variant, active, chat, authenticated, onClose, onCollapse, onNavigate }: Props) {
    const count = conversationCount(chat);
    const time = conversationTime(chat);
    const history = chat ? (
        <>
            <span className="b2-history-title">{conversationTitle(chat)}</span>
            <span className="b2-history-meta">
                {count} {count === 1 ? 'mensagem' : 'mensagens'}
                {time ? ` · ${time}` : ''}
            </span>
        </>
    ) : (
        <span className="b2-history-empty">
            {authenticated ? 'Nenhuma conversa ainda.' : 'Entre para guardar suas conversas.'}
        </span>
    );

    return (
        <div className={`b2-menu-inner ${variant === 'nav' ? 'b2-menu-inner-nav' : ''}`}>
            <div className="b2-menu-bar">
                <span className="b2-menu-bar-label">MENU</span>
                <span className="b2-menu-bar-led" aria-hidden />
                <button
                    type="button"
                    className="b2-icon-button b2-menu-collapse"
                    onClick={onCollapse}
                    aria-label="Recolher menu"
                >
                    <ChevronIcon className="b2-flip-x" />
                </button>
                <button
                    type="button"
                    className="b2-icon-button b2-menu-close"
                    onClick={onClose}
                    aria-label="Fechar menu"
                >
                    <CloseIcon />
                </button>
            </div>

            <Link href={withB2Direction('/')} className="b2-menu-row b2-menu-new" onClick={onNavigate}>
                <span className="b2-menu-cursor" aria-hidden>
                    <ChevronIcon />
                </span>
                <PlusIcon className="b2-menu-icon" />
                <span>NOVO CHAT</span>
            </Link>

            <div className="b2-menu-block">
                <p className="b2-menu-label">CONVERSAS</p>
                {chat ? (
                    <Link
                        href={withB2Direction('/')}
                        className={`b2-menu-row b2-history-row ${active === '/' ? 'is-current' : ''}`}
                        aria-current={active === '/' ? 'page' : undefined}
                        onClick={onNavigate}
                    >
                        <span className="b2-menu-cursor" aria-hidden>
                            <ChevronIcon />
                        </span>
                        <ChatIcon className="b2-menu-icon" />
                        <span className="b2-history-body">{history}</span>
                    </Link>
                ) : (
                    <p className="b2-history-empty b2-history-empty-row">{history}</p>
                )}
            </div>

            <nav className="b2-menu-block b2-menu-nav" aria-label="Navegação principal">
                <p className="b2-menu-label">IR PARA</p>
                {NAV_ITEMS.map((item) => {
                    const Icon = NAV_ICONS[item.href] ?? ChatIcon;

                    return (
                        <Link
                            key={item.href}
                            href={withB2Direction(item.href)}
                            className={`b2-menu-row ${active === item.href ? 'is-current' : ''}`}
                            aria-current={active === item.href ? 'page' : undefined}
                            onClick={onNavigate}
                        >
                            <span className="b2-menu-cursor" aria-hidden>
                                <ChevronIcon />
                            </span>
                            <Icon className="b2-menu-icon" />
                            <span>{item.label}</span>
                        </Link>
                    );
                })}
            </nav>

            <div className="b2-menu-legal">
                <p>{FAN_NOTICE}</p>
                <nav aria-label="Links legais" className="b2-menu-legal-links">
                    {LEGAL_LINKS.map((item) => (
                        <Link key={item.href} href={item.href} onClick={undefined}>
                            {item.label}
                        </Link>
                    ))}
                </nav>
            </div>
        </div>
    );
}
