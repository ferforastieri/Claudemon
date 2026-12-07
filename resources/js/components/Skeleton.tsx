interface Props {
    className?: string;
}

export function Skeleton({ className = '' }: Props) {
    return <div aria-hidden className={`animate-pulse bg-paper-deep ${className}`} />;
}

export default function PageSkeleton() {
    return (
        <div
            className="mx-auto w-full max-w-[78rem] flex-1 px-4 py-8 sm:px-6 lg:px-8"
            aria-busy="true"
            aria-label="Carregando conteúdo"
        >
            <Skeleton className="h-3 w-28" />
            <Skeleton className="mt-3 h-12 w-96 max-w-full" />
            <Skeleton className="mt-6 h-10 w-full" />
            <div className="mt-6 grid gap-3 sm:grid-cols-2">
                {Array.from({ length: 8 }).map((_, index) => (
                    <Skeleton key={index} className="h-16" />
                ))}
            </div>
        </div>
    );
}
