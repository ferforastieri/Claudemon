import { Link } from '@inertiajs/react';
import type { FormEvent, RefObject } from 'react';

import { withB3Direction } from '../../lib/direction';
import { useB3Frame } from './B3Frame';
import { ChevronIcon, MenuIcon } from './B3Icons';
import type { VisualChat, VisualMessage } from '../DirectionSidebar';
import { useDirectChat } from '../useDirectChat';

const SUGGESTIONS = [
    'Qual o preço do Charizard base set?',
    'Quais são os tipos do Gengar?',
    'Como montar um time em volta do Blaziken?',
];

const GREETING =
    'Saudações! Sou o Claudemon, seu guia de campo. Consulto a Pokédex, cartas, preços e o meta competitivo, sempre com a fonte.';

function MessageText({ text }: { text: string }) {
    const parts = text.split(/(\*\*[^*]+\*\*)/g);

    return (
        <p className="b3-message-text">
            {parts.map((part, index) =>
                part.startsWith('**') && part.endsWith('**') ? <strong key={index}>{part.slice(2, -2)}</strong> : part,
            )}
        </p>
    );
}

function Citations({ citations }: { citations: VisualMessage['citations'] }) {
    if (!citations || citations.length === 0) {
        return null;
    }

    return (
        <aside className="b3-citations" aria-label="Fontes da resposta">
            <p className="b3-citations-title">MAIS INFORMAÇÕES</p>
            <ol>
                {citations.map((citation, index) => (
                    <li key={`${citation.label}-${index}`}>
                        <span className="b3-citation-no" aria-hidden>
                            {String(index + 1).padStart(2, '0')}
                        </span>
                        <span className="b3-citation-body">
                            {citation.url ? (
                                <a href={citation.url} target="_blank" rel="noreferrer">
                                    {citation.label}
                                </a>
                            ) : (
                                <span>{citation.label}</span>
                            )}
                            <span className="b3-citation-source">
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

function AssistantRow({ message, isLast }: { message: VisualMessage; isLast: boolean }) {
    return (
        <article className="b3-msg b3-msg-assistant">
            <span className="b3-portrait" aria-hidden>
                <img src="/brand/257-pixel.png" alt="" width="96" height="96" />
            </span>
            <div className="b3-msg-body">
                <p className="b3-nameplate">
                    <span>CLAUDEMON</span>
                    <span className="b3-nameplate-sub">ASSISTENTE</span>
                </p>
                <div className="b3-dialogue">
                    <MessageText text={message.content} />
                    <Citations citations={message.citations} />
                    {isLast ? (
                        <p className="b3-dialogue-foot">Respostas podem conter erros. Confira nas fontes.</p>
                    ) : null}
                </div>
            </div>
        </article>
    );
}

function UserRow({ message }: { message: VisualMessage }) {
    return (
        <article className="b3-msg b3-msg-user">
            <div className="b3-msg-body">
                <p className="b3-nameplate b3-nameplate-user">
                    <span>VOCÊ</span>
                </p>
                <div className="b3-dialogue b3-dialogue-user">
                    <MessageText text={message.content} />
                </div>
            </div>
        </article>
    );
}

function Typing() {
    return (
        <div className="b3-typing">
            <span className="b3-portrait b3-portrait-small" aria-hidden>
                <img src="/brand/256-pixel.png" alt="" width="96" height="96" />
            </span>
            <div>
                <p className="b3-typing-title">
                    CLAUDEMON ESTÁ CONSULTANDO
                    <span className="b3-typing-dots" aria-hidden>
                        <span />
                        <span />
                        <span />
                    </span>
                </p>
                <p className="b3-typing-sub">Pokédex, cartas, preços e meta competitivo.</p>
            </div>
        </div>
    );
}

function GuestInvite({ notice }: { notice: string }) {
    const { variation } = useB3Frame();

    return (
        <div className="b3-guest">
            <div className="b3-guest-head">
                <span className="b3-portrait b3-portrait-small" aria-hidden>
                    <img src="/brand/255-pixel.png" alt="" width="96" height="96" />
                </span>
                <div>
                    <p className="b3-guest-label">RASCUNHO SALVO</p>
                    <p className="b3-guest-title">Sua mensagem está guardada.</p>
                </div>
            </div>
            <p className="b3-guest-quote">“{notice}”</p>
            <p className="b3-guest-help">
                Entre ou crie uma conta para enviar ao Claudemon e guardar a resposta no histórico.
            </p>
            <div className="b3-guest-actions">
                <Link href={withB3Direction('/login', variation)} className="b3-menu-option">
                    <span className="b3-option-cursor" aria-hidden>
                        <ChevronIcon />
                    </span>
                    ENTRAR
                </Link>
                <Link href={withB3Direction('/register', variation)} className="b3-menu-option">
                    <span className="b3-option-cursor" aria-hidden>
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
        <div className="b3-empty">
            <div className="b3-empty-main">
                <div className="b3-empty-dialogue">
                    <span className="b3-portrait" aria-hidden>
                        <img src="/brand/255-pixel.png" alt="" width="96" height="96" />
                    </span>
                    <div className="b3-empty-copy">
                        <p className="b3-empty-speaker">CLAUDEMON</p>
                        <h2>Como posso ajudar?</h2>
                        <p>{GREETING}</p>
                    </div>
                </div>

                <div className="b3-suggestion-box">
                    <p className="b3-suggestion-title">PERGUNTAS</p>
                    {SUGGESTIONS.map((suggestion) => (
                        <button
                            key={suggestion}
                            type="button"
                            className="b3-menu-option"
                            onClick={() => choose(suggestion)}
                        >
                            <span className="b3-option-cursor" aria-hidden>
                                <ChevronIcon />
                            </span>
                            <span>{suggestion}</span>
                        </button>
                    ))}
                </div>

                {!authenticated ? (
                    <p className="b3-empty-help">
                        Você pode escrever à vontade. Para enviar e guardar a conversa, entre ou crie uma conta.
                    </p>
                ) : null}
            </div>

            <figure className="b3-specimen">
                <figcaption className="b3-specimen-head">FICHA Nº 255</figcaption>
                <img src="/brand/255-pixel.png" alt="Torchic, o Pokémon inicial do Claudemon" width="96" height="96" />
                <div className="b3-specimen-name">TORCHIC</div>
                <div className="b3-specimen-meta">
                    <span className="b3-type b3-type-fire">FOGO</span>
                    <span className="b3-specimen-no">Nº 255</span>
                </div>
            </figure>
        </div>
    );
}

function ChatHeader({ count }: { count: number }) {
    const { openSidebar } = useB3Frame();

    return (
        <header className="b3-chat-head">
            <button
                type="button"
                className="b3-header-menu"
                onClick={openSidebar}
                aria-controls="b3-menu"
                aria-label="Abrir menu"
            >
                <MenuIcon />
                <span>MENU</span>
            </button>

            <div className="b3-chat-title">
                <h1 className="b3-title-plaque">CLAUDEMON</h1>
                <p className="b3-chat-kicker">ASSISTENTE POKéMON · CONVERSA</p>
            </div>

            <div className="b3-chat-meta">
                <span className="b3-led" aria-hidden />
                <span>CONVERSA ATIVA</span>
                <span className="b3-chat-count">{count.toString().padStart(2, '0')} MSG</span>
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
        <div className="b3-composer">
            {hasMessages ? (
                <div className="b3-quick-questions" aria-label="Perguntas sugeridas">
                    {SUGGESTIONS.map((suggestion) => (
                        <button key={suggestion} type="button" onClick={() => choose(suggestion)}>
                            <ChevronIcon className="b3-quick-cursor" />
                            {suggestion}
                        </button>
                    ))}
                </div>
            ) : null}

            <form onSubmit={submit}>
                <label htmlFor="b3-chat-input" className="b3-composer-label">
                    MENSAGEM
                </label>
                <div className={`b3-composer-box ${form.processing ? 'is-busy' : ''}`}>
                    <input
                        id="b3-chat-input"
                        ref={inputRef}
                        value={form.data.message}
                        onChange={(event) => form.setData('message', event.target.value)}
                        placeholder="Digite sua pergunta…"
                        maxLength={2000}
                        disabled={form.processing}
                        autoComplete="off"
                    />
                    <span className="b3-composer-caret" aria-hidden />
                    {form.processing ? (
                        <button type="button" className="b3-submit b3-submit-cancel" onClick={() => form.cancel()}>
                            <span className="b3-button-face b3-button-b">B</span>
                            <span>CANCELAR</span>
                        </button>
                    ) : (
                        <button
                            type="submit"
                            className="b3-submit"
                            disabled={!form.data.message.trim()}
                            aria-label="Enviar mensagem"
                        >
                            <span className="b3-button-face b3-button-a">A</span>
                            <span>ENVIAR</span>
                        </button>
                    )}
                </div>
                {error ? <p className="b3-error">{error}</p> : null}
                <p className="b3-composer-help">ENTER ENVIA · RESPOSTAS PODEM CONTER ERROS.</p>
            </form>
        </div>
    );
}

export default function B3Chat({ chat, authenticated }: { chat: VisualChat | null; authenticated: boolean }) {
    const { chatError, form, guestNotice, hasMessages, inputRef, logRef, messages, submit, retry, choose } =
        useDirectChat(chat, authenticated, 'b3');

    return (
        <div className="b3-chat">
            <ChatHeader count={messages.length} />

            <div
                ref={logRef}
                className="b3-thread"
                role="log"
                aria-live="polite"
                aria-relevant="additions"
                aria-label="Mensagens da conversa"
                tabIndex={0}
            >
                <div className="b3-thread-inner">
                    {!hasMessages && !guestNotice ? <EmptyState authenticated={authenticated} choose={choose} /> : null}

                    {hasMessages ? (
                        <div className="b3-thread-list">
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
                        <div className="b3-chat-error" role="alert">
                            <p className="b3-chat-error-title">FALHA NA CONSULTA</p>
                            <p>{chatError}</p>
                            <button type="button" className="b3-menu-option" onClick={retry}>
                                <span className="b3-option-cursor" aria-hidden>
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
