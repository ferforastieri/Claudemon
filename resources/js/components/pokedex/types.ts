export interface ChatCitation {
    source: string;
    url: string | null;
    label: string;
    retrievedAt: string;
}

export interface ChatMessage {
    role: string;
    content: string;
    model?: string | null;
    totalTokens?: number | null;
    citations?: ChatCitation[];
    createdAt?: string;
}

export interface ChatData {
    conversationId: number;
    messages: ChatMessage[];
}

export const NAV_ITEMS = [
    { href: '/', label: 'Início' },
    { href: '/pokedex', label: 'Pokédex' },
    { href: '/cartas', label: 'Cartas & preços' },
    { href: '/noticias', label: 'Notícias' },
    { href: '/competitivo', label: 'Competitivo' },
    { href: '/times', label: 'Times' },
    { href: '/buscar', label: 'Busca' },
    { href: '/perfil', label: 'Conta' },
];

export const LEGAL_LINKS = [
    { href: '/privacidade', label: 'Privacidade' },
    { href: '/termos', label: 'Termos' },
    { href: '/cookies', label: 'Cookies' },
    { href: '/contato', label: 'Contato' },
];

export const FAN_NOTICE =
    'Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou Game Freak.';

export function conversationTitle(chat: ChatData | null): string {
    const first = chat?.messages.find((message) => message.role === 'user');

    if (!first) {
        return 'Conversa atual';
    }

    const text = first.content.replace(/\s+/g, ' ').trim();

    return text.length > 46 ? `${text.slice(0, 46)}…` : text;
}

export function conversationCount(chat: ChatData | null): number {
    return chat?.messages.length ?? 0;
}

export function conversationTime(chat: ChatData | null): string {
    const last = chat?.messages.at(-1);

    if (!last?.createdAt) {
        return '';
    }

    const date = new Date(last.createdAt);

    if (Number.isNaN(date.getTime())) {
        return '';
    }

    return new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: '2-digit' }).format(date);
}

export function activeHref(url: string): string {
    const path = url.split('?')[0] ?? '/';

    if (path === '/') {
        return '/';
    }

    const match = NAV_ITEMS.filter((item) => item.href !== '/')
        .map((item) => item.href)
        .sort((a, b) => b.length - a.length)
        .find((href) => path.startsWith(href));

    if (match) {
        return match;
    }

    if (
        ['/login', '/register', '/forgot-password', '/reset-password', '/verify-email'].some((prefix) =>
            path.startsWith(prefix),
        )
    ) {
        return '/perfil';
    }

    return '';
}
