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
    const stroke = currency === 'USD' ? '#1E1611' : '#B11226';

    return (
        <figure className="paper-sheet p-4 sm:p-5">
            <figcaption className="font-display text-2xl leading-none">{title}</figcaption>
            <p className="t-label mt-2 text-[0.56rem]">
                {formatDate(first.observedOn)} a {formatDate(last.observedOn)} · último{' '}
                {formatMoney(last.amount, currency)}
            </p>

            <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="mt-3 h-auto w-full" role="img" aria-labelledby={titleId}>
                <title id={titleId}>
                    Histórico de preço em {currency}: de {formatMoney(first.amount, currency)} em{' '}
                    {formatDate(first.observedOn)} a {formatMoney(last.amount, currency)} em{' '}
                    {formatDate(last.observedOn)}.
                </title>
                <desc>{points.length} ponto(s) de histórico. A tabela abaixo repete os mesmos dados.</desc>

                {[0, 0.25, 0.5, 0.75, 1].map((ratio) => (
                    <line
                        key={ratio}
                        x1={PADDING}
                        x2={WIDTH - PADDING}
                        y1={PADDING + chartHeight * ratio}
                        y2={PADDING + chartHeight * ratio}
                        stroke="rgba(91,74,58,0.25)"
                        strokeWidth="1"
                        strokeDasharray={ratio === 0 || ratio === 1 ? undefined : '3 4'}
                    />
                ))}

                <text x={PADDING} y={PADDING - 10} fill="#5B4A3A" fontFamily="monospace" fontSize="11">
                    {formatMoney(max, currency)}
                </text>
                <text x={PADDING} y={HEIGHT - PADDING + 20} fill="#5B4A3A" fontFamily="monospace" fontSize="11">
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
                        r="3.5"
                        fill={stroke}
                        stroke="#FAF1DD"
                        strokeWidth="2"
                    />
                ))}
            </svg>

            <details className="mt-2 border-t border-rule pt-2 text-sm">
                <summary className="cursor-pointer font-semibold text-ink underline decoration-combusken underline-offset-4">
                    Ver dados em tabela
                </summary>
                <div className="mt-2 overflow-x-auto">
                    <table className="ledger text-xs">
                        <caption className="sr-only">Histórico de preço em {currency}</caption>
                        <thead>
                            <tr>
                                <th scope="col">Data</th>
                                <th scope="col" className="text-right">
                                    Valor
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {points.map((point) => (
                                <tr key={point.observedOn}>
                                    <td>{formatDate(point.observedOn)}</td>
                                    <td className="num">{formatMoney(point.amount, currency)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </details>
        </figure>
    );
}
