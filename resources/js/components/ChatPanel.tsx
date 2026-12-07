import { Link, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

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
    const [guestNotice, setGuestNotice] = useState<string | null>(null);
    const inputRef = useRef<HTMLInputElement>(null);
    const logRef = useRef<HTMLDivElement>(null);
    const messages = chat?.messages ?? [];
    const hasMessages = messages.length > 0;

    useEffect(() => {
        if (logRef.current) {
            logRef.current.scrollTop = logRef.current.scrollHeight;
        }
    }, [messages.length, form.processing, guestNotice]);

    function send(text: string) {
        const message = text.trim();

        if (!message || form.processing) {
            return;
        }

        if (!authenticated) {
            setGuestNotice(message);
            return;
        }

        setLastMessage(message);
        setGuestNotice(null);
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

    function choose(text: string) {
        form.setData('message', text);
        setGuestNotice(null);
        inputRef.current?.focus();
    }

    return (
        <section
            aria-label="Chat com o Claudemon"
            className="chat-enter relative flex min-h-0 flex-1 flex-col overflow-hidden rounded-[1.75rem] bg-gradient-to-br from-[#F9A03F]/45 via-[#B11226]/30 to-[#F2B705]/40 p-px shadow-[0_30px_80px_-30px_rgba(249,160,63,0.35)]"
        >
            <div className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-[calc(1.75rem-1px)] bg-[#160C08]/95 backdrop-blur">
                <h1 className="sr-only">Claudemon, assistente Pokémon</h1>

                <div className="flex items-center justify-between gap-3 border-b border-[#F9A03F]/15 px-4 py-3 sm:px-5 sm:py-4">
                    <div className="flex min-w-0 items-center gap-3">
                        <span className="sprite-glow grid h-10 w-10 shrink-0 place-items-center overflow-hidden rounded-full bg-[#F9A03F]/10 ring-1 ring-[#F9A03F]/30">
                            <img
                                src="/brand/257-pixel.png"
                                alt=""
                                aria-hidden
                                className="sprite-pixel h-8 w-8 object-contain"
                            />
                        </span>
                        <div className="min-w-0">
                            <p className="truncate text-sm font-semibold text-[#FFF3DC]">Claudemon</p>
                            <p className="truncate text-xs text-[#FFD9A0]/60">
                                Assistente Pokémon · Pokédex, cartas e competitivo
                            </p>
                        </div>
                    </div>
                    <span className="shrink-0 rounded-full border border-[#F2B705]/30 bg-[#F2B705]/10 px-2.5 py-1 text-[0.65rem] font-semibold tracking-wider text-[#F7C948] uppercase">
                        beta
                    </span>
                </div>

                <div
                    ref={logRef}
                    role="log"
                    aria-live="polite"
                    aria-relevant="additions"
                    aria-label="Mensagens da conversa"
                    className="flex-1 space-y-4 overflow-y-auto px-3 py-5 sm:px-5"
                >
                    {!hasMessages && !guestNotice ? (
                        <div className="flex h-full flex-col items-center justify-center px-2 py-6 text-center">
                            <img
                                src="/brand/255-artwork.png"
                                alt=""
                                aria-hidden
                                className="sprite-glow sprite-float h-32 w-32 object-contain sm:h-40 sm:w-40"
                            />
                            <p className="brand-text mt-5 text-2xl font-semibold tracking-tight sm:text-3xl">
                                Oi, treinador!
                            </p>
                            <p className="mt-3 max-w-lg text-sm leading-relaxed text-[#FFF3DC]/70">{GREETING}</p>

                            <div className="mt-6 flex max-w-2xl flex-wrap justify-center gap-2">
                                {SUGGESTIONS.map((suggestion) => (
                                    <button
                                        key={suggestion}
                                        type="button"
                                        onClick={() => choose(suggestion)}
                                        className="rounded-full border border-[#F9A03F]/20 bg-[#F9A03F]/[0.06] px-3.5 py-2 text-xs font-medium text-[#FFD9A0] transition hover:border-[#F9A03F]/50 hover:bg-[#F9A03F]/15 hover:text-[#FFF3DC]"
                                    >
                                        {suggestion}
                                    </button>
                                ))}
                            </div>

                            {!authenticated ? (
                                <p className="mt-5 max-w-md text-xs leading-relaxed text-[#FFF3DC]/60">
                                    Você pode explorar as sugestões. Para enviar e receber respostas, entre ou crie uma
                                    conta.
                                </p>
                            ) : null}
                        </div>
                    ) : null}

                    {messages.map((message, index) => (
                        <Bubble
                            key={`${message.role}-${message.createdAt ?? index}-${index}`}
                            role={message.role}
                            text={message.content}
                            tokens={message.totalTokens}
                            citations={message.citations}
                        />
                    ))}

                    {guestNotice ? (
                        <div className="chat-bubble rounded-2xl border border-[#F9A03F]/25 bg-[#F9A03F]/[0.06] p-4 sm:p-5">
                            <p className="text-xs font-semibold tracking-[0.14em] text-[#F7C948] uppercase">
                                Sua pergunta está pronta
                            </p>
                            <p className="mt-2 text-sm leading-relaxed text-[#FFF3DC]/85">“{guestNotice}”</p>
                            <p className="mt-3 text-sm leading-relaxed text-[#FFF3DC]/60">
                                Entre ou crie uma conta para enviar e receber a resposta do Claudemon.
                            </p>
                            <div className="mt-4 flex flex-wrap gap-2">
                                <Link
                                    href="/login"
                                    className="rounded-full bg-gradient-to-r from-[#F9A03F] to-[#E4572E] px-4 py-2 text-sm font-semibold text-[#1A0F0A] transition hover:brightness-110"
                                >
                                    Entrar
                                </Link>
                                <Link
                                    href="/register"
                                    className="rounded-full border border-[#F9A03F]/30 px-4 py-2 text-sm font-semibold text-[#FFD9A0] transition hover:border-[#F9A03F]/60 hover:text-[#FFF3DC]"
                                >
                                    Criar conta
                                </Link>
                            </div>
                        </div>
                    ) : null}

                    {form.processing ? (
                        <div className="chat-bubble flex gap-3" role="status" aria-live="polite">
                            <span className="sprite-glow grid h-7 w-7 shrink-0 place-items-center overflow-hidden rounded-full bg-[#E4572E]/15 ring-1 ring-[#E4572E]/30">
                                <img
                                    src="/brand/256-pixel.png"
                                    alt=""
                                    aria-hidden
                                    className="sprite-pixel h-6 w-6 object-contain"
                                />
                            </span>
                            <p className="flex items-center gap-1.5 rounded-2xl rounded-tl-sm bg-white/[0.04] px-4 py-3 text-sm text-[#FFD9A0]/70 ring-1 ring-white/5">
                                Consultando o Claudemon
                                <span className="flex gap-0.5" aria-hidden>
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-[#F9A03F]" />
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-[#E4572E]" />
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-[#F2B705]" />
                                </span>
                            </p>
                        </div>
                    ) : null}

                    {chatError ? (
                        <div
                            role="alert"
                            className="rounded-2xl border border-[#B11226]/40 bg-[#B11226]/15 px-4 py-3 text-sm text-[#FFD9A0]"
                        >
                            <p>{chatError}</p>
                            {lastMessage ? (
                                <button
                                    type="button"
                                    onClick={retry}
                                    className="mt-2 font-semibold text-[#F7C948] hover:text-[#FFF3DC]"
                                >
                                    Tentar novamente
                                </button>
                            ) : null}
                        </div>
                    ) : null}
                </div>

                <div className="border-t border-[#F9A03F]/15 px-3 pt-3 pb-3 sm:px-5 sm:pb-4">
                    {hasMessages ? (
                        <div className="mb-3 flex gap-2 overflow-x-auto pb-1">
                            {SUGGESTIONS.map((suggestion) => (
                                <button
                                    key={suggestion}
                                    type="button"
                                    onClick={() => choose(suggestion)}
                                    className="shrink-0 rounded-full border border-[#F9A03F]/15 bg-[#F9A03F]/[0.04] px-3 py-1.5 text-xs text-[#FFF3DC]/60 transition hover:border-[#F9A03F]/40 hover:text-[#FFD9A0]"
                                >
                                    {suggestion}
                                </button>
                            ))}
                        </div>
                    ) : null}

                    <form
                        onSubmit={submit}
                        className="flex items-center gap-2 rounded-2xl border border-[#F9A03F]/20 bg-[#120A07]/80 p-2 transition focus-within:border-[#F9A03F]/60 focus-within:ring-2 focus-within:ring-[#F9A03F]/20"
                    >
                        <label htmlFor="chat-message" className="sr-only">
                            Mensagem para o Claudemon
                        </label>
                        <input
                            id="chat-message"
                            ref={inputRef}
                            value={form.data.message}
                            onChange={(event) => form.setData('message', event.target.value)}
                            placeholder="Pergunte sobre um Pokémon, carta ou time..."
                            maxLength={2000}
                            disabled={form.processing}
                            autoComplete="off"
                            className="min-w-0 flex-1 bg-transparent px-3 py-2 text-sm text-[#FFF3DC] outline-none placeholder:text-[#FFF3DC]/50 disabled:opacity-60"
                        />
                        {form.processing ? (
                            <button
                                type="button"
                                onClick={() => form.cancel()}
                                className="rounded-xl border border-[#F9A03F]/25 px-3 py-2 text-xs font-semibold text-[#FFD9A0] transition hover:border-[#F9A03F]/50 hover:text-[#FFF3DC]"
                            >
                                Cancelar
                            </button>
                        ) : (
                            <button
                                type="submit"
                                className="grid h-10 w-10 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-[#F9A03F] to-[#E4572E] text-[#1A0F0A] transition hover:from-[#FFD9A0] hover:to-[#F9A03F] disabled:cursor-not-allowed disabled:opacity-40"
                                disabled={!form.data.message.trim()}
                                aria-label="Enviar mensagem"
                            >
                                <SendIcon />
                            </button>
                        )}
                    </form>
                    {form.errors.message ? <p className="mt-2 text-xs text-[#F7C948]">{form.errors.message}</p> : null}
                    <p className="mt-2 text-center text-[0.7rem] text-[#FFF3DC]/55">
                        Respostas podem conter erros. Confirme dados importantes nas fontes.
                    </p>
                </div>
            </div>
        </section>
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
        <div className={`chat-bubble flex gap-3 ${isAssistant ? '' : 'flex-row-reverse'}`}>
            {isAssistant ? (
                <span className="sprite-glow grid h-7 w-7 shrink-0 place-items-center overflow-hidden rounded-full bg-[#F9A03F]/10 ring-1 ring-[#F9A03F]/25">
                    <img
                        src="/brand/257-pixel.png"
                        alt=""
                        aria-hidden
                        className="sprite-pixel h-6 w-6 object-contain"
                    />
                </span>
            ) : (
                <span className="grid h-7 w-7 shrink-0 place-items-center rounded-full bg-gradient-to-br from-[#F9A03F] to-[#E4572E] text-[0.6rem] font-bold text-[#1A0F0A]">
                    EU
                </span>
            )}
            <div className="max-w-[85%]">
                <p
                    className={`rounded-2xl px-4 py-3 text-sm leading-relaxed whitespace-pre-wrap ${
                        isAssistant
                            ? 'rounded-tl-sm bg-white/[0.04] text-[#FFF3DC]/85 ring-1 ring-white/5'
                            : 'rounded-tr-sm bg-gradient-to-br from-[#F9A03F]/25 to-[#E4572E]/20 text-[#FFF3DC] ring-1 ring-[#F9A03F]/25'
                    }`}
                >
                    {text}
                </p>
                {isAssistant && tokens ? (
                    <p className="mt-1 text-right text-[0.6rem] text-[#FFF3DC]/50">{tokens} tokens</p>
                ) : null}
                {isAssistant && citations && citations.length > 0 ? (
                    <div className="mt-2 rounded-xl border border-[#F9A03F]/15 bg-[#F9A03F]/[0.03] px-3 py-2 text-[0.65rem] text-[#FFF3DC]/55">
                        <p className="font-semibold tracking-wide text-[#FFD9A0]/60 uppercase">Fontes</p>
                        <ul className="mt-1 space-y-0.5">
                            {citations.map((citation, index) =>
                                citation.url ? (
                                    <li key={`${citation.url}-${index}`}>
                                        <a href={citation.url} className="text-[#F7C948] hover:text-[#FFF3DC]">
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

function SendIcon() {
    return (
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="h-4 w-4" aria-hidden>
            <path d="m5 12 14-7-4.5 14-3-5.5L5 12Z" />
        </svg>
    );
}
