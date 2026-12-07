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
                eyebrow="Entrar"
                title="Acesse sua conta"
                subtitle="Use o e-mail e a senha cadastrados para continuar."
                footer={
                    <>
                        Ainda não tem conta?{' '}
                        <Link href="/register" className="font-semibold text-emerald-300 hover:text-emerald-200">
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

                    <div className="flex items-center justify-between gap-3">
                        <label className="flex items-center gap-2 text-sm text-slate-300">
                            <input
                                type="checkbox"
                                checked={data.remember}
                                onChange={(event) => setData('remember', event.target.checked)}
                                className="h-4 w-4 rounded border-white/20 bg-[#070b12] accent-emerald-400"
                            />
                            Lembrar de mim
                        </label>
                        <Link href="/forgot-password" className="text-sm text-slate-400 hover:text-emerald-200">
                            Esqueci a senha
                        </Link>
                    </div>

                    <button
                        type="submit"
                        disabled={processing}
                        className="w-full rounded-xl bg-emerald-400 px-4 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        {processing ? 'Entrando...' : 'Entrar'}
                    </button>
                </form>
            </AuthPanel>
        </AppLayout>
    );
}
