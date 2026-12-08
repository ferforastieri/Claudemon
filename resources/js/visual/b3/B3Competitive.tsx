import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { withB3Direction } from '../../lib/direction';
import type { VisualChat } from '../DirectionSidebar';
import { B3LegalStrip, B3PageHead } from './B3Chrome';
import B3Frame, { useB3Frame } from './B3Frame';
import { ArrowLeftIcon, ChevronIcon } from './B3Icons';
import PreviewSprite from '../PreviewSprite';

interface Period {
    id: number;
    generation: string;
    format: string;
    month: string;
    rating: string;
    cutoff: number;
    battles: number;
    sourceUrl: string;
    fetchedAt: string;
}

interface Usage {
    id: number;
    rank: number;
    name: string;
    pokemonId: number | null;
    usage: number;
    rawCount: number;
    delta: number | null;
}

interface Data {
    periods: Period[];
    selected: Period | null;
    usage: Usage[];
}

interface Filters {
    generation: string;
    format: string;
    month: string;
    rating: string;
}

type NavTab = 'map' | 'calls' | 'condition';

function formatLabel(format: string): string {
    const match = format.match(/^gen(\d+)(.+)$/);

    return match ? `Gen ${match[1]} ${match[2].toUpperCase()}` : format;
}

function formatMonth(month: string): string {
    const date = new Date(`${month}-01T00:00:00Z`);

    return Number.isNaN(date.getTime())
        ? month
        : new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(date);
}

function formatDelta(delta: number | null): string {
    if (delta === null) {
        return '—';
    }

    const arrow = delta > 0 ? '▲' : delta < 0 ? '▼' : '•';

    return `${arrow} ${delta > 0 ? '+' : ''}${delta.toFixed(2)}`;
}

function usageWidth(value: number): string {
    return `${Math.min(100, Math.max(3, value * 2))}%`;
}

function PokenavMap({ selected }: { selected: Period | null }) {
    return (
        <figure className="b3-map-panel">
            <figcaption className="b3-map-title">MAPA DO RECORTE ATUAL</figcaption>
            <div className="b3-map">
                <svg
                    viewBox="0 0 320 200"
                    shapeRendering="crispEdges"
                    preserveAspectRatio="xMidYMid slice"
                    aria-hidden
                    className="b3-map-art"
                >
                    <rect width="320" height="200" fill="#7ec8f0" />
                    <path
                        d="M0 40h40v-8h24V16h32v16h24v-8h48v24h24v-8h32v24h24v-8h40v32h-24v24h24v24h-32v16h-24v24h-40v-8h-40v16H80v-24H40v-24H16v-32H0z"
                        fill="#78c850"
                    />
                    <path
                        d="M40 48h24v8H40zM96 32h24v8H96zM168 40h24v8h-24zM224 48h24v8h-24zM72 80h24v8H72zM136 88h32v8h-32zM200 96h24v8h-24zM96 120h24v8H96zM160 136h40v8h-40zM232 144h24v8h-24zM48 152h24v8H48z"
                        fill="#5aa83c"
                    />
                    <path
                        d="M0 112h16v8H0zM32 120h24v8H32zM120 56h16v8h-16zM176 72h24v8h-24zM240 88h16v8h-16zM88 168h32v8H88zM184 176h40v8h-40z"
                        fill="#3f8f3a"
                    />
                    <path
                        d="M24 64h96v4H24zM120 64h24v4h-24zM144 64h48v4h-48zM192 64h64v4h-64zM48 104h72v4H48zM120 104h40v4h-40zM160 104h96v4h-96zM64 144h56v4H64zM120 144h72v4h-72zM192 144h72v4h-72z"
                        fill="#f0c020"
                    />
                    <path
                        d="M16 32h112v4H16zM128 32h96v4h-96zM224 32h80v4h-80zM32 176h80v4H32zM112 176h96v4h-96zM208 176h96v4h-96z"
                        fill="#e8a020"
                    />
                    <path
                        d="M48 56h8v8h-8zM112 40h8v8h-8zM184 48h8v8h-8zM232 64h8v8h-8zM80 112h8v8h-8zM152 96h8v8h-8zM208 104h8v8h-8zM104 152h8v8h-8zM176 144h8v8h-8zM248 152h8v8h-8z"
                        fill="#e03030"
                    />
                    <path d="M56 48h24v24H56z" fill="#f8f8f8" />
                    <path d="M60 52h16v16H60z" fill="#e03030" />
                    <path d="M66 56h4v8h-4zM62 60h12v4H62z" fill="#f8f8f8" />
                    <path d="M152 88h16v16h-16z" fill="#f8f8f8" />
                    <path d="M156 92h8v8h-8z" fill="#2060c0" />
                    <path d="M156 92h8v4h-8z" fill="#f8f8f8" />
                    <path d="M152 80l8-8 8 8z" fill="#ffffff" />
                </svg>
                <span className="b3-map-label b3-map-label-gen">
                    {selected ? selected.generation.toUpperCase() : 'GEN'}
                </span>
                <span className="b3-map-label b3-map-label-format">
                    {selected ? formatLabel(selected.format) : 'FORMATO'}
                </span>
                <span className="b3-map-label b3-map-label-rating">{selected ? selected.rating : 'RATING'}</span>
                <span className="b3-map-label b3-map-label-month">
                    {selected ? formatMonth(selected.month).toUpperCase() : 'MÊS'}
                </span>
                <span className="b3-map-here">VOCÊ ESTÁ AQUI</span>
            </div>
            <div className="b3-map-legend">
                <span>
                    <i className="b3-legend-dot b3-legend-city" aria-hidden /> CIDADE
                </span>
                <span>
                    <i className="b3-legend-dot b3-legend-route" aria-hidden /> ROTA
                </span>
                <span>
                    <i className="b3-legend-dot b3-legend-mark" aria-hidden /> RECORTE
                </span>
            </div>
        </figure>
    );
}

