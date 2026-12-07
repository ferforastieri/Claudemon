import { Link, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

import PokemonSprite from './PokemonSprite';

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

const GREETING = 'Sou o Claudemon. Consulte a Pokédex, cartas, preços e dados competitivos.';

const DRAFT_KEY = 'claudemon:guest-note';

function readDraft(): string | null {
    try {
        return window.sessionStorage.getItem(DRAFT_KEY);
    } catch {
        return null;
    }
}

function saveDraft(text: string) {
    try {
        window.sessionStorage.setItem(DRAFT_KEY, text);
    } catch {
        // Storage can be unavailable; the guest card still works for this visit.
    }
}

function clearDraft() {
    try {
        window.sessionStorage.removeItem(DRAFT_KEY);
    } catch {
        // Nothing to clear when storage is unavailable.
    }
}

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
        const draft = readDraft();

        if (!draft) {
            return;
        }

        if (authenticated) {
            form.setData('message', draft);
            clearDraft();
        } else {
            setGuestNotice(draft);
        }
        // The home remounts on navigation; this only restores the note once per visit.
    }, [authenticated]);

    useEffect(() => {
        if (!logRef.current || (!hasMessages && !guestNotice && !form.processing)) {
            return;
        }

        logRef.current.scrollTop = logRef.current.scrollHeight;
    }, [messages.length, form.processing, guestNotice, hasMessages]);

    function send(text: string) {
        const message = text.trim();

        if (!message || form.processing) {
            return;
        }

        if (!authenticated) {
            saveDraft(message);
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
        clearDraft();
        setGuestNotice(null);
        inputRef.current?.focus();
    }

    const today = new Intl.DateTimeFormat('pt-BR', {
        day: '2-digit',
        month: 'long',
        year: 'numeric',
    }).format(new Date());

    return (
        <section
            aria-label="Chat com o Claudemon"
            className="page-in flex min-h-0 min-w-0 flex-1 flex-col border border-ink/40 bg-paper-light shadow-[0_2px_8px_rgba(30,22,17,0.1)]"
        >
            <div className="relative border-b border-rule px-4 py-3 sm:px-6 sm:py-4">
                <div className="flex flex-wrap items-start justify-between gap-3 pr-0 sm:pr-24">
                    <div>
                        <h1 className="font-display text-2xl leading-none sm:text-4xl">Diário de campo</h1>
                        <p className="t-label mt-2 text-[0.58rem] sm:text-[0.62rem]">
                            {today} · {hasMessages ? `${messages.length} registros` : 'página em branco'}
                            <span className="hidden sm:inline"> · fontes Pokémon, TCG e Smogon</span>
                            <span className="sm:hidden"> · assistente beta</span>
                        </p>
                    </div>
                    <span className="mt-1 hidden sm:inline-flex">
                        <span className="stamp">assistente · beta</span>
                    </span>
                </div>
                <img
                    src="/brand/257-pixel.png"
                    alt=""
                    aria-hidden
                    className="sprite-pixel absolute -top-1 right-3 hidden h-16 w-16 rotate-3 object-contain sm:block sm:right-5 sm:h-20 sm:w-20"
                />
            </div>

            <div
                ref={logRef}
                role="log"
                aria-live="polite"
                aria-relevant="additions"
                aria-label="Mensagens da conversa"
                tabIndex={0}
                className="ruled relative min-h-0 flex-1 overflow-y-auto px-3 py-5 focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-blaziken sm:px-6"
            >
                <span
                    aria-hidden
                    className="pointer-events-none absolute inset-y-0 left-3 w-px bg-margin/35 sm:left-5"
                />

                {!hasMessages && !guestNotice ? (
                    <div className="relative pl-3 sm:pl-5">
                        <div className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_11rem] sm:items-start sm:gap-6">
                            <div className="min-w-0">
                                <div className="flex items-start justify-between gap-3">
                                    <p className="font-display text-3xl leading-[0.95] sm:text-5xl">Oi, treinador.</p>
                                    <figure className="specimen relative w-20 shrink-0 rotate-2 p-1 sm:hidden">
                                        <img
                                            src="/brand/255-artwork.png"
                                            alt="Torchic"
                                            className="mx-auto h-16 w-16 object-contain"
                                        />
                                        <figcaption className="t-label mt-0.5 text-[0.45rem]">Torchic</figcaption>
                                    </figure>
                                </div>
                                <p className="mt-3 max-w-xl text-sm leading-6 text-ink-soft sm:mt-4 sm:text-[0.95rem] sm:leading-7">
                                    {GREETING}
                                </p>

                                <p className="t-label mt-4 sm:mt-6">Sugestões de anotação</p>
                                <div className="mt-2 flex max-w-2xl flex-col items-start gap-2">
                                    {SUGGESTIONS.map((suggestion) => (
                                        <button
                                            key={suggestion}
                                            type="button"
                                            onClick={() => choose(suggestion)}
                                            className="border-b border-dashed border-ink/40 pb-0.5 text-left text-sm font-medium text-ink underline decoration-combusken decoration-1 underline-offset-4 hover:bg-torchic-soft/50"
                                        >
                                            {suggestion}
                                        </button>
                                    ))}
                                </div>

                                {!authenticated ? (
                                    <p className="note mt-4 max-w-lg sm:mt-6">
                                        Você pode escrever à vontade. Para enviar e guardar a conversa, entre ou crie
                                        uma conta.
                                    </p>
                                ) : null}
                            </div>

                            <figure className="specimen relative mx-auto hidden w-40 rotate-2 p-2 pb-1 sm:block">
                                <span aria-hidden className="tape -top-3 left-10" />
                                <img
                                    src="/brand/255-artwork.png"
                                    alt="Torchic"
                                    className="mx-auto h-28 w-28 object-contain"
                                />
                                <figcaption className="t-label mt-1 flex justify-between text-[0.55rem]">
                                    <span>Torchic</span>
                                    <span>#255</span>
                                </figcaption>
                            </figure>
                        </div>
                    </div>
                ) : null}

                {hasMessages ? (
                    <div className="relative space-y-6 pl-3 sm:pl-5">
                        {messages.map((message, index) => (
                            <ChatEntry
                                key={`${message.role}-${message.createdAt ?? index}-${index}`}
                                message={message}
                            />
                        ))}
                    </div>
                ) : null}

                {guestNotice ? (
                    <div className="chat-bubble relative mt-5 ml-3 max-w-2xl border border-ink/30 bg-torchic-soft/35 p-4 sm:ml-5">
                        <p className="t-label">Sua anotação está pronta</p>
                        <p className="mt-2 border-l-2 border-combusken pl-3 text-[0.95rem] leading-7 break-words [overflow-wrap:anywhere]">
                            “{guestNotice}”
                        </p>
                        <p className="mt-3 text-sm leading-6 text-ink-soft">
                            Entre ou crie uma conta para enviar ao Claudemon e guardar a resposta no histórico.
                        </p>
                        <div className="mt-4 flex flex-wrap gap-2">
                            <Link href="/login" className="btn btn-primary">
                                Entrar
                            </Link>
                            <Link href="/register" className="btn">
                                Criar conta
                            </Link>
                        </div>
                    </div>
                ) : null}

                {form.processing ? (
                    <div className="chat-bubble relative mt-5 flex items-start gap-3 pl-3 sm:pl-5">
                        <PokemonSprite
                            id={256}
                            name="combusken"
                            className="h-9 w-9"
                            imageClassName="sprite-bob h-8 w-8"
                            loading="eager"
                        />
                        <div>
                            <p className="t-label">Combusken · consultando o arquivo</p>
                            <p className="mt-1 flex items-center gap-1.5 text-sm text-ink-soft">
                                Procurando nos registros
                                <span className="flex gap-0.5" aria-hidden>
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-ink" />
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-combusken" />
                                    <span className="thinking-dot h-1 w-1 rounded-full bg-blaziken" />
                                </span>
                            </p>
                        </div>
                    </div>
                ) : null}

                {chatError ? (
                    <div
                        role="alert"
                        className="relative mt-5 ml-3 max-w-2xl border border-margin bg-margin/5 p-4 sm:ml-5"
                    >
                        <p className="t-label text-margin">Falha no registro</p>
                        <p className="mt-1 text-sm leading-6">{chatError}</p>
                        {lastMessage ? (
                            <button
                                type="button"
                                onClick={retry}
                                className="btn btn-quiet mt-2 min-h-0 px-0 py-1 text-sm"
                            >
                                Tentar de novo
                            </button>
                        ) : null}
                    </div>
                ) : null}
            </div>

            <div className="border-t-2 border-ink px-4 py-3 sm:px-6 sm:py-4">
                {hasMessages || guestNotice ? (
                    <div className="mb-3 flex flex-wrap gap-x-4 gap-y-1">
                        {SUGGESTIONS.map((suggestion) => (
                            <button
                                key={suggestion}
                                type="button"
                                onClick={() => choose(suggestion)}
                                className="shrink-0 border-b border-dashed border-ink/35 pb-0.5 text-xs text-ink-soft hover:text-ink"
                            >
                                {suggestion}
                            </button>
                        ))}
                    </div>
                ) : null}

                <form onSubmit={submit}>
                    <label htmlFor="chat-message" className="t-label block text-[0.62rem]">
                        Sua anotação
                    </label>
                    <div className="mt-1 flex items-center gap-2">
                        <input
                            id="chat-message"
                            ref={inputRef}
                            value={form.data.message}
                            onChange={(event) => form.setData('message', event.target.value)}
                            placeholder="Escreva aqui..."
                            maxLength={2000}
                            disabled={form.processing}
                            autoComplete="off"
                            className="min-w-0 flex-1 border-0 border-b-2 border-ink bg-transparent px-0 py-2 text-[0.95rem] text-ink placeholder:text-ink-faint focus:border-blaziken disabled:opacity-60"
                        />
                        {form.processing ? (
                            <button type="button" onClick={() => form.cancel()} className="btn shrink-0 px-3 text-xs">
                                Cancelar
                            </button>
                        ) : (
                            <button
                                type="submit"
                                className="btn btn-primary shrink-0 px-3 text-xs sm:px-4"
                                disabled={!form.data.message.trim()}
                            >
                                Registrar
                            </button>
                        )}
                    </div>
                    {form.errors.message ? <p className="mt-2 text-xs text-margin">{form.errors.message}</p> : null}
                    <p className="mt-2 text-[0.68rem] text-ink-faint">
                        Respostas podem conter erros.
                        <span className="hidden sm:inline"> Confirme dados importantes nas fontes citadas.</span>
                    </p>
                </form>
            </div>
        </section>
    );
}

