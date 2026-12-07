import type { ReactNode } from 'react';

import AppLayout from './AppLayout';

interface Props {
    title: string;
    updatedAt: string;
    children: ReactNode;
}

export default function LegalPage({ title, updatedAt, children }: Props) {
    return (
        <AppLayout>
            <main className="mx-auto max-w-3xl px-4 py-12 sm:px-6 lg:px-8">
                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">Documentos legais</p>
                <h1 className="mt-2 text-3xl font-semibold tracking-tight text-white sm:text-4xl">{title}</h1>
                <p className="mt-2 text-xs text-slate-500">Atualizado em {updatedAt}</p>
                <div className="mt-8 space-y-6 text-sm leading-relaxed text-slate-300 [&_a]:font-semibold [&_a]:text-emerald-300 [&_a:hover]:text-emerald-200 [&_h2]:mt-8 [&_h2]:text-lg [&_h2]:font-semibold [&_h2]:text-white [&_li]:ml-5 [&_li]:list-disc [&_li]:pl-1 [&_strong]:text-white [&_ul]:space-y-2">
                    {children}
                </div>
            </main>
        </AppLayout>
    );
}
