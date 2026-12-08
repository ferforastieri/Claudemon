import { Link } from '@inertiajs/react';
import type { FormEvent, RefObject } from 'react';

import type { VisualDirection } from '../lib/direction';
import { useDirectionFrame } from './DirectionFrame';
import type { VisualChat, VisualMessage } from './DirectionSidebar';
import { useDirectChat } from './useDirectChat';

const SUGGESTIONS = [
    'Qual o preço do Charizard base set?',
    'Quais são os tipos do Gengar?',
    'Como montar um time em volta do Blaziken?',
];

const GREETING = 'Sou o Claudemon. Consulto a Pokédex, cartas, preços e o meta competitivo, sempre com a fonte.';

function MenuGlyph() {
    return (
        <svg viewBox="0 0 20 20" aria-hidden className="vd-menu-glyph">
            <path d="M3 5.5h14M3 10h14M3 14.5h14" fill="none" stroke="currentColor" strokeWidth="1.6" />
        </svg>
    );
}

function ArrowGlyph() {
    return (
        <svg viewBox="0 0 20 20" aria-hidden className="vd-arrow-glyph">
            <path d="M3 10h13M11 5l5 5-5 5" fill="none" stroke="currentColor" strokeWidth="1.5" />
        </svg>
    );
}

function MessageText({ text }: { text: string }) {
    const parts = text.split(/(\*\*[^*]+\*\*)/g);

    return (
        <p className="vd-message-text">
            {parts.map((part, index) =>
                part.startsWith('**') && part.endsWith('**') ? <strong key={index}>{part.slice(2, -2)}</strong> : part,
            )}
        </p>
    );
}

function Citations({ citations, direction }: { citations: VisualMessage['citations']; direction: VisualDirection }) {
    if (!citations || citations.length === 0) {
        return null;
    }

    return (
        <div className={`vd-citations vd-citations-${direction}`}>
            <p className="vd-citations-label">Fontes</p>
            <ul>
                {citations.map((citation, index) => (
                    <li key={`${citation.label}-${index}`}>
                        <span className="vd-citation-index" aria-hidden>
                            {String(index + 1).padStart(2, '0')}
                        </span>
                        {citation.url ? <a href={citation.url}>{citation.label}</a> : <span>{citation.label}</span>}
                        <span className="vd-citation-source">
                            {citation.source}
                            {citation.retrievedAt ? ` · ${citation.retrievedAt}` : ''}
                        </span>
                    </li>
                ))}
            </ul>
        </div>
    );
}

function AssistantRow({
    message,
    direction,
    isLast,
}: {
    message: VisualMessage;
    direction: VisualDirection;
    isLast: boolean;
}) {
    const prefix = direction === 'a' ? 'va' : direction === 'b' ? 'vb' : 'vc';

    return (
        <article className={`${prefix}-msg ${prefix}-msg-assistant vd-msg`}>
            <span className="vd-avatar" aria-hidden>
                <img src="/brand/257-pixel.png" alt="" />
            </span>
            <div className={`${prefix}-msg-body`}>
                <p className={`${prefix}-msg-meta`}>
                    <span>Claudemon</span>
                    <span className="vd-msg-role">assistente</span>
                    {message.totalTokens ? <span>{message.totalTokens} tokens</span> : null}
                </p>
                <MessageText text={message.content} />
                <Citations citations={message.citations} direction={direction} />
                {isLast ? (
                    <p className={`${prefix}-msg-foot`}>Respostas podem conter erros. Confira nas fontes.</p>
                ) : null}
            </div>
        </article>
    );
}

function UserRow({ message, direction }: { message: VisualMessage; direction: VisualDirection }) {
    const prefix = direction === 'a' ? 'va' : direction === 'b' ? 'vb' : 'vc';

    return (
        <article className={`${prefix}-msg ${prefix}-msg-user vd-msg`}>
            <div className={`${prefix}-msg-body`}>
                <p className={`${prefix}-msg-meta`}>
                    <span>Você</span>
                </p>
                <MessageText text={message.content} />
            </div>
        </article>
    );
}

