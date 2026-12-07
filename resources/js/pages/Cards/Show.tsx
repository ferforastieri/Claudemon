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
            <main className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-7 sm:px-6 sm:py-10 lg:px-8">
                <Link href="/cartas" className="link text-sm font-semibold">
                    ← Voltar ao catálogo
                </Link>

                <div className="mt-5 grid min-w-0 grid-cols-1 gap-8 lg:grid-cols-[22rem_minmax(0,1fr)]">
                    <figure className="specimen relative min-w-0 self-start p-4 pb-3">
                        <span aria-hidden className="tape -top-3 left-1/2 -translate-x-1/2 rotate-2" />
                        <div className="flex items-center justify-between gap-3">
                            <p className="t-label text-[0.6rem]">{card.localId ? `#${card.localId}` : card.setId}</p>
                            <span className="stamp">{card.rarity ?? 'carta'}</span>
                        </div>
                        <div className="mt-3 bg-paper-deep p-3">
                            {card.image ? (
                                <img src={card.image} alt={card.name} className="w-full max-w-full object-contain" />
                            ) : (
                                <div className="grid aspect-[63/88] w-full place-items-center border border-dashed border-ink/25">
                                    <span className="t-label text-[0.58rem]">sem imagem</span>
                                </div>
                            )}
                        </div>
                        <figcaption className="t-label mt-2 flex justify-between text-[0.55rem]">
                            <span>{card.setName}</span>
                            <span>{releaseDate ?? 'sem data'}</span>
                        </figcaption>
                    </figure>

                    <article>
                        <h1 className="font-display text-5xl leading-[0.9] sm:text-6xl">{card.name}</h1>
                        <div className="mt-2 flex flex-wrap items-center gap-2">
                            {card.types.map((type) => (
                                <TypeBadge key={type} type={type} />
                            ))}
                        </div>

                        <table className="mt-6 w-full max-w-xl border-collapse text-sm">
                            <caption className="sr-only">Ficha técnica de {card.name}</caption>
                            <tbody>
                                {[
                                    ['Coleção', card.setName],
                                    ['Raridade', card.rarity ?? '—'],
                                    ['Categoria', card.category ? titleCase(card.category) : '—'],
                                    ['HP', card.hp ?? '—'],
                                    ['Número', card.localId ?? '—'],
                                ].map(([label, value]) => (
                                    <tr key={label} className="border-b border-rule">
                                        <th
                                            scope="row"
                                            className="w-40 py-2 text-left font-mono text-[0.62rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                        >
                                            {label}
                                        </th>
                                        <td className="py-2 text-right font-mono tabular-nums">{value}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>

                        <h2 className="font-display mt-7 text-3xl leading-none">Preços por variante</h2>
                        {hasPrices ? (
                            <div className="mt-2 overflow-x-auto border-t-2 border-ink">
                                <table className="ledger min-w-[34rem]">
                                    <thead>
                                        <tr>
                                            <th scope="col">Variante</th>
                                            <th scope="col">Fonte</th>
                                            <th scope="col" className="text-right">
                                                Valor
                                            </th>
                                            <th scope="col" className="text-right">
                                                Coleta
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {card.variants.flatMap((variant) =>
                                            variant.prices.length > 0
                                                ? variant.prices.map((price) => (
                                                      <tr key={`${variant.key}-${price.source}-${price.currency}`}>
                                                          <td>{variantLabel(variant)}</td>
                                                          <td className="font-mono text-[0.7rem]">
                                                              {sourceLabel(price.source)} · {price.currency}
                                                          </td>
                                                          <td className="num font-semibold">
                                                              {formatMoney(
                                                                  price.amount,
                                                                  price.currency as 'USD' | 'EUR',
                                                              )}
                                                          </td>
                                                          <td className="num text-ink-soft">
                                                              {formatDate(price.observedOn)}
                                                          </td>
                                                      </tr>
                                                  ))
                                                : [
                                                      <tr key={`${variant.key}-empty`}>
                                                          <td>{variantLabel(variant)}</td>
                                                          <td colSpan={3} className="text-ink-faint">
                                                              sem preço de mercado
                                                          </td>
                                                      </tr>,
                                                  ],
                                        )}
                                    </tbody>
                                </table>
                            </div>
                        ) : (
                            <p className="note mt-3">Esta carta não tem preço de mercado disponível.</p>
                        )}
                    </article>
                </div>

                <section className="mt-10">
                    <h2 className="font-display text-3xl leading-none">Histórico de preços</h2>
                    <p className="mt-1 text-sm text-ink-soft">
                        Maior valor por dia entre as variantes, a partir dos snapshots sincronizados.
                    </p>

                    {hasHistory ? (
                        <div className="mt-4 grid gap-4 lg:grid-cols-2">
                            {card.usdHistory.length > 0 ? (
                                <PriceHistoryChart title="TCGplayer · USD" currency="USD" points={card.usdHistory} />
                            ) : null}
                            {card.eurHistory.length > 0 ? (
                                <PriceHistoryChart title="Cardmarket · EUR" currency="EUR" points={card.eurHistory} />
                            ) : null}
                        </div>
                    ) : (
                        <p className="note mt-3">Sem histórico de preços para esta carta.</p>
                    )}
                </section>

                {card.related.length > 0 ? (
                    <section className="mt-10 border-t-2 border-ink pt-5">
                        <h2 className="font-display text-3xl leading-none">Outras cartas de {card.setName}</h2>
                        <div className="mt-4 grid grid-cols-2 gap-3 md:grid-cols-3 lg:grid-cols-4">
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
