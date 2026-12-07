import { Link } from '@inertiajs/react';

import LegalPage from '../../components/LegalPage';

export default function Cookies() {
    return (
        <LegalPage title="Política de cookies" updatedAt="07/12/2026">
            <p>
                Cookies são pequenos arquivos armazenados pelo navegador. O Claudemon usa apenas o necessário para
                autenticação e segurança.
            </p>

            <h2>Cookies essenciais</h2>
            <ul>
                <li>
                    <strong>Sessão:</strong> identifica sua sessão autenticada e permite manter o login.
                </li>
                <li>
                    <strong>CSRF:</strong> protege formulários contra requisições forjadas.
                </li>
                <li>
                    <strong>Preferências de segurança:</strong> podem registrar estado necessário para concluir login ou
                    verificação.
                </li>
            </ul>
            <p>Esses cookies não podem ser desativados sem comprometer o funcionamento da conta.</p>

            <h2>Analytics e publicidade</h2>
            <p>
                Atualmente não usamos cookies de analytics, publicidade ou rastreamento entre sites. Se isso mudar,
                cookies não essenciais só serão ativados após consentimento explícito, com opção de recusar.
            </p>

            <h2>Como controlar</h2>
            <p>
                Você pode bloquear ou apagar cookies nas configurações do navegador. Bloquear os cookies essenciais
                impede o login e o uso de áreas autenticadas. Para excluir sua conta e os dados associados, use o{' '}
                <Link href="/perfil">perfil</Link>.
            </p>

            <h2>Mais informações</h2>
            <p>
                Consulte a <Link href="/privacidade">política de privacidade</Link> e os{' '}
                <Link href="/termos">termos de uso</Link>.
            </p>
        </LegalPage>
    );
}
