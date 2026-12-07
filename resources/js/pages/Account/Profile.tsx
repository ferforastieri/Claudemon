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
        <AppLayout active="/perfil">
            <AuthPanel
                title={`Ficha de ${user.name}`}
                subtitle="Gerencie os dados de acesso e a segurança da conta."
                footer={
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="link font-semibold text-margin disabled:opacity-60"
                            >
                                Sair da conta
                            </button>
                        )}
                    </Form>
                }
            >
                <StatusBanner message={status} />

                {user.is_admin ? (
                    <p className="note mb-5">
                        Você é administrador.{' '}
                        <Link href="/admin/noticias" className="link font-semibold">
                            Abrir moderação de notícias
                        </Link>
                    </p>
                ) : null}

                {user.email_verified_at ? (
                    <p className="note mb-5">E-mail confirmado.</p>
                ) : (
                    <p className="note mb-5 border-torchic">
                        Seu e-mail ainda não foi confirmado.{' '}
                        <Link href="/verify-email" className="link font-semibold">
                            Confirmar agora
                        </Link>
                    </p>
                )}

                <section>
                    <h2 className="font-display text-2xl leading-none">Dados do treinador</h2>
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

                        <button type="submit" disabled={profile.processing} className="btn btn-primary w-full">
                            {profile.processing ? 'Salvando...' : 'Salvar ficha'}
                        </button>
                    </form>
                </section>

                <section className="mt-7 border-t-2 border-ink pt-5">
                    <h2 className="font-display text-2xl leading-none">Alterar senha</h2>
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

                        <button type="submit" disabled={password.processing} className="btn w-full">
                            {password.processing ? 'Salvando...' : 'Atualizar senha'}
                        </button>
                    </form>
                </section>

                <section className="mt-7 border-t-2 border-ink pt-5">
                    <h2 className="font-display text-2xl leading-none">Privacidade e dados</h2>
                    <p className="mt-2 text-sm leading-6 text-ink-soft">
                        Baixe uma cópia dos seus dados ou exclua a conta. A exclusão remove o acesso imediatamente e os
                        backups podem permanecer por até 30 dias. Veja a{' '}
                        <Link href="/privacidade" className="link font-semibold">
                            política de privacidade
                        </Link>
                        .
                    </p>

                    <a href="/conta/dados" className="btn mt-3">
                        Baixar meus dados (JSON)
                    </a>

                    <form onSubmit={deleteAccount} className="note mt-5 border-margin/50 bg-margin/5">
                        <p className="font-display text-2xl text-margin">Excluir conta</p>
                        <p className="mt-1 text-xs leading-5 text-ink-soft">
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
                        <button type="submit" disabled={deletion.processing} className="btn btn-danger mt-3">
                            {deletion.processing ? 'Excluindo...' : 'Excluir minha conta'}
                        </button>
                    </form>
                </section>
            </AuthPanel>
        </AppLayout>
    );
}
