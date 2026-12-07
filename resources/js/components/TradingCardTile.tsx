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
            className="group block overflow-hidden rounded-3xl border border-white/10 bg-white/[0.03] p-3 transition duration-300 hover:-translate-y-1 hover:border-yellow-200/30 hover:bg-yellow-200/[0.04] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-yellow-200"
        >
            <div className="relative overflow-hidden rounded-2xl bg-slate-950/60">
                {card.image ? (
                    <img
                        src={card.image}
                        alt={card.name}
                        loading="lazy"
                        className="aspect-[63/88] w-full object-cover transition duration-300 group-hover:scale-[1.03]"
                    />
                ) : (
                    <div className="grid aspect-[63/88] w-full place-items-center text-3xl text-slate-600">?</div>
                )}
                {card.rarity ? (
                    <span className="absolute left-2 top-2 rounded-full bg-black/70 px-2 py-1 text-[0.6rem] font-semibold tracking-wide text-yellow-200 ring-1 ring-yellow-200/30 backdrop-blur">
                        {card.rarity}
                    </span>
                ) : null}
            </div>

            <div className="px-1 pt-3">
                <h3 className="line-clamp-2 min-h-[2.75rem] text-sm font-semibold leading-snug text-white">
                    {card.name}
                </h3>
                <p className="mt-1 line-clamp-1 text-xs text-slate-400">{card.setName || 'Coleção desconhecida'}</p>

                <div className="mt-3 space-y-1 border-t border-white/5 pt-3">
                    {usd ? (
                        <p className="flex items-baseline justify-between gap-2 text-sm">
                            <span className="text-[0.65rem] tracking-wide text-slate-500 uppercase">TCGplayer</span>
                            <span className="font-semibold text-emerald-300">{usd}</span>
                        </p>
                    ) : null}
                    {eur ? (
                        <p className="flex items-baseline justify-between gap-2 text-sm">
                            <span className="text-[0.65rem] tracking-wide text-slate-500 uppercase">Cardmarket</span>
                            <span className="font-semibold text-yellow-200">{eur}</span>
                        </p>
                    ) : null}
                    {!usd && !eur ? <p className="text-xs text-slate-500">Sem preço disponível</p> : null}
                </div>

                <p className="mt-2 text-[0.65rem] text-slate-500">
                    {card.category ? titleCase(card.category) : 'Carta'}
                    {card.hp ? ` · ${card.hp} HP` : ''}
                    {updated ? ` · atualizado em ${updated}` : ''}
                </p>
            </div>
        </Link>
    );
}
