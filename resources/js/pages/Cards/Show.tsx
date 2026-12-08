import { Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import { PokedexBack, PokedexPage } from '../../components/pokedex/PokedexChrome';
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
            <PokedexPage
                title="FICHA DE CARTA"
                kicker="ÁLBUM DE CARTAS · PREÇOS DE REFERÊNCIA"
                meta={card.rarity ?? 'CARTA'}
            >
                <PokedexBack href="/cartas">Voltar ao catálogo</PokedexBack>

                <div className="dex-card-hero">
                    <div>
                        <figure className="dex-panel dex-card-figure">
                            <div className="dex-spread">
                                <span className="dex-meta">{card.localId ? `#${card.localId}` : card.setId}</span>
                                <span className="dex-chip">{card.rarity ?? 'CARTA'}</span>
                            </div>
                            <div style={{ marginTop: 8 }}>
                                {card.image ? (
                                    <img src={card.image} alt={card.name} />
                                ) : (
                                    <div
                                        style={{
                                            display: 'grid',
                                            placeItems: 'center',
                                            aspectRatio: '63 / 88',
                                            border: '2px dashed #7a8d7f',
                                            borderRadius: 7,
                                            color: '#40584c',
                                        }}
                                    >
                                        SEM IMAGEM
                                    </div>
                                )}
                            </div>
                            <figcaption className="dex-meta" style={{ marginTop: 6 }}>
                                {card.setName} · {releaseDate ?? 'SEM DATA'}
                            </figcaption>
                        </figure>
                        <p className="dex-meta" style={{ marginTop: 8 }}>
                            PREÇOS EM USD E EUR · SEM FRETE OU IMPOSTOS
                        </p>
                    </div>

                    <article className="dex-panel">
                        <h1 className="dex-section-title" style={{ fontSize: 18 }}>
                            {card.name}
                        </h1>
                        <div className="dex-inline" style={{ marginTop: 6 }}>
                            {card.types.map((type) => (
                                <TypeBadge key={type} type={type} />
                            ))}
                        </div>

                        <dl className="dex-dl" style={{ marginTop: 12 }}>
                            {[
                                ['COLEÇÃO', card.setName],
                                ['RARIDADE', card.rarity ?? '—'],
                                ['CATEGORIA', card.category ? titleCase(card.category) : '—'],
                                ['HP', card.hp ?? '—'],
                                ['NÚMERO', card.localId ?? '—'],
                            ].map(([label, value]) => (
                                <div key={label} style={{ display: 'contents' }}>
                                    <dt>{label}</dt>
                                    <dd>{value}</dd>
                                </div>
                            ))}
                        </dl>

                        <h2 className="dex-section-title" style={{ marginTop: 14 }}>
                            PREÇOS POR VARIANTE
                        </h2>
                        {hasPrices ? (
                            <ul className="dex-price-list" style={{ marginTop: 6 }}>
                                {card.variants.flatMap((variant) =>
                                    variant.prices.length > 0
                                        ? variant.prices.map((price) => (
                                              <li key={`${variant.key}-${price.source}-${price.currency}`}>
                                                  <div className="dex-price-row">
                                                      <span>{variantLabel(variant)}</span>
                                                      <strong>
                                                          {formatMoney(price.amount, price.currency as 'USD' | 'EUR')}
                                                      </strong>
                                                      <span className="dex-meta">
                                                          {sourceLabel(price.source)} · {price.currency} ·{' '}
                                                          {formatDate(price.observedOn)}
                                                      </span>
                                                  </div>
                                              </li>
                                          ))
                                        : [
                                              <li key={`${variant.key}-empty`}>
                                                  <div className="dex-price-row">
                                                      <span>{variantLabel(variant)}</span>
                                                      <span className="dex-meta">SEM PREÇO DE MERCADO</span>
                                                  </div>
                                              </li>,
                                          ],
                                )}
                            </ul>
                        ) : (
                            <p className="dex-note">Esta carta não tem preço de mercado disponível.</p>
                        )}

                        <div className="dex-inline" style={{ marginTop: 14 }}>
                            <Link href="/cartas" className="dex-btn dex-btn-a">
                                <span className="dex-face">A</span>
                                VOLTAR AO CATÁLOGO
                            </Link>
                            <Link href="/buscar" className="dex-btn">
                                BUSCAR CARTA
                            </Link>
                        </div>
                    </article>
                </div>

                <section style={{ marginTop: 14 }}>
                    <h2 className="dex-section-title">HISTÓRICO DE PREÇOS</h2>
                    <p className="dex-section-sub">
                        Maior valor por dia entre as variantes, a partir dos snapshots sincronizados.
                    </p>
                    {hasHistory ? (
                        <div className="dex-grid dex-grid-2" style={{ marginTop: 8 }}>
                            {card.usdHistory.length > 0 ? (
                                <PriceHistoryChart title="TCGplayer · USD" currency="USD" points={card.usdHistory} />
                            ) : null}
                            {card.eurHistory.length > 0 ? (
                                <PriceHistoryChart title="Cardmarket · EUR" currency="EUR" points={card.eurHistory} />
                            ) : null}
                        </div>
                    ) : (
                        <p className="dex-note">Sem histórico de preços para esta carta.</p>
                    )}
                </section>

                {card.related.length > 0 ? (
                    <section style={{ marginTop: 14 }}>
                        <h2 className="dex-section-title">OUTRAS CARTAS DE {card.setName.toUpperCase()}</h2>
                        <div className="dex-grid dex-grid-3" style={{ marginTop: 8 }}>
                            {card.related.map((related) => (
                                <TradingCardTile key={related.id} card={related} />
                            ))}
                        </div>
                    </section>
                ) : null}
            </PokedexPage>
        </AppLayout>
    );
}
