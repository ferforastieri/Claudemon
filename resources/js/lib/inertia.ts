import { usePage } from '@inertiajs/react';

export function useStatus(): string | null {
    const { status } = usePage().props;

    return typeof status === 'string' ? status : null;
}
