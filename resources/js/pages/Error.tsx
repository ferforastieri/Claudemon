import AppLayout from '../components/AppLayout';
import ErrorState from '../components/ErrorState';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <AppLayout>
            <ErrorState
                status={error.status}
                title={error.status === 404 ? 'Página não encontrada' : 'Algo saiu do previsto'}
                description={
                    error.status === 404
                        ? 'O endereço não existe neste caderno. Confira o link ou volte ao início.'
                        : error.message
                }
            />
        </AppLayout>
    );
}
