import { Form, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import FormField from '../../components/FormField';
import StatusBanner from '../../components/StatusBanner';
import { useStatus } from '../../lib/inertia';

interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    is_admin: boolean;
}

interface Props {
    user: User;
}

export default function Profile({ user }: Props) {
    const status = useStatus();
    const profile = useForm({
        name: user.name,
        email: user.email,
        profile_current_password: '',
    });
    const password = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });
    const deletion = useForm({
        password: '',
        confirmation: '',
    });

    function updateProfile(event: FormEvent) {
        event.preventDefault();
        profile.post('/perfil', {
            preserveScroll: true,
            onSuccess: () => profile.reset('profile_current_password'),
        });
    }

    function updatePassword(event: FormEvent) {
        event.preventDefault();
        password.post('/perfil/senha', {
            preserveScroll: true,
            onSuccess: () => password.reset(),
        });
    }

    function deleteAccount(event: FormEvent) {
        event.preventDefault();
        deletion.post('/conta/excluir', { preserveScroll: false });
    }

    return (
        <AppLayout>
            <AuthPanel
                eyebrow="Conta"
                title={`Olá, ${user.name}`}
                subtitle="Gerencie seus dados de acesso e a segurança da conta."
                footer={
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="font-semibold text-rose-200 hover:text-rose-100 disabled:opacity-60"
                            >
                                Sair da conta
                            </button>
                        )}
                    </Form>
                }
            >
                <StatusBanner message={status} />

                {user.is_admin ? (
                    <p className="mb-5 rounded-2xl border border-emerald-300/20 bg-emerald-400/10 px-4 py-3 text-sm text-emerald-100">
                        Você é administrador.{' '}
                        <Link href="/admin/noticias" className="font-semibold text-emerald-200 hover:text-emerald-100">
                            Abrir moderação de notícias
                        </Link>
                    </p>
                ) : null}

                {user.email_verified_at ? (
                    <p className="mb-5 rounded-2xl border border-emerald-300/20 bg-emerald-400/10 px-4 py-3 text-sm text-emerald-100">
                        E-mail confirmado.
                    </p>
                ) : (
                    <div className="mb-5 rounded-2xl border border-yellow-200/20 bg-yellow-200/[0.06] px-4 py-3 text-sm text-yellow-100">
                        Seu e-mail ainda não foi confirmado.{' '}
                        <Link href="/verify-email" className="font-semibold text-yellow-200 hover:text-yellow-100">
                            Confirmar agora
                        </Link>
                    </div>
                )}

                <section>
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Dados do perfil
                    </h2>
                    <form onSubmit={updateProfile} className="mt-3 space-y-4">
                        <FormField
                            label="Nome"
                            name="name"
                            autoComplete="name"
                            value={profile.data.name}
                            onChange={(event) => profile.setData('name', event.target.value)}
                            error={profile.errors.name}
                            required
                        />
                        <FormField
                            label="E-mail"
                            name="email"
                            type="email"
                            autoComplete="email"
                            value={profile.data.email}
                            onChange={(event) => profile.setData('email', event.target.value)}
                            error={profile.errors.email}
                            required
                        />
                        <FormField
                            label="Senha atual"
                            name="profile_current_password"
                            type="password"
                            autoComplete="current-password"
                            value={profile.data.profile_current_password}
                            onChange={(event) => profile.setData('profile_current_password', event.target.value)}
                            error={profile.errors.profile_current_password}
                            hint="Confirme sua senha para alterar nome ou e-mail."
                            required
                        />

                        <button
                            type="submit"
                            disabled={profile.processing}
                            className="w-full rounded-xl bg-emerald-400 px-4 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            {profile.processing ? 'Salvando...' : 'Salvar perfil'}
                        </button>
                    </form>
                </section>

                <section className="mt-8 border-t border-white/10 pt-6">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">Alterar senha</h2>
                    <form onSubmit={updatePassword} className="mt-3 space-y-4">
                        <FormField
                            label="Senha atual"
                            name="current_password"
                            type="password"
                            autoComplete="current-password"
                            value={password.data.current_password}
                            onChange={(event) => password.setData('current_password', event.target.value)}
                            error={password.errors.current_password}
                            required
                        />
                        <FormField
                            label="Nova senha"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            value={password.data.password}
                            onChange={(event) => password.setData('password', event.target.value)}
                            error={password.errors.password}
                            required
                        />
                        <FormField
                            label="Confirmar nova senha"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            value={password.data.password_confirmation}
                            onChange={(event) => password.setData('password_confirmation', event.target.value)}
                            error={password.errors.password_confirmation}
                            required
                        />

                        <button
                            type="submit"
                            disabled={password.processing}
                            className="w-full rounded-xl border border-white/10 px-4 py-2.5 text-sm font-semibold text-slate-100 transition hover:border-emerald-300/40 hover:text-white disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            {password.processing ? 'Salvando...' : 'Atualizar senha'}
                        </button>
                    </form>
                </section>

                <section className="mt-8 border-t border-white/10 pt-6">
                    <h2 className="text-sm font-semibold tracking-[0.16em] text-slate-400 uppercase">
                        Privacidade e dados
                    </h2>
                    <p className="mt-2 text-sm text-slate-400">
                        Baixe uma cópia dos seus dados ou exclua a conta. A exclusão remove o acesso imediatamente e os
                        backups podem permanecer por até 30 dias. Veja a{' '}
                        <Link href="/privacidade" className="font-semibold text-emerald-300 hover:text-emerald-200">
                            política de privacidade
                        </Link>
                        .
                    </p>

                    <a
                        href="/conta/dados"
                        className="mt-3 inline-block rounded-xl border border-white/10 px-4 py-2 text-sm font-semibold text-slate-100 transition hover:border-emerald-300/40 hover:text-white"
                    >
                        Baixar meus dados (JSON)
                    </a>

                    <form
                        onSubmit={deleteAccount}
                        className="mt-5 rounded-2xl border border-rose-300/20 bg-rose-400/[0.04] p-4"
                    >
                        <p className="text-sm font-semibold text-rose-100">Excluir conta</p>
                        <p className="mt-1 text-xs text-slate-400">
                            Digite sua senha e a palavra EXCLUIR para confirmar. Esta ação não pode ser desfeita.
                        </p>
                        <div className="mt-3 grid gap-3 sm:grid-cols-2">
                            <FormField
                                label="Senha atual"
                                name="delete_password"
                                type="password"
                                autoComplete="current-password"
                                value={deletion.data.password}
                                onChange={(event) => deletion.setData('password', event.target.value)}
                                error={deletion.errors.password}
                                required
                            />
                            <FormField
                                label="Confirmação"
                                name="delete_confirmation"
                                value={deletion.data.confirmation}
                                onChange={(event) => deletion.setData('confirmation', event.target.value)}
                                error={deletion.errors.confirmation}
                                placeholder="EXCLUIR"
                                required
                            />
                        </div>
                        <button
                            type="submit"
                            disabled={deletion.processing}
                            className="mt-3 rounded-xl border border-rose-300/30 px-4 py-2 text-sm font-semibold text-rose-100 transition hover:bg-rose-400/10 disabled:opacity-60"
                        >
                            {deletion.processing ? 'Excluindo...' : 'Excluir minha conta'}
                        </button>
                    </form>
                </section>
            </AuthPanel>
        </AppLayout>
    );
}
