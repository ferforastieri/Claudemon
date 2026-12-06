import { useState, type FormEvent } from 'react';

interface Message {
    role: 'assistant' | 'user';
    text: string;
}

const SUGGESTIONS = ['Qual o preço do Charizard base set?', 'Me fale sobre o Pikachu', 'Quais são os tipos do Gengar?'];

const INITIAL_MESSAGES: Message[] = [
    {
        role: 'assistant',
        text: 'Olá! Eu sou o Claudemon. Vou consultar a Pokédex, cartas e preços para responder suas perguntas em uma única conversa.',
    },
    {
        role: 'assistant',
        text: 'Estou em modo demonstração: o cérebro do assistente ainda está sendo conectado. Enquanto isso, a Pokédex e os preços de cartas já estão ao vivo neste site.',
    },
];

export default function ChatPanel() {
    const [messages, setMessages] = useState(INITIAL_MESSAGES);
    const [value, setValue] = useState('');

    function submit(event: FormEvent) {
        event.preventDefault();

        const text = value.trim();

        if (!text) {
            return;
        }

        setMessages((current) => [
            ...current,
            { role: 'user', text },
            {
                role: 'assistant',
                text: 'Ainda não consigo consultar os dados por conversa. A integração com o modelo de linguagem é a próxima etapa; por enquanto, use a busca da Pokédex ou da página de cartas para ver os dados reais.',
            },
        ]);
        setValue('');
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
                <span className="rounded-full border border-yellow-300/25 bg-yellow-300/10 px-2.5 py-1 text-[0.65rem] font-semibold tracking-wider text-yellow-200 uppercase">
                    demo
                </span>
            </div>

            <div className="flex-1 space-y-4 overflow-y-auto px-4 py-5 sm:px-5" aria-live="polite">
                {messages.map((message, index) => (
                    <div
                        key={`${message.role}-${index}`}
                        className={`flex gap-3 ${message.role === 'user' ? 'flex-row-reverse' : ''}`}
                    >
                        <div
                            className={`grid h-7 w-7 shrink-0 place-items-center rounded-full text-[0.6rem] font-bold ${
                                message.role === 'assistant'
                                    ? 'bg-emerald-400/15 text-emerald-200 ring-1 ring-emerald-400/25'
                                    : 'bg-white/10 text-slate-200'
                            }`}
                        >
                            {message.role === 'assistant' ? 'C' : 'EU'}
                        </div>
                        <p
                            className={`max-w-[85%] rounded-2xl px-4 py-3 text-sm leading-relaxed ${
                                message.role === 'assistant'
                                    ? 'rounded-tl-sm bg-white/[0.04] text-slate-200 ring-1 ring-white/5'
                                    : 'rounded-tr-sm bg-emerald-400/15 text-emerald-50 ring-1 ring-emerald-300/20'
                            }`}
                        >
                            {message.text}
                        </p>
                    </div>
                ))}
            </div>

            <div className="border-t border-white/5 px-4 pb-4 pt-3 sm:px-5">
                <div className="mb-3 flex flex-wrap gap-2">
                    {SUGGESTIONS.map((suggestion) => (
                        <button
                            key={suggestion}
                            type="button"
                            onClick={() => setValue(suggestion)}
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
                        value={value}
                        onChange={(event) => setValue(event.target.value)}
                        placeholder="Pergunte sobre um Pokémon ou uma carta..."
                        className="min-w-0 flex-1 bg-transparent px-3 py-2 text-sm text-white outline-none placeholder:text-slate-500"
                    />
                    <button
                        type="submit"
                        className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-emerald-400 text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-40"
                        disabled={!value.trim()}
                        aria-label="Enviar mensagem"
                    >
                        <SendIcon />
                    </button>
                </form>
                <p className="mt-2 text-center text-[0.7rem] text-slate-500">
                    Modo demonstração. Em breve o chat consultará Pokédex, cartas e preços de verdade.
                </p>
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
