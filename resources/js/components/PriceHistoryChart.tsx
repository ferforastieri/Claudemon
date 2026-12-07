import { useId } from 'react';

import { formatDate, formatMoney } from '../lib/pokemon';
import type { CardPricePoint } from '../types/pokemon';

interface Props {
    title: string;
    currency: 'USD' | 'EUR';
    points: CardPricePoint[];
}

const WIDTH = 640;
const HEIGHT = 200;
const PADDING = 36;

export default function PriceHistoryChart({ title, currency, points }: Props) {
    const titleId = useId();

    if (points.length === 0) {
        return null;
    }

    const values = points.map((point) => point.amount);
    const min = Math.min(...values);
    const max = Math.max(...values);
    const span = max - min || Math.max(max * 0.1, 1);
    const low = Math.max(0, min - span * 0.1);
    const high = max + span * 0.1;
    const chartWidth = WIDTH - PADDING * 2;
    const chartHeight = HEIGHT - PADDING * 2;
    const x = (index: number) =>
        points.length === 1 ? WIDTH / 2 : PADDING + (index / (points.length - 1)) * chartWidth;
    const y = (value: number) => HEIGHT - PADDING - ((value - low) / (high - low)) * chartHeight;
    const coordinates = points.map((point, index) => `${x(index)},${y(point.amount)}`).join(' ');
    const first = points[0];
    const last = points[points.length - 1];
    const stroke = currency === 'USD' ? '#6ee7b7' : '#fde68a';

    return (
        <figure className="rounded-3xl border border-white/10 bg-white/[0.02] p-5">
            <figcaption className="text-sm font-semibold text-white">{title}</figcaption>
            <p className="mt-1 text-xs text-slate-400">
                {formatDate(first.observedOn)} a {formatDate(last.observedOn)} · último valor{' '}
                {formatMoney(last.amount, currency)}
            </p>

            <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="mt-4 h-auto w-full" role="img" aria-labelledby={titleId}>
                <title id={titleId}>
                    Histórico de preço em {currency}: de {formatMoney(first.amount, currency)} em{' '}
                    {formatDate(first.observedOn)} a {formatMoney(last.amount, currency)} em{' '}
                    {formatDate(last.observedOn)}.
                </title>
                <desc>
                    {points.length} ponto(s) de histórico. A tabela abaixo repete os mesmos dados de forma acessível.
                </desc>

                {[0.25, 0.5, 0.75].map((ratio) => (
                    <line
                        key={ratio}
                        x1={PADDING}
                        x2={WIDTH - PADDING}
                        y1={PADDING + chartHeight * ratio}
                        y2={PADDING + chartHeight * ratio}
                        stroke="rgba(255,255,255,0.08)"
                        strokeWidth="1"
                    />
                ))}

                <text x={PADDING} y={PADDING - 10} fill="rgba(148,163,184,0.9)" fontSize="11">
                    {formatMoney(max, currency)}
                </text>
                <text x={PADDING} y={HEIGHT - PADDING + 20} fill="rgba(148,163,184,0.9)" fontSize="11">
                    {formatMoney(min, currency)}
                </text>

                {points.length > 1 ? (
                    <polyline
                        points={coordinates}
                        fill="none"
                        stroke={stroke}
                        strokeWidth="2.5"
                        strokeLinejoin="round"
                        strokeLinecap="round"
                    />
                ) : null}

                {points.map((point, index) => (
                    <circle
                        key={`${point.observedOn}-${index}`}
                        cx={x(index)}
                        cy={y(point.amount)}
                        r="4"
                        fill={stroke}
                        stroke="#070b12"
                        strokeWidth="2"
                    />
                ))}
            </svg>

            <details className="mt-3 text-sm text-slate-300">
                <summary className="cursor-pointer font-medium text-emerald-300 hover:text-emerald-200">
                    Ver dados em tabela
                </summary>
                <div className="mt-3 overflow-x-auto">
                    <table className="w-full border-collapse text-left text-xs">
                        <caption className="sr-only">Histórico de preço em {currency}</caption>
                        <thead>
                            <tr className="text-slate-500">
                                <th scope="col" className="border-b border-white/10 px-2 py-2 font-medium">
                                    Data
                                </th>
                                <th scope="col" className="border-b border-white/10 px-2 py-2 text-right font-medium">
                                    Valor
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {points.map((point) => (
                                <tr key={point.observedOn}>
                                    <td className="border-b border-white/5 px-2 py-2">
                                        {formatDate(point.observedOn)}
                                    </td>
                                    <td className="border-b border-white/5 px-2 py-2 text-right text-white">
                                        {formatMoney(point.amount, currency)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </details>
        </figure>
    );
}
