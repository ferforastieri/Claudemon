import { Link } from '@inertiajs/react';

interface Props {
    status?: number;
    title: string;
    description?: string;
}

export default function ErrorState({ status, title, description }: Props) {
    return (
        <main className="mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center px-4 py-16 sm:px-6">
            <div className="grid gap-6 sm:grid-cols-[7rem_1fr] sm:items-start">
                <div className="stamp w-fit px-4 py-3 text-xl">{status ?? 404}</div>
                <div>
                    <h1 className="font-display text-4xl leading-none sm:text-6xl">{title}</h1>
                    {description ? (
                        <p className="mt-4 max-w-xl text-sm leading-6 text-ink-soft">{description}</p>
                    ) : null}
                    <Link href="/" className="btn btn-primary mt-6">
                        Voltar ao caderno
                    </Link>
                </div>
            </div>
        </main>
    );
}
