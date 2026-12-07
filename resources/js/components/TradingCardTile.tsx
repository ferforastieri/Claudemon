import { Link } from '@inertiajs/react';

import { formatDate, formatMoney, titleCase } from '../lib/pokemon';
import type { Card } from '../types/pokemon';

export default function TradingCardTile({ card }: { card: Card }) {
    const usd = formatMoney(card.priceUsd, 'USD');
    const eur = formatMoney(card.priceEur, 'EUR');
    const updated = formatDate(card.priceUpdated);

    return (
        <Link
            href={`/cartas/${encodeURIComponent(card.id)}`}
            className="group block min-w-0 border border-ink/30 bg-paper-light p-2.5 transition-colors hover:bg-torchic-soft/25"
        >
            <div className="relative overflow-hidden bg-paper-deep p-2">
                {card.image ? (
                    <img
                        src={card.image}
                        alt={card.name}
                        loading="lazy"
                        className="aspect-[63/88] w-full max-w-full object-contain transition-transform duration-200 group-hover:scale-[1.015]"
                    />
                ) : (
                    <div className="grid aspect-[63/88] w-full place-items-center border border-dashed border-ink/25">
                        <span className="t-label text-[0.55rem]">sem imagem</span>
                    </div>
                )}
                {card.rarity ? (
                    <span className="stamp absolute top-2 left-2 bg-paper-light/90">{card.rarity}</span>
                ) : null}
            </div>

            <div className="pt-2.5">
                <p className="t-label text-[0.54rem]">{card.setName || 'coleção desconhecida'}</p>
                <h3 className="font-display mt-0.5 line-clamp-2 min-h-[2.5rem] text-xl leading-[1.05] text-ink">
                    {card.name}
                </h3>

                <table className="mt-2 w-full border-collapse text-xs">
                    <caption className="sr-only">Preços de referência de {card.name}</caption>
                    <tbody>
                        {usd ? (
                            <tr className="border-t border-rule">
                                <th
                                    scope="row"
                                    className="py-1 text-left font-mono text-[0.55rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                >
                                    TCGplayer
                                </th>
                                <td className="py-1 text-right font-mono font-semibold tabular-nums">{usd}</td>
                            </tr>
                        ) : null}
                        {eur ? (
                            <tr className="border-t border-rule">
                                <th
                                    scope="row"
                                    className="py-1 text-left font-mono text-[0.55rem] font-semibold tracking-[0.08em] text-ink-soft uppercase"
                                >
                                    Cardmarket
                                </th>
                                <td className="py-1 text-right font-mono font-semibold tabular-nums">{eur}</td>
                            </tr>
                        ) : null}
                        {!usd && !eur ? (
                            <tr className="border-t border-rule">
                                <td colSpan={2} className="py-1 text-[0.7rem] text-ink-faint">
                                    Sem preço disponível
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>

                <p className="mt-1.5 text-[0.62rem] text-ink-faint">
                    {card.category ? titleCase(card.category) : 'Carta'}
                    {card.hp ? ` · ${card.hp} HP` : ''}
                    {updated ? ` · ${updated}` : ''}
                </p>
            </div>
        </Link>
    );
}
