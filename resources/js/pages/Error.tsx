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
                description={error.message}
            />
        </AppLayout>
    );
}
