import { Link } from '@inertiajs/react';

import { withB3Direction } from '../../lib/direction';
import { useB3Frame } from './B3Frame';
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
} from './B3Icons';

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

export default function B3Sidebar({ variant, active, chat, authenticated, onClose, onCollapse, onNavigate }: Props) {
    const { variation } = useB3Frame();
    const count = conversationCount(chat);
    const time = conversationTime(chat);
    const history = chat ? (
        <>
            <span className="b3-history-title">{conversationTitle(chat)}</span>
            <span className="b3-history-meta">
                {count} {count === 1 ? 'mensagem' : 'mensagens'}
                {time ? ` · ${time}` : ''}
            </span>
        </>
    ) : (
        <span className="b3-history-empty">
            {authenticated ? 'Nenhuma conversa ainda.' : 'Entre para guardar suas conversas.'}
        </span>
    );

    return (
        <div className={`b3-menu-inner ${variant === 'nav' ? 'b3-menu-inner-nav' : ''}`}>
            <div className="b3-menu-bar">
                <span className="b3-menu-bar-label">MENU</span>
                <span className="b3-menu-bar-led" aria-hidden />
                <button
                    type="button"
                    className="b3-icon-button b3-menu-collapse"
                    onClick={onCollapse}
                    aria-label="Recolher menu"
                >
                    <ChevronIcon className="b3-flip-x" />
                </button>
                <button
                    type="button"
                    className="b3-icon-button b3-menu-close"
                    onClick={onClose}
                    aria-label="Fechar menu"
                >
                    <CloseIcon />
                </button>
            </div>

            <Link href={withB3Direction('/', variation)} className="b3-menu-row b3-menu-new" onClick={onNavigate}>
                <span className="b3-menu-cursor" aria-hidden>
                    <ChevronIcon />
                </span>
                <PlusIcon className="b3-menu-icon" />
                <span>NOVO CHAT</span>
            </Link>

            <div className="b3-menu-block">
                <p className="b3-menu-label">CONVERSAS</p>
                {chat ? (
                    <Link
                        href={withB3Direction('/', variation)}
                        className={`b3-menu-row b3-history-row ${active === '/' ? 'is-current' : ''}`}
                        aria-current={active === '/' ? 'page' : undefined}
                        onClick={onNavigate}
                    >
                        <span className="b3-menu-cursor" aria-hidden>
                            <ChevronIcon />
                        </span>
                        <ChatIcon className="b3-menu-icon" />
                        <span className="b3-history-body">{history}</span>
                    </Link>
                ) : (
                    <p className="b3-history-empty b3-history-empty-row">{history}</p>
                )}
            </div>

            <nav className="b3-menu-block b3-menu-nav" aria-label="Navegação principal">
                <p className="b3-menu-label">IR PARA</p>
                {NAV_ITEMS.map((item) => {
                    const Icon = NAV_ICONS[item.href] ?? ChatIcon;

                    return (
                        <Link
                            key={item.href}
                            href={withB3Direction(item.href, variation)}
                            className={`b3-menu-row ${active === item.href ? 'is-current' : ''}`}
                            aria-current={active === item.href ? 'page' : undefined}
                            onClick={onNavigate}
                        >
                            <span className="b3-menu-cursor" aria-hidden>
                                <ChevronIcon />
                            </span>
                            <Icon className="b3-menu-icon" />
                            <span>{item.label}</span>
                        </Link>
                    );
                })}
            </nav>

            <div className="b3-menu-legal">
                <p>{FAN_NOTICE}</p>
                <nav aria-label="Links legais" className="b3-menu-legal-links">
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
