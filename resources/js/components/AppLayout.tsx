import { Link, router, usePage } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';

const NAV_ITEMS = [
    { href: '/', label: 'Início', short: 'Início', icon: 'home' },
    { href: '/pokedex', label: 'Pokédex', short: 'Pokédex', icon: 'book' },
    { href: '/cartas', label: 'Cartas & preços', short: 'Cartas', icon: 'card' },
    { href: '/noticias', label: 'Notícias', short: 'Notícias', icon: 'news' },
    { href: '/competitivo', label: 'Competitivo', short: 'Meta', icon: 'chart' },
    { href: '/times', label: 'Times', short: 'Times', icon: 'team' },
    { href: '/perfil', label: 'Conta', short: 'Conta', icon: 'user' },
];

const MOBILE_ITEMS = NAV_ITEMS.slice(0, 4);

interface Props {
    children: ReactNode;
    active?: string;
    fit?: boolean;
}

function activeHref(url: string): string {
    const path = url.split('?')[0] ?? '/';

    if (path === '/') {
        return '/';
    }

    const match = NAV_ITEMS.map((item) => item.href)
        .filter((href) => href !== '/')
        .sort((a, b) => b.length - a.length)
        .find((href) => path.startsWith(href));

    if (match) {
        return match;
    }

    if (
        ['/login', '/register', '/forgot-password', '/reset-password', '/verify-email', '/conta'].some((prefix) =>
            path.startsWith(prefix),
        )
    ) {
        return '/perfil';
    }

    return '';
}