function ChatEntry({ message }: { message: Message }) {
    const isAssistant = message.role === 'assistant';

    if (!isAssistant) {
        return (
            <article className="chat-bubble ml-auto max-w-[92%] border-r-2 border-combusken pr-3 text-right sm:max-w-[80%]">
                <p className="t-label text-[0.6rem]">Treinador</p>
                <MessageText text={message.content} />
            </article>
        );
    }

    return (
        <article className="chat-bubble flex items-start gap-3">
            <PokemonSprite id={257} name="blaziken" className="h-9 w-9" imageClassName="h-8 w-8" loading="eager" />
            <div className="min-w-0 max-w-[92%]">
                <p className="t-label text-[0.6rem]">Claudemon · assistente</p>
                <MessageText text={message.content} />
                {message.totalTokens ? (
                    <p className="mt-1 text-[0.6rem] text-ink-faint">{message.totalTokens} tokens</p>
                ) : null}
                {message.citations && message.citations.length > 0 ? (
                    <div className="mt-2 border-t border-rule pt-2 text-[0.72rem] text-ink-soft">
                        <p className="t-label text-[0.58rem]">Fontes consultadas</p>
                        <ul className="mt-1 space-y-0.5">
                            {message.citations.map((citation, index) =>
                                citation.url ? (
                                    <li
                                        key={`${citation.url}-${index}`}
                                        className="break-words [overflow-wrap:anywhere]"
                                    >
                                        <a href={citation.url} className="link">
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
        </article>
    );
}

function MessageText({ text }: { text: string }) {
    const parts = text.split(/(\*\*[^*]+\*\*)/g);

    return (
        <p className="mt-1 whitespace-pre-wrap text-[0.95rem] leading-7 break-words text-ink [overflow-wrap:anywhere]">
            {parts.map((part, index) =>
                part.startsWith('**') && part.endsWith('**') ? (
                    <strong key={index} className="font-semibold">
                        {part.slice(2, -2)}
                    </strong>
                ) : (
                    part
                ),
            )}
        </p>
    );
}
