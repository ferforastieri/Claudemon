import type { ReactNode } from 'react';

interface Props {
    eyebrow?: string;
    title: string;
    subtitle?: string;
    children: ReactNode;
    footer?: ReactNode;
}

export default function AuthPanel({ eyebrow = 'Conta', title, subtitle, children, footer }: Props) {
    return (
        <main className="mx-auto w-full max-w-md px-4 py-14 sm:px-6 sm:py-20">
            <section className="rounded-[2rem] border border-white/10 bg-white/[0.03] p-6 shadow-[0_30px_80px_rgba(0,0,0,0.35)] sm:p-8">
                <p className="text-xs font-semibold tracking-[0.18em] text-emerald-300 uppercase">{eyebrow}</p>
                <h1 className="mt-2 text-2xl font-semibold tracking-tight text-white sm:text-3xl">{title}</h1>
                {subtitle ? <p className="mt-2 text-sm leading-relaxed text-slate-400">{subtitle}</p> : null}
                <div className="mt-6">{children}</div>
            </section>
            {footer ? <div className="mt-5 text-center text-sm text-slate-400">{footer}</div> : null}
        </main>
    );
}
