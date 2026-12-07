import type { ReactNode } from 'react';

interface Props {
    title: string;
    subtitle?: string;
    children: ReactNode;
    footer?: ReactNode;
}

export default function AuthPanel({ title, subtitle, children, footer }: Props) {
    return (
        <main className="mx-auto flex w-full max-w-2xl flex-1 flex-col px-4 py-8 sm:px-6 sm:py-12">
            <div className="paper-sheet relative px-5 py-7 pr-24 sm:px-8 sm:py-9 sm:pr-32">
                <span className="tape -top-3 left-1/2 -translate-x-1/2 rotate-[-2deg]" />
                <span className="stamp absolute top-4 right-4">ficha do treinador</span>
                <h1 className="font-display mt-1 text-4xl leading-[0.95] sm:text-5xl">{title}</h1>
                {subtitle ? <p className="mt-3 max-w-xl text-sm leading-6 text-ink-soft">{subtitle}</p> : null}
                <div className="mt-6">{children}</div>
            </div>
            {footer ? <div className="mt-4 text-center text-sm text-ink-soft">{footer}</div> : null}
        </main>
    );
}
