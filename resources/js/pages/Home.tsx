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
        <AppLayout active="/" chat>
            <main className="flex min-h-0 flex-1 flex-col px-3 pt-3 pb-4 sm:px-5 sm:pt-5 sm:pb-6">
                <div className="mx-auto flex min-h-0 w-full max-w-5xl flex-1 flex-col">
                    <ChatPanel chat={chat} authenticated={authenticated} />
                </div>
            </main>
        </AppLayout>
    );
}
