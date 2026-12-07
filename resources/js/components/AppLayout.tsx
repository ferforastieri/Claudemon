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
    chat?: boolean;
}

export default function AppLayout({ children, active, chat = false }: Props) {
    const { url } = usePage();
    const initialQuery = new URLSearchParams(url.split('?')[1] ?? '').get('q') ?? '';
    const [query, setQuery] = useState(initialQuery);

    function submitSearch(event: FormEvent) {
        event.preventDefault();
        const search = query.trim();
        router.get('/buscar', search ? { q: search } : {}, { preserveScroll: true });
    }

    return (
        <div
            className={`relative flex flex-col overflow-x-hidden bg-[#120A07] text-[#FFF3DC] ${
                chat ? 'h-dvh overflow-hidden' : 'min-h-dvh'
            }`}
        >
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-50 focus:rounded-full focus:bg-[#F2B705] focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-[#1A0F0A]"
            >
                Pular para o conteúdo
            </a>
            <div
                aria-hidden
                className="pointer-events-none absolute inset-x-0 top-0 h-[36rem] bg-[radial-gradient(ellipse_at_top,rgba(249,160,63,0.15),transparent_60%),radial-gradient(ellipse_at_80%_10%,rgba(180,18,38,0.12),transparent_45%),radial-gradient(ellipse_at_20%_20%,rgba(242,183,5,0.08),transparent_40%)]"
            />

            <header className="sticky top-0 z-30 border-b border-[#F9A03F]/10 bg-[#120A07]/85 backdrop-blur-xl">
                <nav
                    aria-label="Navegação principal"
                    className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-4 sm:px-6 lg:px-8"
                >
                    <Link href="/" className="group flex items-center gap-3">
                        <PokeballMark />
                        <span className="flex flex-col leading-none">
                            <span className="text-base font-semibold tracking-[0.18em] text-[#FFF3DC] uppercase">
                                Claudemon
                            </span>
                            <span className="mt-1 text-[0.65rem] tracking-[0.22em] text-[#F9A03F]/80 uppercase">
                                Pokédex &amp; TCG
                            </span>
                        </span>
                    </Link>

                    <form
                        onSubmit={submitSearch}
                        className="order-3 flex w-full min-w-0 items-center gap-2 rounded-full border border-[#F9A03F]/15 bg-white/[0.03] p-1 sm:order-none sm:w-auto sm:max-w-xs sm:flex-1"
                    >
                        <label htmlFor="global-search" className="sr-only">
                            Buscar Pokémon, cartas, notícias ou competitivo
                        </label>
                        <input
                            id="global-search"
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                            placeholder="Buscar no site..."
                            className="min-w-0 flex-1 bg-transparent px-3 py-1.5 text-sm text-[#FFF3DC] outline-none placeholder:text-[#FFF3DC]/50"
                        />
                        <button
                            type="submit"
                            className="rounded-full bg-[#F9A03F]/15 px-3 py-1.5 text-xs font-semibold text-[#FFD9A0] hover:bg-[#F9A03F]/25"
                        >
                            Buscar
                        </button>
                    </form>

                    <div className="flex max-w-full items-center gap-1 overflow-x-auto rounded-full border border-[#F9A03F]/15 bg-white/[0.03] p-1">
                        {NAV_ITEMS.map((item) => {
                            const isActive = active === item.href;

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={`shrink-0 rounded-full px-3 py-2 text-sm font-medium transition sm:px-4 ${
                                        isActive
                                            ? 'bg-[#F9A03F]/15 text-[#FFD9A0] shadow-[inset_0_0_0_1px_rgba(249,160,63,0.3)]'
                                            : 'text-[#FFF3DC]/70 hover:bg-white/5 hover:text-[#FFF3DC]'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            );
                        })}
                    </div>
                </nav>
            </header>

            <div id="main-content" className="flex min-h-0 flex-1 flex-col">
                {children}
            </div>

            <footer className={`border-t border-[#F9A03F]/10 bg-black/20 ${chat ? 'hidden' : ''}`}>
                <div className="mx-auto flex max-w-7xl flex-col gap-5 px-4 py-8 text-sm text-[#FFF3DC]/55 sm:px-6 lg:px-8">
                    <div className="flex flex-col gap-2 sm:flex-row sm:items-start sm:justify-between">
                        <p className="max-w-2xl">
                            Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou
                            Game Freak. Dados públicos de PokéAPI, TCGdex e Smogon. Preços são referências, não ofertas
                            de venda.
                        </p>
                        <p className="shrink-0 text-[#FFF3DC]/55">Claudemon</p>
                    </div>
                    <nav aria-label="Links legais" className="flex flex-wrap gap-x-5 gap-y-2 text-xs">
                        <Link href="/privacidade" className="hover:text-[#FFD9A0]">
                            Privacidade
                        </Link>
                        <Link href="/termos" className="hover:text-[#FFD9A0]">
                            Termos de uso
                        </Link>
                        <Link href="/cookies" className="hover:text-[#FFD9A0]">
                            Cookies
                        </Link>
                        <Link href="/contato" className="hover:text-[#FFD9A0]">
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
        <svg viewBox="0 0 64 64" aria-hidden className="h-10 w-10 drop-shadow-[0_0_18px_rgba(249,160,63,0.4)]">
            <circle cx="32" cy="32" r="28" fill="#FFF3DC" />
            <path d="M4 32a28 28 0 0 1 56 0Z" fill="#E4572E" />
            <rect x="4" y="29.5" width="56" height="5" fill="#1A0F0A" />
            <circle cx="32" cy="32" r="10" fill="#1A0F0A" />
            <circle cx="32" cy="32" r="5.5" fill="#FFF3DC" />
        </svg>
    );
}
