import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import {
    FAN_NOTICE,
    LEGAL_LINKS,
    NAV_ITEMS,
    conversationCount,
    conversationTime,
    conversationTitle,
    type ChatData,
} from './types';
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
    SearchIcon,
    TeamIcon,
} from './PokedexIcons';

const NAV_ICONS: Record<string, typeof ChatIcon> = {
    '/': ChatIcon,
    '/pokedex': DexIcon,
    '/cartas': CardsIcon,
    '/noticias': NewsIcon,
    '/competitivo': ChartIcon,
    '/times': TeamIcon,
    '/buscar': SearchIcon,
    '/perfil': AccountIcon,
};

interface Props {
    variant: 'dex' | 'nav';
    active: string;
    chat: ChatData | null;
    authenticated: boolean;
    onClose: () => void;
    onCollapse: () => void;
    onNavigate: () => void;
}

export default function PokedexSidebar({
    variant,
    active,
    chat,
    authenticated,
    onClose,
    onCollapse,
    onNavigate,
}: Props) {
    const [query, setQuery] = useState('');
    const count = conversationCount(chat);
    const time = conversationTime(chat);
    const history = chat ? (
        <>
            <span className="dex-history-title">{conversationTitle(chat)}</span>
            <span className="dex-history-meta">
                {count} {count === 1 ? 'mensagem' : 'mensagens'}
                {time ? ` · ${time}` : ''}
            </span>
        </>
    ) : (
        <span className="dex-history-empty">
            {authenticated ? 'Nenhuma conversa ainda.' : 'Entre para guardar suas conversas.'}
        </span>
    );

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        const term = query.trim();
        onNavigate();
        router.get('/buscar', term ? { q: term } : {}, { preserveScroll: true });
    }

    return (
        <div className={`dex-menu-inner ${variant === 'nav' ? 'dex-menu-inner-nav' : ''}`}>
            <div className="dex-menu-bar">
                <span className="dex-menu-bar-label">MENU</span>
                <span className="dex-menu-bar-led" aria-hidden />
                <button
                    type="button"
                    className="dex-icon-button dex-menu-collapse"
                    onClick={onCollapse}
                    aria-label="Recolher menu"
                >
                    <ChevronIcon className="dex-flip-x" />
                </button>
                <button
                    type="button"
                    className="dex-icon-button dex-menu-close"
                    onClick={onClose}
                    aria-label="Fechar menu"
                >
                    <CloseIcon />
                </button>
            </div>

            <Link href="/" className="dex-menu-row dex-menu-new" onClick={onNavigate}>
                <span className="dex-menu-cursor" aria-hidden>
                    <ChevronIcon />
                </span>
                <PlusIcon className="dex-menu-icon" />
                <span>NOVO CHAT</span>
            </Link>

            <form onSubmit={submitSearch} className="dex-menu-search" role="search">
                <label htmlFor="dex-menu-search">BUSCAR NO SITE</label>
                <div className="dex-menu-search-box">
                    <SearchIcon aria-hidden />
                    <input
                        id="dex-menu-search"
                        value={query}
                        onChange={(event) => setQuery(event.target.value)}
                        placeholder="pikachu, carta, notícia…"
                        autoComplete="off"
                    />
                    <button type="submit">IR</button>
                </div>
            </form>

            <div className="dex-menu-block">
                <p className="dex-menu-label">CONVERSAS</p>
                {chat ? (
                    <Link
                        href="/"
                        className={`dex-menu-row dex-history-row ${active === '/' ? 'is-current' : ''}`}
                        aria-current={active === '/' ? 'page' : undefined}
                        onClick={onNavigate}
                    >
                        <span className="dex-menu-cursor" aria-hidden>
                            <ChevronIcon />
                        </span>
                        <ChatIcon className="dex-menu-icon" />
                        <span className="dex-history-body">{history}</span>
                    </Link>
                ) : (
                    <p className="dex-history-empty dex-history-empty-row">{history}</p>
                )}
            </div>

            <nav className="dex-menu-block dex-menu-nav" aria-label="Navegação principal">
                <p className="dex-menu-label">IR PARA</p>
                {NAV_ITEMS.filter((item) => item.href !== '/').map((item) => {
                    const Icon = NAV_ICONS[item.href] ?? ChatIcon;

                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            className={`dex-menu-row ${active === item.href ? 'is-current' : ''}`}
                            aria-current={active === item.href ? 'page' : undefined}
                            onClick={onNavigate}
                        >
                            <span className="dex-menu-cursor" aria-hidden>
                                <ChevronIcon />
                            </span>
                            <Icon className="dex-menu-icon" />
                            <span>{item.label}</span>
                        </Link>
                    );
                })}
            </nav>

            <div className="dex-menu-legal">
                <p>{FAN_NOTICE}</p>
                <nav aria-label="Links legais" className="dex-menu-legal-links">
                    {LEGAL_LINKS.map((item) => (
                        <Link key={item.href} href={item.href} onClick={onNavigate}>
                            {item.label}
                        </Link>
                    ))}
                </nav>
            </div>
        </div>
    );
}
