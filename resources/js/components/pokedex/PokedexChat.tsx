import { Link } from '@inertiajs/react';
import type { FormEvent, RefObject } from 'react';

import { usePokedexLayout } from './PokedexLayout';
import { ChevronIcon, MenuIcon } from './PokedexIcons';
import type { ChatData, ChatMessage } from './types';
import { useDirectChat } from './useDirectChat';

const SUGGESTIONS = [
    'Qual o preço do Charizard base set?',
    'Quais são os tipos do Gengar?',
    'Como montar um time em volta do Blaziken?',
];

const GREETING =
    'Saudações! Sou o Claudemon, seu guia Pokémon. Consulto a Pokédex, cartas, preços e o meta competitivo, sempre com a fonte.';

function MessageText({ text }: { text: string }) {
    const parts = text.split(/(\*\*[^*]+\*\*)/g);

    return (
        <p className="dex-message-text">
            {parts.map((part, index) =>
                part.startsWith('**') && part.endsWith('**') ? <strong key={index}>{part.slice(2, -2)}</strong> : part,
            )}
        </p>
    );
}

function Citations({ citations }: { citations: ChatMessage['citations'] }) {
    if (!citations || citations.length === 0) {
        return null;
    }

    return (
        <aside className="dex-citations" aria-label="Fontes da resposta">
            <p className="dex-citations-title">MAIS INFORMAÇÕES</p>
            <ol>
                {citations.map((citation, index) => (
                    <li key={`${citation.label}-${index}`}>
                        <span className="dex-citation-no" aria-hidden>
                            {String(index + 1).padStart(2, '0')}
                        </span>
                        <span className="dex-citation-body">
                            {citation.url ? (
                                <a href={citation.url} target="_blank" rel="noreferrer">
                                    {citation.label}
                                </a>
                            ) : (
                                <span>{citation.label}</span>
                            )}
                            <span className="dex-citation-source">
                                {citation.source}
                                {citation.retrievedAt ? ` · ${citation.retrievedAt}` : ''}
                            </span>
                        </span>
                    </li>
                ))}
            </ol>
        </aside>
    );
}

function AssistantRow({ message, isLast }: { message: ChatMessage; isLast: boolean }) {
    return (
        <article className="dex-msg dex-msg-assistant">
            <span className="dex-portrait" aria-hidden>
                <img src="/brand/257-pixel.png" alt="" width="96" height="96" />
            </span>
            <div className="dex-msg-body">
                <p className="dex-nameplate">
                    <span>CLAUDEMON</span>
                    <span className="dex-nameplate-sub">ASSISTENTE</span>
                </p>
                <div className="dex-dialogue">
                    <MessageText text={message.content} />
                    <Citations citations={message.citations} />
                    {isLast ? (
                        <p className="dex-dialogue-foot">Respostas podem conter erros. Confira nas fontes.</p>
                    ) : null}
                </div>
            </div>
        </article>
    );
}

function UserRow({ message }: { message: ChatMessage }) {
    return (
        <article className="dex-msg dex-msg-user">
            <div className="dex-msg-body">
                <p className="dex-nameplate dex-nameplate-user">
                    <span>VOCÊ</span>
                </p>
                <div className="dex-dialogue dex-dialogue-user">
                    <MessageText text={message.content} />
                </div>
            </div>
        </article>
    );
}

function Typing() {
    return (
        <div className="dex-typing">
            <span className="dex-portrait dex-portrait-small" aria-hidden>
                <img src="/brand/256-pixel.png" alt="" width="96" height="96" />
            </span>
            <div>
                <p className="dex-typing-title">
                    CLAUDEMON ESTÁ CONSULTANDO
                    <span className="dex-typing-dots" aria-hidden>
                        <span />
                        <span />
                        <span />
                    </span>
                </p>
                <p className="dex-typing-sub">Pokédex, cartas, preços e meta competitivo.</p>
            </div>
        </div>
    );
}

