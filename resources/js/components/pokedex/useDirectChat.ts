import { useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

import type { ChatData } from './types';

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
        // The invite still works without storage.
    }
}

export function clearDraft() {
    try {
        window.sessionStorage.removeItem(DRAFT_KEY);
    } catch {
        // Nothing to clear.
    }
}

export function useDirectChat(chat: ChatData | null, authenticated: boolean) {
    const page = usePage();
    const chatError = typeof page.props.chat_error === 'string' ? page.props.chat_error : null;
    const form = useForm({ message: '' });
    const [guestNotice, setGuestNotice] = useState<string | null>(null);
    const [lastMessage, setLastMessage] = useState('');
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
        // Restore the note once per visit.
        // eslint-disable-next-line react-hooks/exhaustive-deps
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
            form.reset('message');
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

    function resetGuestNote() {
        clearDraft();
        setGuestNotice(null);
        form.reset('message');
    }

    return {
        chatError,
        form,
        guestNotice,
        hasMessages,
        inputRef,
        logRef,
        messages,
        submit,
        send,
        retry,
        choose,
        resetGuestNote,
    };
}