function Typing({ direction }: { direction: VisualDirection }) {
    return (
        <div className={`vd-typing vd-typing-${direction}`} role="status">
            <img src="/brand/256-pixel.png" alt="" aria-hidden />
            <div>
                <p className="vd-typing-label">
                    {direction === 'b' ? 'Processando' : 'Consultando as fontes'}
                    <span className="vd-dots" aria-hidden>
                        <span />
                        <span />
                        <span />
                    </span>
                </p>
                <p className="vd-typing-sub">
                    {direction === 'a'
                        ? 'Combusken está virando as fichas.'
                        : direction === 'b'
                          ? 'Buscando registros no aparelho.'
                          : 'Pokédex, cartas e competitivo.'}
                </p>
            </div>
        </div>
    );
}

function GuestInvite({ direction, notice }: { direction: VisualDirection; notice: string }) {
    return (
        <div className={`vd-guest vd-guest-${direction}`}>
            <p className="vd-guest-label">
                {direction === 'a'
                    ? 'Anotação guardada'
                    : direction === 'b'
                      ? 'Rascunho salvo'
                      : 'Sua mensagem está guardada'}
            </p>
            <p className="vd-guest-text">“{notice}”</p>
            <p className="vd-guest-help">
                Entre ou crie uma conta para enviar ao Claudemon e guardar a resposta no histórico.
            </p>
            <div className="vd-guest-actions">
                <Link href="/login" className="vd-btn vd-btn-primary">
                    Entrar
                </Link>
                <Link href="/register" className="vd-btn">
                    Criar conta
                </Link>
            </div>
        </div>
    );
}

function EmptyState({
    direction,
    authenticated,
    choose,
}: {
    direction: VisualDirection;
    authenticated: boolean;
    choose: (text: string) => void;
}) {
    const body = (
        <>
            <h2 className="vd-empty-title">Como posso ajudar?</h2>
            <p className="vd-empty-lede">{GREETING}</p>
            <div className={`vd-suggestions vd-suggestions-${direction}`}>
                {SUGGESTIONS.map((suggestion) => (
                    <button key={suggestion} type="button" className="vd-suggestion" onClick={() => choose(suggestion)}>
                        <span>{suggestion}</span>
                        <ArrowGlyph />
                    </button>
                ))}
            </div>
            {!authenticated ? (
                <p className="vd-empty-help">
                    Você pode escrever à vontade. Para enviar e guardar a conversa, entre ou crie uma conta.
                </p>
            ) : null}
        </>
    );

    if (direction === 'a') {
        return (
            <div className="va-empty">
                <div className="va-empty-copy">{body}</div>
                <figure className="va-mascot">
                    <span className="va-mascot-tab" aria-hidden>
                        FICHA 255
                    </span>
                    <img src="/brand/255-artwork.png" alt="Torchic, o Pokémon inicial do assistente" />
                    <figcaption>
                        <span>Torchic</span>
                        <span>nº 255</span>
                    </figcaption>
                </figure>
            </div>
        );
    }

    if (direction === 'b') {
        return (
            <div className="vb-empty">
                <div className="vb-empty-copy">{body}</div>
                <figure className="vb-mascot">
                    <div className="vb-mascot-screen">
                        <img src="/brand/255-pixel.png" alt="Torchic em pixel art" />
                    </div>
                    <figcaption>
                        <span>No.255</span>
                        <span>TORCHIC</span>
                    </figcaption>
                </figure>
            </div>
        );
    }

    return (
        <div className="vc-empty">
            <div className="vc-empty-copy">{body}</div>
            <figure className="vc-mascot">
                <img src="/brand/255-artwork.png" alt="Torchic" />
                <figcaption>Torchic · nº 255</figcaption>
            </figure>
        </div>
    );
}

