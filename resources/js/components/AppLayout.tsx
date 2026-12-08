import type { ReactNode } from 'react';

import PokedexLayout from './pokedex/PokedexLayout';

interface Props {
    children: ReactNode;
    active?: string;
    fit?: boolean;
    variant?: 'dex' | 'nav';
}

export default function AppLayout({ children, active, variant = 'dex' }: Props) {
    return (
        <PokedexLayout active={active} variant={variant}>
            {children}
        </PokedexLayout>
    );
}
