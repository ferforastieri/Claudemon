import { Link } from '@inertiajs/react';

interface Props {
    basePath: string;
    page: number;
    hasPrevious: boolean;
    hasNext: boolean;
    query?: string;
    domain?: string;
    params?: Record<string, string | undefined>;
}

function pageHref(
    basePath: string,
    page: number,
    query?: string,
    domain?: string,
    extra?: Record<string, string | undefined>,
): string {
    const params = new URLSearchParams();

    if (query) params.set('q', query);
    if (domain) params.set('domain', domain);

    for (const [key, value] of Object.entries(extra ?? {})) {
        if (value) params.set(key, value);
    }

    if (page > 1) params.set('page', String(page));

    const search = params.toString();

    return search ? `${basePath}?${search}` : basePath;
}

export default function Pagination({ basePath, page, hasPrevious, hasNext, query, domain, params }: Props) {
    if (!hasPrevious && !hasNext) {
        return null;
    }

    return (
        <nav className="dex-pager" aria-label="Paginação">
            {hasPrevious ? (
                <Link href={pageHref(basePath, page - 1, query, domain, params)} preserveScroll className="dex-btn">
                    ← ANTERIOR
                </Link>
            ) : (
                <span className="dex-btn" aria-disabled="true" style={{ opacity: 0.45 }}>
                    ← ANTERIOR
                </span>
            )}

            <span className="dex-meta">PÁGINA {page}</span>

            {hasNext ? (
                <Link href={pageHref(basePath, page + 1, query, domain, params)} preserveScroll className="dex-btn">
                    PRÓXIMA →
                </Link>
            ) : (
                <span className="dex-btn" aria-disabled="true" style={{ opacity: 0.45 }}>
                    PRÓXIMA →
                </span>
            )}
        </nav>
    );
}
