interface Props {
    className?: string;
}

export function Skeleton({ className = '' }: Props) {
    return <div aria-hidden className={`animate-pulse rounded-xl bg-white/[0.06] ${className}`} />;
}

export default function PageSkeleton() {
    return (
        <div className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8" aria-busy="true" aria-label="Carregando conteúdo">
            <Skeleton className="h-4 w-24" />
            <Skeleton className="mt-3 h-10 w-80 max-w-full" />
            <Skeleton className="mt-8 h-12 w-full" />
            <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {Array.from({ length: 8 }).map((_, index) => (
                    <Skeleton key={index} className="h-48" />
                ))}
            </div>
        </div>
    );
}
