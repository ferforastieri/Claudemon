import { Link } from '@inertiajs/react';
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
            <main className="mx-auto w-full max-w-4xl flex-1 px-4 py-8 sm:px-6 sm:py-12">
                <div className="grid grid-cols-1 gap-8 lg:grid-cols-[13rem_minmax(0,1fr)]">
                    <aside className="lg:sticky lg:top-36 lg:self-start">
                        <p className="font-display text-2xl leading-none">Documento</p>
                        <p className="t-label mt-2 text-[0.58rem]">Atualizado em {updatedAt}</p>
                        <nav
                            aria-label="Documentos legais"
                            className="mt-4 flex flex-wrap gap-x-4 gap-y-1 text-sm lg:flex-col"
                        >
                            <Link href="/privacidade" className="link">
                                Privacidade
                            </Link>
                            <Link href="/termos" className="link">
                                Termos
                            </Link>
                            <Link href="/cookies" className="link">
                                Cookies
                            </Link>
                            <Link href="/contato" className="link">
                                Contato
                            </Link>
                        </nav>
                    </aside>

                    <article className="paper-sheet relative px-5 py-7 sm:px-8 sm:py-9">
                        <span className="tape -top-2 right-8 rotate-2" />
                        <h1 className="font-display text-4xl leading-none sm:text-5xl">{title}</h1>
                        <p className="t-label mt-3 text-[0.58rem]">Claudemon · caderno de campo · {updatedAt}</p>
                        <div className="legal-body mt-7">{children}</div>
                    </article>
                </div>
            </main>
        </AppLayout>
    );
}