function GuestInvite({ notice }: { notice: string }) {
    return (
        <div className="dex-guest">
            <div className="dex-guest-head">
                <span className="dex-portrait dex-portrait-small" aria-hidden>
                    <img src="/brand/255-pixel.png" alt="" width="96" height="96" />
                </span>
                <div>
                    <p className="dex-guest-label">RASCUNHO SALVO</p>
                    <p className="dex-guest-title">Sua mensagem está guardada.</p>
                </div>
            </div>
            <p className="dex-guest-quote">“{notice}”</p>
            <p className="dex-guest-help">
                Entre ou crie uma conta para enviar ao Claudemon e guardar a resposta no histórico.
            </p>
            <div className="dex-guest-actions">
                <Link href={'/login'} className="dex-menu-option">
                    <span className="dex-option-cursor" aria-hidden>
                        <ChevronIcon />
                    </span>
                    ENTRAR
                </Link>
                <Link href={'/register'} className="dex-menu-option">
                    <span className="dex-option-cursor" aria-hidden>
                        <ChevronIcon />
                    </span>
                    CRIAR CONTA
                </Link>
            </div>
        </div>
    );
}

function EmptyState({ authenticated, choose }: { authenticated: boolean; choose: (text: string) => void }) {
    return (
        <div className="dex-empty">
            <div className="dex-empty-main">
                <div className="dex-empty-dialogue">
                    <span className="dex-portrait" aria-hidden>
                        <img src="/brand/255-pixel.png" alt="" width="96" height="96" />
                    </span>
                    <div className="dex-empty-copy">
                        <p className="dex-empty-speaker">CLAUDEMON</p>
                        <h2>Como posso ajudar?</h2>
                        <p>{GREETING}</p>
                    </div>
                </div>

                <div className="dex-suggestion-box">
                    <p className="dex-suggestion-title">PERGUNTAS</p>
                    {SUGGESTIONS.map((suggestion) => (
                        <button
                            key={suggestion}
                            type="button"
                            className="dex-menu-option"
                            onClick={() => choose(suggestion)}
                        >
                            <span className="dex-option-cursor" aria-hidden>
                                <ChevronIcon />
                            </span>
                            <span>{suggestion}</span>
                        </button>
                    ))}
                </div>

                {!authenticated ? (
                    <p className="dex-empty-help">
                        Você pode escrever à vontade. Para enviar e guardar a conversa, entre ou crie uma conta.
                    </p>
                ) : null}
            </div>

            <figure className="dex-specimen">
                <figcaption className="dex-specimen-head">FICHA Nº 255</figcaption>
                <img src="/brand/255-pixel.png" alt="Torchic, o Pokémon inicial do Claudemon" width="96" height="96" />
                <div className="dex-specimen-name">TORCHIC</div>
                <div className="dex-specimen-meta">
                    <span className="dex-type dex-type-fire">FOGO</span>
                    <span className="dex-specimen-no">Nº 255</span>
                </div>
            </figure>
        </div>
    );
}

function ChatHeader({ count }: { count: number }) {
    const { openSidebar, menuExpanded } = usePokedexLayout();

    return (
        <header className="dex-chat-head">
            <button
                type="button"
                className="dex-header-menu"
                onClick={openSidebar}
                aria-controls="dex-menu"
                aria-expanded={menuExpanded}
                aria-label="Abrir menu"
            >
                <MenuIcon />
                <span>MENU</span>
            </button>

            <div className="dex-chat-title">
                <h1 className="dex-title-plaque">CLAUDEMON</h1>
                <p className="dex-chat-kicker">ASSISTENTE POKéMON · CONVERSA</p>
            </div>

            <div className="dex-chat-meta">
                <span className="dex-led" aria-hidden />
                <span>CONVERSA ATIVA</span>
                <span className="dex-chat-count">{count.toString().padStart(2, '0')} MSG</span>
            </div>
        </header>
    );
}

