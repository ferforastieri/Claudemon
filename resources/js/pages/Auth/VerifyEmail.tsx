import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../components/AppLayout';
import AuthPanel from '../../components/AuthPanel';
import StatusBanner from '../../components/StatusBanner';
import { useStatus } from '../../lib/inertia';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    const status = useStatus();

    return (
        <AppLayout>
            <AuthPanel
                title="Confirme seu e-mail"
                subtitle={`Enviamos um link de verificação para ${email}. Abra o link para confirmar a conta.`}
                footer={
                    <Link href="/perfil" className="link font-semibold">
                        Ir para a ficha do treinador
                    </Link>
                }
            >
                <StatusBanner message={status} />

                <div className="flex flex-col gap-3">
                    <Form action="/verify-email" method="post">
                        {({ processing }) => (
                            <button type="submit" disabled={processing} className="btn btn-primary w-full">
                                {processing ? 'Enviando...' : 'Reenviar link de verificação'}
                            </button>
                        )}
                    </Form>

                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button type="submit" disabled={processing} className="btn w-full">
                                Sair da conta
                            </button>
                        )}
                    </Form>
                </div>
            </AuthPanel>
        </AppLayout>
    );
}
