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
                eyebrow="Verificação"
                title="Confirme seu e-mail"
                subtitle={`Enviamos um link de verificação para ${email}. Abra o link para confirmar a conta.`}
                footer={
                    <Link href="/perfil" className="font-semibold text-emerald-300 hover:text-emerald-200">
                        Ir para o perfil
                    </Link>
                }
            >
                <StatusBanner message={status} />

                <div className="flex flex-col gap-3">
                    <Form action="/verify-email" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-xl bg-emerald-400 px-4 py-2.5 text-sm font-semibold text-[#04110c] transition hover:bg-emerald-300 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                {processing ? 'Enviando...' : 'Reenviar link de verificação'}
                            </button>
                        )}
                    </Form>

                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-xl border border-white/10 px-4 py-2.5 text-sm font-semibold text-slate-200 transition hover:border-white/20 hover:text-white disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                Sair da conta
                            </button>
                        )}
                    </Form>
                </div>
            </AuthPanel>
        </AppLayout>
    );
}
