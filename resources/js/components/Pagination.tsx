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

    if (query) {
        params.set('q', query);
    }

    if (domain) {
        params.set('domain', domain);
    }

    for (const [key, value] of Object.entries(extra ?? {})) {
        if (value) {
            params.set(key, value);
        }
    }

    if (page > 1) {
        params.set('page', String(page));
    }

    const search = params.toString();

    return search ? `${basePath}?${search}` : basePath;
}

export default function Pagination({ basePath, page, hasPrevious, hasNext, query, domain, params }: Props) {
    if (!hasPrevious && !hasNext) {
        return null;
    }

    return (
        <nav
            className="mt-8 flex flex-wrap items-center justify-between gap-3 border-t-2 border-ink pt-3"
            aria-label="Paginação"
        >
            {hasPrevious ? (
                <Link href={pageHref(basePath, page - 1, query, domain, params)} preserveScroll className="btn">
                    ← Anterior
                </Link>
            ) : (
                <span className="btn cursor-default opacity-40">← Anterior</span>
            )}

            <span className="t-label text-[0.62rem]">Página {page}</span>

            {hasNext ? (
                <Link href={pageHref(basePath, page + 1, query, domain, params)} preserveScroll className="btn">
                    Próxima →
                </Link>
            ) : (
                <span className="btn cursor-default opacity-40">Próxima →</span>
            )}
        </nav>
    );
}
