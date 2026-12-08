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
            {hint && !error ? <span className="dex-field-hint mt-1 block">{hint}</span> : null}
            {error ? (
                <span role="alert" className="dex-error mt-1 block">
                    {error}
                </span>
            ) : null}
        </label>
    );
}