function ContactList({ usage, limit }: { usage: Usage[]; limit?: number }) {
    const items = limit ? usage.slice(0, limit) : usage;

    return (
        <ol className="b3-contact-list">
            {items.map((entry) => (
                <li key={entry.id} className="b3-contact">
                    <span className="b3-contact-rank">{String(entry.rank).padStart(2, '0')}</span>
                    <span className="b3-contact-sprite">
                        <PreviewSprite id={entry.pokemonId ?? 0} name={entry.name} className="b3-nav-sprite" />
                    </span>
                    <span className="b3-contact-name">{entry.name}</span>
                    <span className="b3-contact-usage">
                        <span className="b3-usage-track" aria-hidden>
                            <span style={{ width: usageWidth(entry.usage) }} />
                        </span>
                        <strong>{entry.usage.toFixed(2)}%</strong>
                    </span>
                    <span className={`b3-contact-delta ${entry.delta !== null && entry.delta < 0 ? 'is-down' : ''}`}>
                        {formatDelta(entry.delta)}
                    </span>
                </li>
            ))}
        </ol>
    );
}

function PokenavContent({ data, filters }: { data: Data; filters: Filters }) {
    const { variation } = useB3Frame();
    const [generation, setGeneration] = useState(filters.generation || data.selected?.generation || '');
    const [format, setFormat] = useState(filters.format || data.selected?.format || '');
    const [month, setMonth] = useState(filters.month || data.selected?.month || '');
    const [rating, setRating] = useState(filters.rating || data.selected?.rating || '');
    const [tab, setTab] = useState<NavTab>('map');

    const generations = [...new Set(data.periods.map((period) => period.generation))];
    const formats = [...new Set(data.periods.map((period) => period.format))];
    const months = [...new Set(data.periods.map((period) => period.month))];
    const ratings = [...new Set(data.periods.map((period) => period.rating))];
    const selected = data.selected;

    function submit(event: FormEvent) {
        event.preventDefault();
        const params: Record<string, string> = { direction: 'b3', variation };

        if (generation) params.generation = generation;
        if (format) params.format = format;
        if (month) params.month = month;
        if (rating) params.rating = rating;

        router.get('/competitivo', params, { preserveScroll: true });
    }

    function clear() {
        setGeneration('');
        setFormat('');
        setMonth('');
        setRating('');
        router.get('/competitivo', { direction: 'b3', variation }, { preserveScroll: true });
    }

    const filterFields = [
        {
            id: 'generation',
            label: 'GERAÇÃO',
            value: generation,
            set: setGeneration,
            options: generations,
            format: (value: string) => value,
        },
        { id: 'format', label: 'FORMATO', value: format, set: setFormat, options: formats, format: formatLabel },
        { id: 'month', label: 'MÊS', value: month, set: setMonth, options: months, format: formatMonth },
        {
            id: 'rating',
            label: 'PONTUAÇÃO',
            value: rating,
            set: setRating,
            options: ratings,
            format: (value: string) => value,
        },
    ];

    return (
        <div className="b3-content-scroll">
            <div className="b3-nav-page">
                <B3PageHead
                    title="POKéNAV"
                    kicker="NAVEGADOR POKéMON · COMPETITIVO"
                    meta={
                        selected
                            ? `${formatLabel(selected.format)} · ${formatMonth(selected.month).toUpperCase()}`
                            : 'SEM RECORTE'
                    }
                />

                <nav className="b3-nav-tabs" aria-label="Seções do PokéNav">
                    <button
                        type="button"
                        className={tab === 'map' ? 'is-active' : ''}
                        aria-pressed={tab === 'map'}
                        onClick={() => setTab('map')}
                    >
                        MAPA
                    </button>
                    <button
                        type="button"
                        className={tab === 'calls' ? 'is-active' : ''}
                        aria-pressed={tab === 'calls'}
                        onClick={() => setTab('calls')}
                    >
                        CHAMADAS
                    </button>
                    <button
                        type="button"
                        className={tab === 'condition' ? 'is-active' : ''}
                        aria-pressed={tab === 'condition'}
                        onClick={() => setTab('condition')}
                    >
                        CONDIÇÃO
                    </button>
                </nav>

                <div className="b3-nav-layout">
                    <section className="b3-nav-main" aria-label="Dados do PokéNav">
                        {tab === 'map' ? (
                            <>
                                <PokenavMap selected={selected} />
                                <div className="b3-nav-summary">
                                    <div>
                                        <p className="b3-nav-summary-label">ROTA ATUAL</p>
                                        <p className="b3-nav-summary-value">
                                            {selected
                                                ? `${formatLabel(selected.format)} · ${formatMonth(selected.month)}`
                                                : 'Nenhum recorte'}
                                        </p>
                                        <p className="b3-nav-summary-note">
                                            {selected
                                                ? `${selected.battles.toLocaleString('pt-BR')} batalhas · corte ${selected.cutoff} · rating ${selected.rating}`
                                                : 'Importe um recorte mensal para começar.'}
                                        </p>
                                    </div>
                                    <div className="b3-nav-contacts">
                                        <p className="b3-nav-summary-label">CONTATOS</p>
                                        <ContactList usage={data.usage} limit={4} />
                                    </div>
                                </div>
                            </>
                        ) : null}

                        {tab === 'calls' ? (
                            <div className="b3-calls-panel">
                                <div className="b3-calls-head">
                                    <p className="b3-nav-summary-label">MATCH CALL · USO MENSAL</p>
                                    <p className="b3-nav-summary-note">
                                        {data.usage.length} contatos no recorte. A barra representa o uso; a seta, a
                                        variação em pontos percentuais.
                                    </p>
                                </div>
                                <ContactList usage={data.usage} />
                            </div>
                        ) : null}

                        {tab === 'condition' ? (
                            <div className="b3-condition-panel">
                                <div className="b3-calls-head">
                                    <p className="b3-nav-summary-label">CONDIÇÃO · TOP 10</p>
                                    <p className="b3-nav-summary-note">
                                        Quanto maior a barra, mais o Pokémon aparece no recorte selecionado.
                                    </p>
                                </div>
                                <ol className="b3-condition-list">
                                    {data.usage.slice(0, 10).map((entry) => (
                                        <li key={entry.id}>
                                            <span className="b3-condition-name">{entry.name}</span>
                                            <span className="b3-condition-track" aria-hidden>
                                                <span style={{ width: usageWidth(entry.usage) }} />
                                            </span>
                                            <span className="b3-condition-value">{entry.usage.toFixed(2)}%</span>
                                        </li>
                                    ))}
                                </ol>
                            </div>
                        ) : null}

                        {!selected ? (
                            <div className="b3-nav-empty">
                                <p className="b3-nav-summary-label">SEM DADOS</p>
                                <p>Nenhum período competitivo. Importe um recorte mensal do Smogon para começar.</p>
                            </div>
                        ) : null}
                    </section>

                    <aside className="b3-nav-side" aria-label="Filtros do PokéNav">
                        <form id="b3-nav-form" onSubmit={submit} className="b3-nav-filters">
                            <p className="b3-nav-side-title">ROTA</p>
                            {filterFields.map((field) => (
                                <div key={field.id} className="b3-nav-field">
                                    <label htmlFor={`b3-nav-${field.id}`}>{field.label}</label>
                                    <select
                                        id={`b3-nav-${field.id}`}
                                        value={field.value}
                                        onChange={(event) => field.set(event.target.value)}
                                    >
                                        <option value="">TODOS</option>
                                        {field.options.map((value) => (
                                            <option key={value} value={value}>
                                                {field.format(value)}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                            ))}

                            <div className="b3-nav-actions">
                                <button type="submit" className="b3-nav-action">
                                    <span className="b3-button-face b3-button-a">A</span>
                                    FILTRAR
                                </button>
                                <button type="button" className="b3-nav-action" onClick={clear}>
                                    <span className="b3-button-face b3-button-b">B</span>
                                    LIMPAR
                                </button>
                            </div>

                            <p className="b3-nav-source">
                                Fonte:{' '}
                                {selected?.sourceUrl ? (
                                    <a href={selected.sourceUrl} target="_blank" rel="noreferrer">
                                        Smogon
                                    </a>
                                ) : (
                                    'Smogon'
                                )}
                            </p>
                        </form>

                        {selected ? (
                            <div className="b3-nav-route-card">
                                <p className="b3-nav-side-title">DETALHES</p>
                                <dl>
                                    <div>
                                        <dt>AMOSTRA</dt>
                                        <dd>{selected.battles.toLocaleString('pt-BR')}</dd>
                                    </div>
                                    <div>
                                        <dt>CORTE</dt>
                                        <dd>{selected.cutoff}</dd>
                                    </div>
                                    <div>
                                        <dt>RATING</dt>
                                        <dd>{selected.rating}</dd>
                                    </div>
                                    <div>
                                        <dt>PERÍODO</dt>
                                        <dd>{formatMonth(selected.month)}</dd>
                                    </div>
                                </dl>
                                <Link
                                    href={withB3Direction(`/competitivo/${selected.id}`, variation)}
                                    className="b3-action-button b3-action-small"
                                >
                                    <ChevronIcon />
                                    ABRIR DETALHE
                                </Link>
                            </div>
                        ) : null}
                    </aside>
                </div>

                <p className="b3-nav-note">
                    Dados públicos do Smogon, com amostra e corte em cada recorte. A barra de uso é uma leitura do
                    ranking, não uma previsão.
                </p>

                <div className="b3-nav-bottom">
                    <button type="submit" form="b3-nav-form" className="b3-nav-bottom-action">
                        <span className="b3-button-face b3-button-a">A</span> FILTRAR
                    </button>
                    <button type="button" className="b3-nav-bottom-action" onClick={clear}>
                        <span className="b3-button-face b3-button-b">B</span> LIMPAR
                    </button>
                    <span className="b3-nav-bottom-brand">
                        <ArrowLeftIcon /> POKéMON NAVIGATOR
                    </span>
                </div>

                <B3LegalStrip />
            </div>
        </div>
    );
}

export default function B3Competitive({
    data,
    filters,
    chat = null,
    authenticated = false,
}: {
    data: Data;
    filters: Filters;
    chat?: VisualChat | null;
    authenticated?: boolean;
}) {
    return (
        <B3Frame variant="nav" active="/competitivo" chat={chat} authenticated={authenticated}>
            <PokenavContent data={data} filters={filters} />
        </B3Frame>
    );
}
