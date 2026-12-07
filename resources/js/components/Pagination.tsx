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
        <nav className="mt-10 flex items-center justify-center gap-3" aria-label="Paginação">
            {hasPrevious ? (
                <Link
                    href={pageHref(basePath, page - 1, query, domain, params)}
                    preserveScroll
                    className="rounded-full border border-white/10 bg-white/[0.03] px-4 py-2 text-sm text-slate-200 transition hover:border-emerald-300/30 hover:text-emerald-200"
                >
                    ← Anterior
                </Link>
            ) : (
                <span className="rounded-full border border-white/5 px-4 py-2 text-sm text-slate-600">← Anterior</span>
            )}

            <span className="text-sm text-slate-400">Página {page}</span>

            {hasNext ? (
                <Link
                    href={pageHref(basePath, page + 1, query, domain, params)}
                    preserveScroll
                    className="rounded-full border border-white/10 bg-white/[0.03] px-4 py-2 text-sm text-slate-200 transition hover:border-emerald-300/30 hover:text-emerald-200"
                >
                    Próxima →
                </Link>
            ) : (
                <span className="rounded-full border border-white/5 px-4 py-2 text-sm text-slate-600">Próxima →</span>
            )}
        </nav>
    );
}
