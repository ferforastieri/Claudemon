import AppLayout from '../components/AppLayout';
import PokedexChat from '../components/pokedex/PokedexChat';
import type { ChatData } from '../components/pokedex/types';

interface Props {
    chat: ChatData | null;
    authenticated: boolean;
}

export default function Home({ chat, authenticated }: Props) {
    return (
        <AppLayout active="/" fit>
            <PokedexChat chat={chat} authenticated={authenticated} />
        </AppLayout>
    );
}
