import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import FormField from '../../components/FormField';
import StatusBanner from '../../components/StatusBanner';
import { useStatus } from '../../lib/inertia';

export default function Login() {
    const status = useStatus();
    const { data, setData, post, processing, errors, reset } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/login', { onFinish: () => reset('password') });
    }

    return (
        <AppLayout>
            <AuthPanel
                title="Acesse sua ficha"
                subtitle="Use o e-mail e a senha cadastrados para continuar o histórico, os times e a conversa com o Claudemon."
                footer={
                    <>
                        Ainda não tem conta?{' '}
                        <Link href="/register" className="link font-semibold">
                            Criar conta
                        </Link>
                    </>
                }
            >
                <StatusBanner message={status} />

                <form onSubmit={submit} className="space-y-4">
                    <FormField
                        label="E-mail"
                        name="email"
                        type="email"
                        autoComplete="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        error={errors.email}
                        required
                    />
                    <FormField
                        label="Senha"
                        name="password"
                        type="password"
                        autoComplete="current-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        error={errors.password}
                        required
                    />

                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <label className="flex items-center gap-2 text-sm text-ink-soft">
                            <input
                                type="checkbox"
                                checked={data.remember}
                                onChange={(event) => setData('remember', event.target.checked)}
                                className="h-4 w-4 accent-combusken"
                            />
                            Lembrar de mim
                        </label>
                        <Link href="/forgot-password" className="link text-sm">
                            Esqueci a senha
                        </Link>
                    </div>

                    <button type="submit" disabled={processing} className="btn btn-primary w-full">
                        {processing ? 'Entrando...' : 'Entrar'}
                    </button>
                </form>
            </AuthPanel>
        </AppLayout>
    );
}
