import { Link, useForm, usePage } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

interface Message {
    role: string;
    content: string;
    model?: string | null;
    totalTokens?: number | null;
    citations?: { source: string; url: string | null; label: string; retrievedAt: string }[];
    createdAt?: string;
}

interface Chat {
    conversationId: number;
    messages: Message[];
}

const SUGGESTIONS = ['Qual o preço do Charizard base set?', 'Me fale sobre o Pikachu', 'Quais são os tipos do Gengar?'];

const GREETING =
    'Olá! Eu sou o Claudemon. Posso ajudar com a Pokédex, cartas, preços e dados competitivos. O que você quer saber?';

export default function ChatPanel({ chat, authenticated }: { chat: Chat | null; authenticated: boolean }) {
    const page = usePage();
    const chatError = typeof page.props.chat_error === 'string' ? page.props.chat_error : null;
    const form = useForm({ message: '' });
    const [lastMessage, setLastMessage] = useState('');
    const messages = chat?.messages ?? [];

    function send(text: string) {
        const message = text.trim();

        if (!message || form.processing) {
            return;
        }

        setLastMessage(message);
        form.setData('message', message);
        form.post('/chat', {
            preserveScroll: true,
            onSuccess: () => form.reset('message'),
        });
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        send(form.data.message);
    }

    function retry() {
        if (lastMessage) {
            send(lastMessage);
        }
    }

    return (
        <div className="flex h-full min-h-[28rem] flex-col overflow-hidden rounded-[1.75rem] border border-white/10 bg-[#0b1220]/90 shadow-2xl shadow-black/40 backdrop-blur">
            <div className="flex items-center justify-between border-b border-white/5 px-5 py-4">
                <div className="flex items-center gap-3">
                    <div className="grid h-9 w-9 place-items-center rounded-full bg-emerald-400/15 text-emerald-300 ring-1 ring-emerald-400/30">
                        <ChatIcon />
                    </div>
                    <div>
                        <p className="text-sm font-semibold text-white">Claudemon</p>
                        <p className="text-xs text-slate-400">Assistente Pokémon · beta</p>
                    </div>
                </div>
                <span className="rounded-full border border-emerald-300/25 bg-emerald-300/10 px-2.5 py-1 text-[0.65rem] font-semibold tracking-wider text-emerald-200 uppercase">
                    IA
                </span>
            </div>

            <div className="flex-1 space-y-4 overflow-y-auto px-4 py-5 sm:px-5" aria-live="polite">
                <Bubble role="assistant" text={GREETING} />

                {messages.map((message, index) => (
                    <Bubble
                        key={`${message.role}-${message.createdAt ?? index}-${index}`}
                        role={message.role}
                        text={message.content}
                        tokens={message.totalTokens}
                        citations={message.citations}
                    />
                ))}

                {form.processing ? (
                    <div className="flex gap-3">
                        <div className="grid h-7 w-7 shrink-0 place-items-center rounded-full bg-emerald-400/15 text-[0.6rem] font-bold text-emerald-200 ring-1 ring-emerald-400/25">
                            C
                        </div>
                        <p className="rounded-2xl rounded-tl-sm bg-white/[0.04] px-4 py-3 text-sm text-slate-400 ring-1 ring-white/5">
                            Consultando o assistente...
                        </p>
                    </div>
                ) : null}

                {chatError ? (
                    <div
                        role="alert"
                        className="rounded-2xl border border-rose-300/20 bg-rose-400/10 px-4 py-3 text-sm text-rose-100"
                    >
                        <p>{chatError}</p>
                        {lastMessage ? (
                            <button
                                type="button"
                                onClick={retry}
                                className="mt-2 font-semibold text-rose-200 hover:text-white"
                            >
                                Tentar novamente
                            </button>
                        ) : null}
                    </div>
                ) : null}
            </div>

            <div className="border-t border-white/5 px-4 pb-4 pt-3 sm:px-5">
                {authenticated ? (
                    <>
                        <div className="mb-3 flex flex-wrap gap-2">
                            {SUGGESTIONS.map((suggestion) => (
                                <button
                                    key={suggestion}
                                    type="button"
                                    onClick={() => form.setData('message', suggestion)}
                                    className="rounded-full border border-white/10 bg-white/[0.02] px-3 py-1.5 text-xs text-slate-300 transition hover:border-emerald-300/30 hover:text-emerald-200"
                                >
                                    {suggestion}
                                </button>
                            ))}
                        </div>

                        <form
                            onSubmit={submit}
                            className="flex items-center gap-2 rounded-2xl border border-white/10 bg-black/30 p-2 focus-within:border-emerald-300/40"
                        >
                            <input
                                value={form.data.message}
                                onChange={(event) => form.setData('message', event.target.value)}
                                placeholder="Pergunte sobre um Pokémon, carta ou time..."
                                maxLength={2000}
                                disabled={form.processing}
                                className="min-w-0 flex-1 bg-transparent px-3 py-2 text-sm text-white outline-none placeholder:text-slate-500 disabled:opacity-60"
                            />
                            {form.processing ? (
                                <button
                                    type="button"
                                    onClick={() => form.cancel()}
                                    className="rounded-xl border border-white/15 px-3 py-2 text-xs font-semibold text-slate-200 hover:text-white"
                                >
                                    Cancelar
                                </button>
                            ) : (
                                <button
                                    type="submit"
                                    className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-emerald-400 text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-40"
                                    disabled={!form.data.message.trim()}
                                    aria-label="Enviar mensagem"
                                >
                                    <SendIcon />
                                </button>
                            )}
                        </form>
                        {form.errors.message ? (
                            <p className="mt-2 text-xs text-rose-300">{form.errors.message}</p>
                        ) : null}
                        <p className="mt-2 text-center text-[0.7rem] text-slate-500">
                            Respostas podem conter erros. Confirme dados importantes nas fontes.
                        </p>
                    </>
                ) : (
                    <div className="rounded-2xl border border-white/10 bg-white/[0.02] p-4 text-center text-sm text-slate-300">
                        <Link href="/login" className="font-semibold text-emerald-300 hover:text-emerald-200">
                            Entre
                        </Link>{' '}
                        para conversar com o assistente e manter o histórico.
                    </div>
                )}
            </div>
        </div>
    );
}