function ChatHeader({
    direction,
    count,
    openSidebar,
}: {
    direction: VisualDirection;
    count: number;
    openSidebar: () => void;
}) {
    const date = new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: 'long' }).format(new Date());

    if (direction === 'a') {
        return (
            <header className="va-chat-head">
                <button
                    type="button"
                    className="vd-menu-btn"
                    onClick={openSidebar}
                    aria-controls="vd-sidebar"
                    aria-label="Abrir índice"
                >
                    <MenuGlyph />
                </button>
                <div className="va-chat-title">
                    <h1>Assistente Claudemon</h1>
                    <p className="va-kicker">arquivo · conversa</p>
                </div>
                <div className="va-chat-meta">
                    <span>{date}</span>
                    <span>{count.toString().padStart(2, '0')} registros</span>
                </div>
            </header>
        );
    }

    if (direction === 'b') {
        return (
            <header className="vb-chat-head">
                <button
                    type="button"
                    className="vd-menu-btn vb-menu-btn"
                    onClick={openSidebar}
                    aria-controls="vd-sidebar"
                    aria-label="Abrir menu"
                >
                    <MenuGlyph />
                </button>
                <div className="vb-chat-title">
                    <h1>Assistente</h1>
                    <p className="vb-pixel vb-chat-kicker">conversa ativa</p>
                </div>
                <div className="vb-chat-meta">
                    <span className="vb-led vb-led-small" aria-hidden />
                    <span className="vb-pixel">online · {count.toString().padStart(2, '0')} msg</span>
                </div>
            </header>
        );
    }

    return (
        <header className="vc-chat-head">
            <button
                type="button"
                className="vd-menu-btn vc-menu-btn"
                onClick={openSidebar}
                aria-controls="vd-sidebar"
                aria-label="Abrir menu"
            >
                <MenuGlyph />
            </button>
            <div className="vc-chat-title">
                <p className="vc-chat-status">
                    <span className="vc-status-dot" aria-hidden />
                    Assistente
                </p>
                <p className="vc-chat-sub">Pokédex, cartas, notícias e competitivo · com fontes</p>
            </div>
            <p className="vc-chat-count">{count.toString().padStart(2, '0')} mensagens</p>
        </header>
    );
}

function Composer({
    direction,
    form,
    submit,
    inputRef,
    hasMessages,
    choose,
}: {
    direction: VisualDirection;
    form: ReturnType<typeof useDirectChat>['form'];
    submit: (event: FormEvent) => void;
    inputRef: RefObject<HTMLInputElement | null>;
    hasMessages: boolean;
    choose: (text: string) => void;
}) {
    const error = form.errors.message;

    if (direction === 'a') {
        return (
            <div className="va-composer">
                {hasMessages ? (
                    <div className="va-composer-suggestions">
                        {SUGGESTIONS.map((suggestion) => (
                            <button key={suggestion} type="button" onClick={() => choose(suggestion)}>
                                {suggestion}
                            </button>
                        ))}
                    </div>
                ) : null}
                <form onSubmit={submit}>
                    <label htmlFor="vd-chat-input" className="va-kicker">
                        sua anotação
                    </label>
                    <div className="va-composer-row">
                        <input
                            id="vd-chat-input"
                            ref={inputRef}
                            value={form.data.message}
                            onChange={(event) => form.setData('message', event.target.value)}
                            placeholder="Escreva sua pergunta…"
                            maxLength={2000}
                            disabled={form.processing}
                            autoComplete="off"
                        />
                        {form.processing ? (
                            <button type="button" className="vd-btn" onClick={() => form.cancel()}>
                                Cancelar
                            </button>
                        ) : (
                            <button
                                type="submit"
                                className="vd-btn vd-btn-primary"
                                disabled={!form.data.message.trim()}
                            >
                                Registrar
                            </button>
                        )}
                    </div>
                    {error ? <p className="vd-error">{error}</p> : null}
                    <p className="va-composer-help">Respostas podem conter erros. Confirme nas fontes citadas.</p>
                </form>
            </div>
        );
    }

    if (direction === 'b') {
        return (
            <div className="vb-composer">
                {hasMessages ? (
                    <div className="vb-composer-suggestions">
                        {SUGGESTIONS.map((suggestion) => (
                            <button key={suggestion} type="button" onClick={() => choose(suggestion)}>
                                <span aria-hidden>▸</span> {suggestion}
                            </button>
                        ))}
                    </div>
                ) : null}
                <form onSubmit={submit}>
                    <label htmlFor="vd-chat-input" className="vb-pixel vb-composer-label">
                        mensagem
                    </label>
                    <div className="vb-composer-row">
                        <input
                            id="vd-chat-input"
                            ref={inputRef}
                            value={form.data.message}
                            onChange={(event) => form.setData('message', event.target.value)}
                            placeholder="Digite sua pergunta…"
                            maxLength={2000}
                            disabled={form.processing}
                            autoComplete="off"
                        />
                        {form.processing ? (
                            <button type="button" className="vb-btn" onClick={() => form.cancel()}>
                                Cancelar
                            </button>
                        ) : (
                            <button
                                type="submit"
                                className="vb-btn vb-btn-primary"
                                disabled={!form.data.message.trim()}
                            >
                                Enviar
                            </button>
                        )}
                    </div>
                    {error ? <p className="vb-error">{error}</p> : null}
                    <p className="vb-composer-help">Respostas podem conter erros. Confirme nas fontes.</p>
                </form>
            </div>
        );
    }

    return (
        <div className="vc-composer">
            {hasMessages ? (
                <div className="vc-composer-suggestions">
                    {SUGGESTIONS.map((suggestion) => (
                        <button key={suggestion} type="button" onClick={() => choose(suggestion)}>
                            {suggestion}
                        </button>
                    ))}
                </div>
            ) : null}
            <form onSubmit={submit}>
                <label htmlFor="vd-chat-input" className="sr-only">
                    Sua mensagem
                </label>
                <div className="vc-composer-row">
                    <input
                        id="vd-chat-input"
                        ref={inputRef}
                        value={form.data.message}
                        onChange={(event) => form.setData('message', event.target.value)}
                        placeholder="Pergunte sobre Pokémon…"
                        maxLength={2000}
                        disabled={form.processing}
                        autoComplete="off"
                    />
                    {form.processing ? (
                        <button type="button" className="vc-send vc-cancel" onClick={() => form.cancel()}>
                            Cancelar
                        </button>
                    ) : (
                        <button
                            type="submit"
                            className="vc-send"
                            disabled={!form.data.message.trim()}
                            aria-label="Enviar mensagem"
                        >
                            <ArrowGlyph />
                        </button>
                    )}
                </div>
                {error ? <p className="vd-error">{error}</p> : null}
                <p className="vc-composer-help">
                    O Claudemon cita as fontes. Confira dados importantes antes de decidir.
                </p>
            </form>
        </div>
    );
}

