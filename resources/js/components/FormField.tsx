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
            <span className="t-label text-[0.6rem]">{label}</span>
            <input
                id={inputId}
                {...props}
                className={`field mt-1 ${className}`}
                aria-invalid={error ? true : undefined}
            />
            {hint && !error ? <span className="mt-1 block text-[0.7rem] text-ink-faint">{hint}</span> : null}
            {error ? (
                <span role="alert" className="mt-1 block text-[0.7rem] font-semibold text-margin">
                    {error}
                </span>
            ) : null}
        </label>
    );
}
