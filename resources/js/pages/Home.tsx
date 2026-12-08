import AppLayout from '../components/AppLayout';
import ChatPanel from '../components/ChatPanel';
import { useB2Direction, useB3Direction, useVisualDirection, type VisualDirection } from '../lib/direction';
import B2Home from '../visual/b2/B2Home';
import B3Home from '../visual/b3/B3Home';
import DirectionHome from '../visual/DirectionHome';

interface Chat {
    conversationId: number;
    messages: {
        role: string;
        content: string;
        model: string | null;
        totalTokens: number | null;
        createdAt: string;
    }[];
}

interface Props {
    chat: Chat | null;
    authenticated: boolean;
}

export default function Home({ chat, authenticated }: Props) {
    const b2 = useB2Direction();
    const b3 = useB3Direction();
    const direction: VisualDirection | null = useVisualDirection();

    if (b3) {
        return <B3Home chat={chat} authenticated={authenticated} />;
    }

    if (b2) {
        return <B2Home chat={chat} authenticated={authenticated} />;
    }

    if (direction) {
        return <DirectionHome direction={direction} chat={chat} authenticated={authenticated} />;
    }

    return (
        <AppLayout active="/" fit>
            <main className="mx-auto flex w-full max-w-[78rem] min-h-0 flex-1 flex-col px-3 py-3 sm:px-6 sm:py-5 lg:px-8">
                <div className="flex min-h-0 flex-1 flex-col">
                    <ChatPanel chat={chat} authenticated={authenticated} />
                </div>
            </main>
        </AppLayout>
    );
}
