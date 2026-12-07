import { Link } from '@inertiajs/react';

import AppLayout from '../components/AppLayout';
import ChatPanel from '../components/ChatPanel';
import PokemonTile from '../components/PokemonTile';
import TradingCardTile from '../components/TradingCardTile';
import type { Card, PokemonSummary } from '../types/pokemon';

interface Chat {
    conversationId: number;
    messages: {
        role: string;
        content: string;
        model: string | null;
        totalTokens: number | null;
        createdAt: string;
    }[];
}

interface Props {
    featuredPokemon: PokemonSummary[];
    featuredCards: Card[];
    chat: Chat | null;
    authenticated: boolean;
}

export default function Home({ featuredPokemon, featuredCards, chat, authenticated }: Props) {
    return (
        <AppLayout active="/">
            <main>
                <section className="mx-auto grid max-w-7xl gap-10 px-4 pt-10 pb-16 sm:px-6 lg:grid-cols-[1.05fr_0.95fr] lg:px-8 lg:pt-16 lg:pb-24">
                    <div className="flex flex-col justify-center">
                        <span className="w-fit rounded-full border border-emerald-300/25 bg-emerald-400/10 px-3 py-1.5 text-xs font-semibold tracking-[0.16em] text-emerald-200 uppercase">
                            Pokédex · cartas · preços
                        </span>
                        <h1 className="mt-6 text-4xl font-semibold tracking-tight text-white sm:text-5xl lg:text-6xl">
                            Todo o universo Pokémon,{' '}
                            <span className="bg-gradient-to-r from-emerald-300 via-emerald-200 to-yellow-200 bg-clip-text text-transparent">
                                em uma conversa.
                            </span>
                        </h1>
                        <p className="mt-6 max-w-xl text-base leading-relaxed text-slate-300 sm:text-lg">
                            Consulte qualquer Pokémon, acompanhe o valor das cartas no TCGplayer e no Cardmarket e, em
                            breve, pergunte tudo para o Claudemon — com os dados na mesa.
                        </p>

                        <div className="mt-8 flex flex-wrap gap-3">
                            <Link
                                href="/pokedex"
                                className="rounded-full bg-emerald-400 px-6 py-3 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300"
                            >
                                Explorar a Pokédex
                            </Link>
                            <Link
                                href="/cartas"
                                className="rounded-full border border-white/15 bg-white/[0.03] px-6 py-3 text-sm font-semibold text-white transition hover:border-yellow-200/40 hover:text-yellow-100"
                            >
                                Ver cartas e preços
                            </Link>
                        </div>

                        <dl className="mt-10 grid max-w-lg grid-cols-3 gap-4 border-t border-white/10 pt-6">
                            <div>
                                <dt className="text-[0.65rem] tracking-[0.18em] text-slate-500 uppercase">Pokédex</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">Completa</dd>
                            </div>
                            <div>
                                <dt className="text-[0.65rem] tracking-[0.18em] text-slate-500 uppercase">Preços</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">USD + EUR</dd>
                            </div>
                            <div>
                                <dt className="text-[0.65rem] tracking-[0.18em] text-slate-500 uppercase">Chat</dt>
                                <dd className="mt-1 text-sm font-semibold text-yellow-200">Em breve</dd>
                            </div>
                        </dl>
                    </div>

                    <ChatPanel chat={chat} authenticated={authenticated} />
                </section>

                <section className="border-t border-white/5 bg-white/[0.015]">
                    <div className="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8">
                        <div className="flex flex-wrap items-end justify-between gap-4">
                            <div>
                                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">
                                    Destaques
                                </p>
                                <h2 className="mt-2 text-2xl font-semibold tracking-tight text-white sm:text-3xl">
                                    Pokémon para começar
                                </h2>
                                <p className="mt-2 max-w-xl text-sm text-slate-400">
                                    Clássicos e favoritos modernos, com tipos e detalhes direto da PokéAPI.
                                </p>
                            </div>
                            <Link
                                href="/pokedex"
                                className="text-sm font-semibold text-emerald-300 hover:text-emerald-200"
                            >
                                Ver todos →
                            </Link>
                        </div>

                        {featuredPokemon.length > 0 ? (
                            <div className="mt-8 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
                                {featuredPokemon.map((pokemon) => (
                                    <PokemonTile key={pokemon.id} pokemon={pokemon} />
                                ))}
                            </div>
                        ) : (
                            <p className="mt-8 rounded-2xl border border-white/10 bg-white/[0.02] px-4 py-6 text-sm text-slate-400">
                                Não foi possível carregar os destaques agora. A busca da Pokédex continua disponível.
                            </p>
                        )}
                    </div>
                </section>

                <section className="border-t border-white/5">
                    <div className="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8">
                        <div className="flex flex-wrap items-end justify-between gap-4">
                            <div>
                                <p className="text-xs font-semibold tracking-[0.18em] text-yellow-200 uppercase">
                                    Mercado TCG
                                </p>
                                <h2 className="mt-2 text-2xl font-semibold tracking-tight text-white sm:text-3xl">
                                    Cartas clássicas em destaque
                                </h2>
                                <p className="mt-2 max-w-xl text-sm text-slate-400">
                                    Valores de referência do TCGplayer (USD) e Cardmarket (EUR), atualizados pela
                                    TCGdex.
                                </p>
                            </div>
                            <Link
                                href="/cartas"
                                className="text-sm font-semibold text-yellow-200 hover:text-yellow-100"
                            >
                                Ver mais cartas →
                            </Link>
                        </div>

                        {featuredCards.length > 0 ? (
                            <div className="mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-6">
                                {featuredCards.map((card) => (
                                    <TradingCardTile key={card.id} card={card} />
                                ))}
                            </div>
                        ) : (
                            <p className="mt-8 rounded-2xl border border-white/10 bg-white/[0.02] px-4 py-6 text-sm text-slate-400">
                                Não foi possível carregar as cartas agora. Tente novamente pela página de cartas.
                            </p>
                        )}
                    </div>
                </section>

                <section className="border-t border-white/5 bg-gradient-to-b from-emerald-400/[0.06] to-transparent">
                    <div className="mx-auto max-w-4xl px-4 py-16 text-center sm:px-6">
                        <h2 className="text-2xl font-semibold tracking-tight text-white sm:text-3xl">
                            O próximo passo é conversar com os dados
                        </h2>
                        <p className="mx-auto mt-4 max-w-2xl text-sm leading-relaxed text-slate-300">
                            Estamos preparando o chat contextual do Claudemon para responder sobre tipos, evoluções,
                            raridades e preços usando esta mesma base. A estrutura do site já está pronta para isso.
                        </p>
                    </div>
                </section>
            </main>
        </AppLayout>
    );
}
