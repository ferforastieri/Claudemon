import { Link } from '@inertiajs/react';

interface Props {
    status?: number;
    title: string;
    description?: string;
}

export default function ErrorState({ status, title, description }: Props) {
    return (
        <main className="mx-auto flex min-h-[60vh] max-w-xl flex-col items-center justify-center px-4 py-16 text-center">
            {status ? <p className="font-mono text-sm text-emerald-300">{status}</p> : null}
            <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white">{title}</h1>
            {description ? <p className="mt-3 text-sm text-slate-400">{description}</p> : null}
            <Link
                href="/"
                className="mt-6 rounded-full border border-white/15 px-5 py-2.5 text-sm font-semibold text-white transition hover:border-emerald-300/40 hover:text-emerald-100"
            >
                Voltar para o início
            </Link>
        </main>
    );
}
