import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import FormField from '../../components/FormField';
import StatusBanner from '../../components/StatusBanner';
import { useStatus } from '../../lib/inertia';

export default function ForgotPassword() {
    const status = useStatus();
    const { data, setData, post, processing, errors } = useForm({ email: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/forgot-password');
    }

    return (
        <AppLayout>
            <AuthPanel
                title="Esqueceu a senha?"
                subtitle="Informe seu e-mail. Se houver uma conta, enviaremos um link para redefinir a senha."
                footer={
                    <Link href="/login" className="link font-semibold">
                        Voltar para o login
                    </Link>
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

                    <button type="submit" disabled={processing} className="btn btn-primary w-full">
                        {processing ? 'Enviando...' : 'Enviar link'}
                    </button>
                </form>
            </AuthPanel>
        </AppLayout>
    );
}