export default function DirectionChat({
    direction,
    chat,
    authenticated,
}: {
    direction: VisualDirection;
    chat: VisualChat | null;
    authenticated: boolean;
}) {
    const { openSidebar } = useDirectionFrame();
    const { chatError, form, guestNotice, hasMessages, inputRef, logRef, messages, submit, retry, choose } =
        useDirectChat(chat, authenticated, direction);

    const chatClass = direction === 'a' ? 'va-chat' : direction === 'b' ? 'vb-chat' : 'vc-chat';
    const threadClass = direction === 'a' ? 'va-thread' : direction === 'b' ? 'vb-thread' : 'vc-thread';
    const listClass = direction === 'a' ? 'va-thread-list' : direction === 'b' ? 'vb-thread-list' : 'vc-thread-list';

    return (
        <div className={`vd-chat ${chatClass}`}>
            <ChatHeader direction={direction} count={messages.length} openSidebar={openSidebar} />

            <div
                ref={logRef}
                role="log"
                aria-live="polite"
                aria-relevant="additions"
                aria-label="Mensagens da conversa"
                tabIndex={0}
                className={`vd-thread ${threadClass}`}
            >
                {!hasMessages && !guestNotice ? (
                    <EmptyState direction={direction} authenticated={authenticated} choose={choose} />
                ) : null}

                {hasMessages ? (
                    <div className={listClass}>
                        {messages.map((message, index) =>
                            message.role === 'assistant' ? (
                                <AssistantRow
                                    key={`${message.role}-${message.createdAt ?? index}-${index}`}
                                    message={message}
                                    direction={direction}
                                    isLast={index === messages.length - 1}
                                />
                            ) : (
                                <UserRow
                                    key={`${message.role}-${message.createdAt ?? index}-${index}`}
                                    message={message}
                                    direction={direction}
                                />
                            ),
                        )}
                    </div>
                ) : null}

                {guestNotice ? <GuestInvite direction={direction} notice={guestNotice} /> : null}

                {form.processing ? <Typing direction={direction} /> : null}

                {chatError ? (
                    <div className={`vd-chat-error vd-chat-error-${direction}`} role="alert">
                        <p className="vd-chat-error-label">Falha na consulta</p>
                        <p>{chatError}</p>
                        <button type="button" className="vd-btn" onClick={retry}>
                            Tentar de novo
                        </button>
                    </div>
                ) : null}
            </div>

            <Composer
                direction={direction}
                form={form}
                submit={submit}
                inputRef={inputRef}
                hasMessages={hasMessages}
                choose={choose}
            />
        </div>
    );
}
