import { Link } from '@inertiajs/react';

import { formatDate, formatMoney, titleCase } from '../lib/pokemon';
import type { Card } from '../types/pokemon';

export default function TradingCardTile({ card }: { card: Card }) {
    const usd = formatMoney(card.priceUsd, 'USD');
    const eur = formatMoney(card.priceEur, 'EUR');
    const updated = formatDate(card.priceUpdated);

    return (
        <Link href={`/cartas/${encodeURIComponent(card.id)}`} className="dex-card-pocket">
            <span className="dex-pocket-frame">
                {card.image ? (
                    <img src={card.image} alt={card.name} loading="lazy" decoding="async" />
                ) : (
                    <span className="dex-pocket-empty">SEM IMAGEM</span>
                )}
                {card.rarity ? <span className="dex-rarity-tag">{card.rarity}</span> : null}
            </span>

            <span className="dex-card-menu">
                <span className="dex-card-name">{titleCase(card.name)}</span>
                <span className="dex-card-set">{card.setName || 'coleção desconhecida'}</span>
                <span className="dex-card-rarity">
                    {card.category ? titleCase(card.category) : 'Carta'}
                    {card.hp ? ` · ${card.hp} HP` : ''}
                </span>

                {usd ? (
                    <span className="dex-price-row">
                        <span>TCG</span>
                        <strong>{usd}</strong>
                    </span>
                ) : null}
                {eur ? (
                    <span className="dex-price-row">
                        <span>CM</span>
                        <strong>{eur}</strong>
                    </span>
                ) : null}
                {!usd && !eur ? (
                    <span className="dex-price-row">
                        <span>PREÇO</span>
                        <strong>SEM DADOS</strong>
                    </span>
                ) : null}

                <span className="dex-card-open" aria-hidden>
                    ABRIR CARTA ▶
                </span>
                {updated ? <span className="dex-meta">ATUALIZADO EM {updated}</span> : null}
            </span>
        </Link>
    );
}
