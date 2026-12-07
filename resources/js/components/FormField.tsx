import { useId, type InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    error?: string;
    hint?: string;
}

export default function FormField({ label, error, hint, id, className = '', ...props }: Props) {
    const generatedId = useId();
    const inputId = id ?? generatedId;

    return (
        <label htmlFor={inputId} className="block">
            <span className="text-xs font-semibold tracking-wide text-slate-300 uppercase">{label}</span>
            <input
                id={inputId}
                {...props}
                className={`mt-1.5 w-full rounded-xl border bg-[#070b12]/70 px-3.5 py-2.5 text-sm text-white outline-none transition placeholder:text-slate-600 disabled:opacity-60 ${
                    error ? 'border-rose-400/50 focus:border-rose-300' : 'border-white/10 focus:border-emerald-300/50'
                } ${className}`}
            />
            {hint && !error ? <span className="mt-1 block text-xs text-slate-500">{hint}</span> : null}
            {error ? (
                <span role="alert" className="mt-1 block text-xs text-rose-300">
                    {error}
                </span>
            ) : null}
        </label>
    );
}
