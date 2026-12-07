import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import FormField from '../../components/FormField';

interface Props {
    token: string;
    email: string;
    valid: boolean;
}

export default function ResetPassword({ token, email, valid }: Props) {
    const { data, setData, post, processing, errors } = useForm({
        token,
        email,
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/reset-password');
    }

    if (!valid) {
        return (
            <AppLayout>
                <AuthPanel
                    title="Link inválido ou expirado"
                    subtitle="Este link de redefinição não é mais válido. Peça um novo link para continuar."
                    footer={
                        <Link href="/forgot-password" className="link font-semibold">
                            Pedir novo link
                        </Link>
                    }
                >
                    <p className="text-sm leading-6 text-ink-soft">
                        Por segurança, cada link pode ser usado uma única vez e expira em 60 minutos.
                    </p>
                </AuthPanel>
            </AppLayout>
        );
    }

    return (
        <AppLayout>
            <AuthPanel
                title="Defina uma nova senha"
                subtitle="Escolha uma senha forte e confirme para concluir."
                footer={
                    <Link href="/login" className="link font-semibold">
                        Voltar para o login
                    </Link>
                }
            >
                <form onSubmit={submit} className="space-y-4">
                    <input type="hidden" name="token" value={data.token} />

                    <FormField
                        label="E-mail"
                        name="email"
                        type="email"
                        autoComplete="username"
                        value={data.email}
                        readOnly
                        error={errors.email}
                    />
                    <FormField
                        label="Nova senha"
                        name="password"
                        type="password"
                        autoComplete="new-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        error={errors.password}
                        required
                    />
                    <FormField
                        label="Confirmar nova senha"
                        name="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                        error={errors.password_confirmation}
                        required
                    />

                    <button type="submit" disabled={processing} className="btn btn-primary w-full">
                        {processing ? 'Salvando...' : 'Redefinir senha'}
                    </button>
                </form>
            </AuthPanel>
        </AppLayout>
    );
}