export default function AppLayout({ children, active, fit = false }: Props) {
    const { url } = usePage();
    const selected = active ?? activeHref(url);
    const initialQuery = new URLSearchParams(url.split('?')[1] ?? '').get('q') ?? '';
    const [query, setQuery] = useState(initialQuery);
    const [menuOpen, setMenuOpen] = useState(false);
    const closeRef = useRef<HTMLButtonElement>(null);
    const moreRef = useRef<HTMLButtonElement>(null);
    const menuRef = useRef<HTMLDivElement>(null);
    const moreActive = NAV_ITEMS.slice(4).some((item) => item.href === selected);

    const closeMenu = useCallback(() => {
        setMenuOpen(false);
        moreRef.current?.focus();
    }, []);

    useEffect(() => {
        if (!menuOpen) {
            return;
        }

        closeRef.current?.focus();

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                event.preventDefault();
                closeMenu();
                return;
            }

            if (event.key !== 'Tab' || !menuRef.current) {
                return;
            }

            const focusable = Array.from(
                menuRef.current.querySelectorAll<HTMLElement>(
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
    }, [menuOpen, closeMenu]);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        const search = query.trim();
        setMenuOpen(false);
        router.get('/buscar', search ? { q: search } : {}, { preserveScroll: true });
    }

    return (
        <div
            className={`relative flex flex-col bg-paper text-ink ${
                fit ? 'h-[calc(100dvh-4.5rem)] overflow-hidden lg:h-dvh' : 'min-h-[calc(100dvh-4.5rem)] lg:min-h-dvh'
            }`}
        >
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:absolute focus:left-3 focus:top-3 focus:z-[60] focus:border focus:border-ink focus:bg-gold focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-ink"
            >
                Pular para o conteúdo
            </a>

            <header className="sticky top-0 z-40 border-b-2 border-ink bg-paper/95">
                <div className="mx-auto max-w-[78rem] px-4 sm:px-6 lg:px-8">
                    <div className="flex items-center justify-between gap-3 py-3">
                        <Link href="/" className="group flex items-center gap-3" aria-label="Claudemon, início">
                            <PokeballMark />
                            <span className="leading-none">
                                <span className="font-display block text-2xl tracking-[0.02em] text-ink sm:text-[1.7rem]">
                                    Claudemon
                                </span>
                                <span className="t-label mt-0.5 block text-[0.58rem] text-ink-soft">
                                    Caderno de campo
                                </span>
                            </span>
                        </Link>

                        <form
                            onSubmit={submitSearch}
                            className="hidden min-w-0 flex-1 items-center justify-end gap-2 md:flex"
                        >
                            <label htmlFor="global-search" className="sr-only">
                                Buscar Pokémon, cartas, notícias ou competitivo
                            </label>
                            <input
                                id="global-search"
                                value={query}
                                onChange={(event) => setQuery(event.target.value)}
                                placeholder="Buscar no caderno..."
                                className="field h-10 max-w-xs flex-1 py-1.5 text-sm"
                            />
                            <button type="submit" className="btn btn-primary h-10 min-h-0 px-3 text-xs">
                                Buscar
                            </button>
                        </form>

                        <div className="flex items-center gap-2 md:hidden">
                            <Link href="/buscar" className="btn h-10 min-h-0 w-10 p-0" aria-label="Abrir busca">
                                <Icon name="search" className="h-4 w-4" />
                            </Link>
                        </div>
                    </div>

                    <nav aria-label="Navegação principal" className="hidden items-end gap-1 lg:flex">
                        {NAV_ITEMS.map((item) => {
                            const isActive = selected === item.href;

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={`-mb-[2px] border border-ink/30 border-b-0 px-3.5 py-2 font-mono text-[0.66rem] font-semibold tracking-[0.08em] uppercase transition-colors ${
                                        isActive
                                            ? 'translate-y-[1px] border-t-[3px] border-t-combusken bg-paper-light text-ink'
                                            : 'bg-paper-deep text-ink-soft hover:bg-paper-light hover:text-ink'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            );
                        })}
                    </nav>
                </div>
            </header>

            <div id="main-content" className={`flex min-h-0 flex-1 flex-col ${fit ? 'overflow-hidden' : ''}`}>
                {children}
            </div>

            <footer className={`border-t-2 border-ink bg-paper-deep ${fit ? '' : 'pb-16'} lg:pb-0`}>
                <div className="mx-auto max-w-[78rem] px-4 py-4 sm:px-6 sm:py-5 lg:px-8">
                    <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                        <p className="max-w-2xl text-[0.72rem] leading-relaxed text-ink-soft">
                            Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou
                            Game Freak. Dados públicos de PokéAPI, TCGdex e Smogon. Preços são referências, não ofertas
                            de venda.
                        </p>
                        <span className="hidden shrink-0 self-start sm:inline-flex">
                            <span className="stamp">Claudemon · caderno de campo</span>
                        </span>
                    </div>
                    <nav
                        aria-label="Links legais"
                        className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[0.72rem] font-semibold"
                    >
                        <Link href="/privacidade" className="link">
                            Privacidade
                        </Link>
                        <Link href="/termos" className="link">
                            Termos de uso
                        </Link>
                        <Link href="/cookies" className="link">
                            Cookies
                        </Link>
                        <Link href="/contato" className="link">
                            Contato
                        </Link>
                        <a
                            href="https://github.com/ferforastieri/Claudemon/issues"
                            target="_blank"
                            rel="noreferrer"
                            className="link"
                        >
                            Issues do projeto
                        </a>
                    </nav>
                </div>
            </footer>

            <nav
                aria-label="Navegação móvel"
                className="fixed inset-x-0 bottom-0 z-40 grid grid-cols-5 border-t-2 border-ink bg-paper-light lg:hidden"
            >
                {MOBILE_ITEMS.map((item) => {
                    const isActive = selected === item.href;

                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={isActive ? 'page' : undefined}
                            className={`flex min-h-16 flex-col items-center justify-center gap-1 border-r border-rule/70 px-1 py-2 font-mono text-[0.6rem] font-semibold tracking-[0.04em] whitespace-nowrap uppercase last:border-r-0 ${
                                isActive ? 'bg-torchic-soft text-ink' : 'text-ink-soft'
                            }`}
                        >
                            <Icon name={item.icon} className="h-4 w-4" />
                            {item.short}
                        </Link>
                    );
                })}
                <button
                    ref={moreRef}
                    type="button"
                    onClick={() => setMenuOpen(true)}
                    aria-expanded={menuOpen}
                    aria-controls="mobile-menu"
                    className={`flex min-h-16 flex-col items-center justify-center gap-1 border-l border-rule/70 px-1 py-2 font-mono text-[0.6rem] font-semibold tracking-[0.04em] whitespace-nowrap uppercase ${
                        moreActive ? 'bg-torchic-soft text-ink' : 'text-ink-soft'
                    }`}
                >
                    <Icon name="menu" className="h-4 w-4" />
                    Mais
                </button>
            </nav>

            {menuOpen ? (
                <div className="fixed inset-0 z-50 lg:hidden">
                    <button
                        type="button"
                        aria-label="Fechar menu"
                        onClick={closeMenu}
                        className="absolute inset-0 h-full w-full bg-ink/40"
                    />
                    <div
                        ref={menuRef}
                        id="mobile-menu"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Mais navegação"
                        className="absolute inset-x-0 bottom-0 max-h-[82dvh] overflow-y-auto border-t-2 border-ink bg-paper-light px-5 pt-4 pb-24"
                    >
                        <div className="flex items-center justify-between">
                            <p className="font-display text-2xl">Mais</p>
                            <button
                                ref={closeRef}
                                type="button"
                                onClick={closeMenu}
                                className="btn h-10 min-h-0 w-10 p-0"
                                aria-label="Fechar menu"
                            >
                                <Icon name="close" className="h-4 w-4" />
                            </button>
                        </div>

                        <form onSubmit={submitSearch} className="mt-4 flex gap-2">
                            <label htmlFor="mobile-search" className="sr-only">
                                Buscar no site
                            </label>
                            <input
                                id="mobile-search"
                                value={query}
                                onChange={(event) => setQuery(event.target.value)}
                                placeholder="Buscar no caderno..."
                                className="field flex-1 text-sm"
                            />
                            <button type="submit" className="btn btn-primary px-3 text-xs">
                                Buscar
                            </button>
                        </form>

                        <div className="mt-5 grid grid-cols-2 gap-x-4 gap-y-1">
                            {NAV_ITEMS.slice(4).map((item) => (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    onClick={closeMenu}
                                    aria-current={selected === item.href ? 'page' : undefined}
                                    className="border-b border-rule py-2 text-sm font-semibold"
                                >
                                    {item.label}
                                </Link>
                            ))}
                            <Link
                                href="/buscar"
                                onClick={closeMenu}
                                aria-current={selected === '/buscar' ? 'page' : undefined}
                                className="border-b border-rule py-2 text-sm font-semibold"
                            >
                                Busca global
                            </Link>
                        </div>

                        <div className="mt-5 flex flex-wrap gap-x-4 gap-y-2 text-xs text-ink-soft">
                            <Link href="/privacidade" onClick={closeMenu} className="link">
                                Privacidade
                            </Link>
                            <Link href="/termos" onClick={closeMenu} className="link">
                                Termos
                            </Link>
                            <Link href="/cookies" onClick={closeMenu} className="link">
                                Cookies
                            </Link>
                            <Link href="/contato" onClick={closeMenu} className="link">
                                Contato
                            </Link>
                        </div>
                    </div>
                </div>
            ) : null}
        </div>
    );
}

function PokeballMark() {
    return (
        <svg viewBox="0 0 48 48" aria-hidden className="h-9 w-9 shrink-0">
            <circle cx="24" cy="24" r="20" fill="#FAF1DD" stroke="#1E1611" strokeWidth="2.4" />
            <path d="M4.8 24a19.2 19.2 0 0 1 38.4 0Z" fill="#E4572E" />
            <path d="M4 24h40" stroke="#1E1611" strokeWidth="3" />
            <circle cx="24" cy="24" r="7.5" fill="#FAF1DD" stroke="#1E1611" strokeWidth="2.4" />
            <circle cx="24" cy="24" r="3.2" fill="#1E1611" />
        </svg>
    );
}

function Icon({ name, className = 'h-4 w-4' }: { name: string; className?: string }) {
    const common = {
        viewBox: '0 0 24 24',
        fill: 'none',
        stroke: 'currentColor',
        strokeWidth: 1.8,
        strokeLinecap: 'round' as const,
        strokeLinejoin: 'round' as const,
        'aria-hidden': true,
        className,
    };

    switch (name) {
        case 'home':
            return (
                <svg {...common}>
                    <path d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1Z" />
                </svg>
            );
        case 'book':
            return (
                <svg {...common}>
                    <path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5Z" />
                    <path d="M4 5.5v16M8 7h8M8 11h6" />
                </svg>
            );
        case 'card':
            return (
                <svg {...common}>
                    <rect x="3" y="5" width="18" height="14" rx="1.5" />
                    <path d="M3 9h18M7 14h4" />
                </svg>
            );
        case 'news':
            return (
                <svg {...common}>
                    <path d="M5 4h14v16H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z" />
                    <path d="M7 8h8M7 12h10M7 16h6" />
                </svg>
            );
        case 'chart':
            return (
                <svg {...common}>
                    <path d="M4 20V4M4 20h16M8 17v-5M12 17V8M16 17v-7M20 17V6" />
                </svg>
            );
        case 'team':
            return (
                <svg {...common}>
                    <circle cx="9" cy="8" r="3" />
                    <path d="M3 20a6 6 0 0 1 12 0M16 5a3 3 0 0 1 0 6M17 20a5 5 0 0 0-3-4.6" />
                </svg>
            );
        case 'user':
            return (
                <svg {...common}>
                    <circle cx="12" cy="8" r="4" />
                    <path d="M4 21a8 8 0 0 1 16 0" />
                </svg>
            );
        case 'search':
            return (
                <svg {...common}>
                    <circle cx="11" cy="11" r="7" />
                    <path d="m16 16 5 5" />
                </svg>
            );
        case 'menu':
            return (
                <svg {...common}>
                    <path d="M4 7h16M4 12h16M4 17h16" />
                </svg>
            );
        case 'close':
            return (
                <svg {...common}>
                    <path d="m6 6 12 12M18 6 6 18" />
                </svg>
            );
        default:
            return null;
    }
}