function Composer({
    form,
    submit,
    inputRef,
    hasMessages,
    choose,
}: {
    form: ReturnType<typeof useDirectChat>['form'];
    submit: (event: FormEvent) => void;
    inputRef: RefObject<HTMLInputElement | null>;
    hasMessages: boolean;
    choose: (text: string) => void;
}) {
    const error = form.errors.message;

    return (
        <div className="dex-composer">
            {hasMessages ? (
                <div className="dex-quick-questions" aria-label="Perguntas sugeridas">
                    {SUGGESTIONS.map((suggestion) => (
                        <button key={suggestion} type="button" onClick={() => choose(suggestion)}>
                            <ChevronIcon className="dex-quick-cursor" />
                            {suggestion}
                        </button>
                    ))}
                </div>
            ) : null}

            <form onSubmit={submit}>
                <label htmlFor="dex-chat-input" className="dex-composer-label">
                    MENSAGEM
                </label>
                <div className={`dex-composer-box ${form.processing ? 'is-busy' : ''}`}>
                    <input
                        id="dex-chat-input"
                        ref={inputRef}
                        value={form.data.message}
                        onChange={(event) => form.setData('message', event.target.value)}
                        placeholder="Digite sua pergunta…"
                        maxLength={2000}
                        disabled={form.processing}
                        autoComplete="off"
                    />
                    <span className="dex-composer-caret" aria-hidden />
                    {form.processing ? (
                        <button type="button" className="dex-submit dex-submit-cancel" onClick={() => form.cancel()}>
                            <span className="dex-button-face dex-button-b">B</span>
                            <span>CANCELAR</span>
                        </button>
                    ) : (
                        <button
                            type="submit"
                            className="dex-submit"
                            disabled={!form.data.message.trim()}
                            aria-label="Enviar mensagem"
                        >
                            <span className="dex-button-face dex-button-a">A</span>
                            <span>ENVIAR</span>
                        </button>
                    )}
                </div>
                {error ? <p className="dex-error">{error}</p> : null}
                <p className="dex-composer-help">ENTER ENVIA · RESPOSTAS PODEM CONTER ERROS.</p>
            </form>
        </div>
    );
}

export default function PokedexChat({ chat, authenticated }: { chat: ChatData | null; authenticated: boolean }) {
    const { chatError, form, guestNotice, hasMessages, inputRef, logRef, messages, submit, retry, choose } =
        useDirectChat(chat, authenticated);

    return (
        <div className="dex-chat">
            <ChatHeader count={messages.length} />

            <div
                ref={logRef}
                className="dex-thread"
                role="log"
                aria-live="polite"
                aria-relevant="additions"
                aria-label="Mensagens da conversa"
                tabIndex={0}
            >
                <div className="dex-thread-inner">
                    {!hasMessages && !guestNotice ? <EmptyState authenticated={authenticated} choose={choose} /> : null}

                    {hasMessages ? (
                        <div className="dex-thread-list">
                            {messages.map((message, index) =>
                                message.role === 'assistant' ? (
                                    <AssistantRow
                                        key={`${message.role}-${message.createdAt ?? index}-${index}`}
                                        message={message}
                                        isLast={index === messages.length - 1}
                                    />
                                ) : (
                                    <UserRow
                                        key={`${message.role}-${message.createdAt ?? index}-${index}`}
                                        message={message}
                                    />
                                ),
                            )}
                        </div>
                    ) : null}

                    {guestNotice ? <GuestInvite notice={guestNotice} /> : null}

                    {form.processing ? <Typing /> : null}

                    {chatError ? (
                        <div className="dex-chat-error" role="alert">
                            <p className="dex-chat-error-title">FALHA NA CONSULTA</p>
                            <p>{chatError}</p>
                            <button type="button" className="dex-menu-option" onClick={retry}>
                                <span className="dex-option-cursor" aria-hidden>
                                    <ChevronIcon />
                                </span>
                                TENTAR DE NOVO
                            </button>
                        </div>
                    ) : null}
                </div>
            </div>

            <Composer form={form} submit={submit} inputRef={inputRef} hasMessages={hasMessages} choose={choose} />
        </div>
    );
}
