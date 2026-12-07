import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import FormField from '../../components/FormField';
import { useStatus } from '../../lib/inertia';

export default function Register() {
    const status = useStatus();
    const { data, setData, post, processing, errors, reset } = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/register', { onFinish: () => reset('password', 'password_confirmation') });
    }

    return (
        <AppLayout>
            <AuthPanel
                eyebrow="Cadastro"
                title="Crie sua conta"
                subtitle="Depois do cadastro, enviamos um link para confirmar seu e-mail."
                footer={
                    <>
                        Já tem conta?{' '}
                        <Link href="/login" className="font-semibold text-emerald-300 hover:text-emerald-200">
                            Entrar
                        </Link>
                    </>
                }
            >
                {status ? <p className="mb-5 text-sm text-emerald-200">{status}</p> : null}

                <form onSubmit={submit} className="space-y-4">
                    <FormField
                        label="Nome"
                        name="name"
                        autoComplete="name"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        error={errors.name}
                        required
                    />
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
                        autoComplete="new-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        error={errors.password}
                        hint="Mínimo de 8 caracteres."
                        required
                    />
                    <FormField
                        label="Confirmar senha"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                        error={errors.password_confirmation}
                        required
                    />

                    <p className="text-xs leading-relaxed text-slate-500">
                        Ao criar a conta, você concorda com os{' '}
                        <Link href="/termos" className="font-semibold text-emerald-300 hover:text-emerald-200">
                            Termos de uso
                        </Link>{' '}
                        e a{' '}
                        <Link href="/privacidade" className="font-semibold text-emerald-300 hover:text-emerald-200">
                            Política de privacidade
                        </Link>
                        .
                    </p>

                    <button
                        type="submit"
                        disabled={processing}
                        className="w-full rounded-xl bg-emerald-400 px-4 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        {processing ? 'Criando conta...' : 'Criar conta'}
                    </button>
                </form>
            </AuthPanel>
        </AppLayout>
    );
}
