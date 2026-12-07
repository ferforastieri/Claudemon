import { Link, router, usePage } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

const NAV_ITEMS = [
    { href: '/', label: 'Início' },
    { href: '/pokedex', label: 'Pokédex' },
    { href: '/cartas', label: 'Cartas & preços' },
    { href: '/noticias', label: 'Notícias' },
    { href: '/competitivo', label: 'Competitivo' },
    { href: '/times', label: 'Times' },
];

interface Props {
    children: ReactNode;
    active?: string;
}

export default function AppLayout({ children, active }: Props) {
    const { url } = usePage();
    const initialQuery = new URLSearchParams(url.split('?')[1] ?? '').get('q') ?? '';
    const [query, setQuery] = useState(initialQuery);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        const search = query.trim();
        router.get('/buscar', search ? { q: search } : {}, { preserveScroll: true });
    }

    return (
        <div className="relative min-h-dvh overflow-x-hidden bg-[#070b12] text-slate-100">
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-50 focus:rounded-full focus:bg-emerald-400 focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-[#04110c]"
            >
                Pular para o conteúdo
            </a>
            <div
                aria-hidden
                className="pointer-events-none absolute inset-x-0 top-0 h-[36rem] bg-[radial-gradient(ellipse_at_top,rgba(16,185,129,0.16),transparent_60%),radial-gradient(ellipse_at_80%_10%,rgba(250,204,21,0.09),transparent_45%)]"
            />

            <header className="sticky top-0 z-30 border-b border-white/5 bg-[#070b12]/80 backdrop-blur-xl">
                <nav
                    aria-label="Navegação principal"
                    className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-4 sm:px-6 lg:px-8"
                >
                    <Link href="/" className="group flex items-center gap-3">
                        <PokeballMark />
                        <span className="flex flex-col leading-none">
                            <span className="text-base font-semibold tracking-[0.18em] text-white uppercase">
                                Claudemon
                            </span>
                            <span className="mt-1 text-[0.65rem] tracking-[0.22em] text-emerald-300/80 uppercase">
                                Pokédex &amp; TCG
                            </span>
                        </span>
                    </Link>

                    <form
                        onSubmit={submitSearch}
                        className="order-3 flex w-full min-w-0 items-center gap-2 rounded-full border border-white/10 bg-white/[0.03] p-1 sm:order-none sm:w-auto sm:max-w-xs sm:flex-1"
                    >
                        <label htmlFor="global-search" className="sr-only">
                            Buscar Pokémon, cartas, notícias ou competitivo
                        </label>
                        <input
                            id="global-search"
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                            placeholder="Buscar no site..."
                            className="min-w-0 flex-1 bg-transparent px-3 py-1.5 text-sm text-white outline-none placeholder:text-slate-500"
                        />
                        <button
                            type="submit"
                            className="rounded-full bg-emerald-400/15 px-3 py-1.5 text-xs font-semibold text-emerald-200 hover:bg-emerald-400/25"
                        >
                            Buscar
                        </button>
                    </form>

                    <div className="flex items-center gap-1 rounded-full border border-white/10 bg-white/[0.03] p-1">
                        {NAV_ITEMS.map((item) => {
                            const isActive = active === item.href;

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={`rounded-full px-3 py-2 text-sm font-medium transition sm:px-4 ${
                                        isActive
                                            ? 'bg-emerald-400/15 text-emerald-200 shadow-[inset_0_0_0_1px_rgba(52,211,153,0.25)]'
                                            : 'text-slate-300 hover:bg-white/5 hover:text-white'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            );
                        })}
                    </div>
                </nav>
            </header>

            <div id="main-content">{children}</div>

            <footer className="border-t border-white/5 bg-black/20">
                <div className="mx-auto flex max-w-7xl flex-col gap-5 px-4 py-8 text-sm text-slate-400 sm:px-6 lg:px-8">
                    <div className="flex flex-col gap-2 sm:flex-row sm:items-start sm:justify-between">
                        <p className="max-w-2xl">
                            Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou
                            Game Freak. Dados públicos de PokéAPI, TCGdex e Smogon. Preços são referências, não ofertas
                            de venda.
                        </p>
                        <p className="shrink-0 text-slate-500">Claudemon</p>
                    </div>
                    <nav aria-label="Links legais" className="flex flex-wrap gap-x-5 gap-y-2 text-xs">
                        <Link href="/privacidade" className="hover:text-emerald-200">
                            Privacidade
                        </Link>
                        <Link href="/termos" className="hover:text-emerald-200">
                            Termos de uso
                        </Link>
                        <Link href="/cookies" className="hover:text-emerald-200">
                            Cookies
                        </Link>
                        <Link href="/contato" className="hover:text-emerald-200">
                            Contato
                        </Link>
                    </nav>
                </div>
            </footer>
        </div>
    );
}

function PokeballMark() {
    return (
        <svg viewBox="0 0 64 64" aria-hidden className="h-10 w-10 drop-shadow-[0_0_18px_rgba(16,185,129,0.35)]">
            <circle cx="32" cy="32" r="28" fill="#f8fafc" />
            <path d="M4 32a28 28 0 0 1 56 0Z" fill="#ef4444" />
            <rect x="4" y="29.5" width="56" height="5" fill="#0f172a" />
            <circle cx="32" cy="32" r="10" fill="#0f172a" />
            <circle cx="32" cy="32" r="5.5" fill="#f8fafc" />
        </svg>
    );
}
