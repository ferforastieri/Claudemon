import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import PriceHistoryChart from '../../components/PriceHistoryChart';
import TradingCardTile from '../../components/TradingCardTile';
import TypeBadge from '../../components/TypeBadge';
import { formatDate, formatMoney, titleCase } from '../../lib/pokemon';
import type { CardDetail, CardVariantDetail } from '../../types/pokemon';

interface Props {
    card: CardDetail;
}

function variantLabel(variant: CardVariantDetail): string {
    const parts = [variant.kind, variant.subtype, variant.size, variant.stamp].filter((part): part is string =>
        Boolean(part),
    );

    return parts.length > 0 ? parts.map(titleCase).join(' · ') : 'Padrão';
}

function sourceLabel(source: string): string {
    return source === 'tcgplayer' ? 'TCGplayer' : 'Cardmarket';
}

export default function CardsShow({ card }: Props) {
    const hasPrices = card.variants.some((variant) => variant.prices.length > 0);
    const hasHistory = card.usdHistory.length > 0 || card.eurHistory.length > 0;
    const releaseDate = formatDate(card.setReleaseDate);

    return (
        <AppLayout active="/cartas">
            <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
                <Link href="/cartas" className="text-sm font-semibold text-yellow-200 hover:text-yellow-100">
                    ← Voltar para as cartas
                </Link>

                <div className="mt-6 grid gap-8 lg:grid-cols-[0.85fr_1.15fr]">
                    <section className="relative overflow-hidden rounded-[2rem] border border-white/10 bg-gradient-to-b from-yellow-200/[0.08] to-white/[0.02] p-6 sm:p-8">
                        <div
                            aria-hidden
                            className="absolute inset-x-10 top-12 h-56 rounded-full bg-yellow-200/10 blur-3xl"
                        />
                        <div className="relative flex items-center justify-between text-sm text-slate-400">
                            <span className="font-mono">{card.localId ? `#${card.localId}` : card.setId}</span>
                            <span>{card.rarity ?? 'Carta'}</span>
                        </div>
                        <div className="relative mt-4 grid h-80 place-items-center sm:h-[28rem]">
                            {card.image ? (
                                <img
                                    src={card.image}
                                    alt={card.name}
                                    className="h-full w-full object-contain drop-shadow-[0_30px_40px_rgba(0,0,0,0.55)]"
                                />
                            ) : (
                                <div className="grid h-full w-full place-items-center rounded-3xl border border-dashed border-white/10 text-4xl text-slate-600">
                                    ?
                                </div>
                            )}
                        </div>
                    </section>

                    <section>
                        <p className="text-xs font-semibold tracking-[0.18em] text-yellow-200 uppercase">
                            {card.setName}
                            {releaseDate ? ` · ${releaseDate}` : ''}
                        </p>
                        <div className="mt-2 flex flex-wrap items-center gap-3">
                            <h1 className="text-4xl font-semibold tracking-tight text-white sm:text-5xl">
                                {card.name}
                            </h1>
                            <div className="flex flex-wrap gap-2">
                                {card.types.map((type) => (
                                    <TypeBadge key={type} type={type} />
                                ))}
                            </div>
                        </div>

                        <dl className="mt-7 grid grid-cols-2 gap-3 sm:grid-cols-4">
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Raridade</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">{card.rarity ?? '—'}</dd>
                            </div>
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Categoria</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">
                                    {card.category ? titleCase(card.category) : '—'}
                                </dd>
                            </div>
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">HP</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">{card.hp ?? '—'}</dd>
                            </div>
                            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                                <dt className="text-[0.65rem] tracking-[0.16em] text-slate-500 uppercase">Número</dt>
                                <dd className="mt-1 text-sm font-semibold text-white">{card.localId ?? '—'}</dd>
                            </div>
                        </dl>

                        <div className="mt-8">
                            <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                Preços por variante
                            </h2>

                            {hasPrices ? (
                                <div className="mt-3 grid gap-3 sm:grid-cols-2">
                                    {card.variants
                                        .filter((variant) => variant.prices.length > 0)
                                        .map((variant) => (
                                            <div
                                                key={variant.key}
                                                className="rounded-2xl border border-white/10 bg-white/[0.03] p-4"
                                            >
                                                <p className="text-sm font-semibold text-white">
                                                    {variantLabel(variant)}
                                                </p>
                                                <div className="mt-3 space-y-2">
                                                    {variant.prices.map((price) => (
                                                        <div
                                                            key={`${price.source}-${price.currency}`}
                                                            className="flex items-baseline justify-between gap-3 text-sm"
                                                        >
                                                            <span className="text-[0.65rem] tracking-wide text-slate-500 uppercase">
                                                                {sourceLabel(price.source)} · {price.currency}
                                                            </span>
                                                            <span className="font-semibold text-emerald-300">
                                                                {formatMoney(
                                                                    price.amount,
                                                                    price.currency as 'USD' | 'EUR',
                                                                )}
                                                            </span>
                                                        </div>
                                                    ))}
                                                </div>
                                                <p className="mt-2 text-[0.65rem] text-slate-500">
                                                    Fonte: {formatDate(variant.prices[0].observedOn)}
                                                </p>
                                            </div>
                                        ))}
                                </div>
                            ) : (
                                <div className="mt-3 rounded-2xl border border-white/10 bg-white/[0.02] p-5 text-sm text-slate-400">
                                    Esta carta não tem preço de mercado disponível.
                                </div>
                            )}
                        </div>
                    </section>
                </div>

                <section className="mt-10">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        <div>
                            <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                                Histórico de preços
                            </h2>
                            <p className="mt-1 text-xs text-slate-500">
                                Maior valor por dia entre as variantes, a partir dos snapshots sincronizados.
                            </p>
                        </div>
                    </div>

                    {hasHistory ? (
                        <div className="mt-4 grid gap-4 lg:grid-cols-2">
                            {card.usdHistory.length > 0 ? (
                                <PriceHistoryChart title="TCGplayer" currency="USD" points={card.usdHistory} />
                            ) : null}
                            {card.eurHistory.length > 0 ? (
                                <PriceHistoryChart title="Cardmarket" currency="EUR" points={card.eurHistory} />
                            ) : null}
                        </div>
                    ) : (
                        <div className="mt-4 rounded-2xl border border-white/10 bg-white/[0.02] p-5 text-sm text-slate-400">
                            Sem histórico de preços para esta carta.
                        </div>
                    )}
                </section>

                {card.related.length > 0 ? (
                    <section className="mt-12">
                        <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                            Outras cartas de {card.setName}
                        </h2>
                        <div className="mt-4 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4">
                            {card.related.map((related) => (
                                <TradingCardTile key={related.id} card={related} />
                            ))}
                        </div>
                    </section>
                ) : null}
            </main>
        </AppLayout>
    );
}
