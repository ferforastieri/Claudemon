import AppLayout from '../components/AppLayout';
import ChatPanel from '../components/ChatPanel';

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