function Bubble({
    role,
    text,
    tokens,
    citations,
}: {
    role: string;
    text: string;
    tokens?: number | null;
    citations?: { source: string; url: string | null; label: string }[];
}) {
    const isAssistant = role === 'assistant';

    return (
        <div className={`flex gap-3 ${isAssistant ? '' : 'flex-row-reverse'}`}>
            <div
                className={`grid h-7 w-7 shrink-0 place-items-center rounded-full text-[0.6rem] font-bold ${
                    isAssistant
                        ? 'bg-emerald-400/15 text-emerald-200 ring-1 ring-emerald-400/25'
                        : 'bg-white/10 text-slate-200'
                }`}
            >
                {isAssistant ? 'C' : 'EU'}
            </div>
            <div className="max-w-[85%]">
                <p
                    className={`rounded-2xl px-4 py-3 text-sm leading-relaxed whitespace-pre-wrap ${
                        isAssistant
                            ? 'rounded-tl-sm bg-white/[0.04] text-slate-200 ring-1 ring-white/5'
                            : 'rounded-tr-sm bg-emerald-400/15 text-emerald-50 ring-1 ring-emerald-300/20'
                    }`}
                >
                    {text}
                </p>
                {isAssistant && tokens ? (
                    <p className="mt-1 text-right text-[0.6rem] text-slate-600">{tokens} tokens</p>
                ) : null}
                {isAssistant && citations && citations.length > 0 ? (
                    <div className="mt-2 rounded-xl border border-white/10 bg-white/[0.02] px-3 py-2 text-[0.65rem] text-slate-400">
                        <p className="font-semibold tracking-wide text-slate-500 uppercase">Fontes</p>
                        <ul className="mt-1 space-y-0.5">
                            {citations.map((citation, index) =>
                                citation.url ? (
                                    <li key={`${citation.url}-${index}`}>
                                        <a href={citation.url} className="text-emerald-300 hover:text-emerald-200">
                                            {citation.label}
                                        </a>{' '}
                                        · {citation.source}
                                    </li>
                                ) : (
                                    <li key={`${citation.source}-${index}`}>
                                        {citation.label} · {citation.source}
                                    </li>
                                ),
                            )}
                        </ul>
                    </div>
                ) : null}
            </div>
        </div>
    );
}

function ChatIcon() {
    return (
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" className="h-4 w-4" aria-hidden>
            <path d="M21 11.5a8.4 8.4 0 0 1-9 8.4 8.9 8.9 0 0 1-3.8-.9L3 21l2-4.7A8.4 8.4 0 0 1 12 3a8.4 8.4 0 0 1 9 8.5Z" />
        </svg>
    );
}

function SendIcon() {
    return (
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="h-4 w-4" aria-hidden>
            <path d="m5 12 14-7-4.5 14-3-5.5L5 12Z" />
        </svg>
    );
}
