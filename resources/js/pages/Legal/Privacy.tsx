import { Link } from '@inertiajs/react';

import LegalPage from '../../components/LegalPage';

export default function Privacy() {
    return (
        <LegalPage title="Política de privacidade" updatedAt="07/12/2026">
            <p>
                O Claudemon é um projeto independente de fã. Esta política descreve quais dados o portal trata, por quê,
                por quanto tempo e como você pode exercer seus direitos previstos na LGPD.
            </p>

            <h2>Dados tratados</h2>
            <ul>
                <li>
                    <strong>Conta:</strong> nome, e-mail, hash da senha, data de verificação de e-mail e papel
                    administrativo.
                </li>
                <li>
                    <strong>Sessão:</strong> cookie essencial de sessão e token CSRF, necessários para manter o login
                    seguro.
                </li>
                <li>
                    <strong>Uso do site:</strong> registros técnicos de acesso (IP, data, rota e erros), mantidos para
                    segurança e diagnóstico.
                </li>
                <li>
                    <strong>Moderação:</strong> quando você é administrador, decisões, notas e datas de revisão de
                    notícias.
                </li>
                <li>
                    <strong>Conteúdo público:</strong> times compartilhados, quando essa funcionalidade existir, sem
                    expor e-mail ou senha.
                </li>
            </ul>

            <h2>Finalidades e bases legais</h2>
            <ul>
                <li>Autenticar sua conta e proteger o serviço (execução de contrato e legítimo interesse).</li>
                <li>Enviar verificação de e-mail e recuperação de senha (execução de contrato).</li>
                <li>Operar a moderação de notícias e cumprir obrigações de segurança (legítimo interesse).</li>
                <li>Melhorar o produto com métricas agregadas, sem perfilamento publicitário.</li>
            </ul>

            <h2>Compartilhamento</h2>
            <p>
                Não vendemos dados pessoais. Provedores de hospedagem, banco de dados, e-mail e borda (como Cloudflare)
                podem processar dados estritamente para operar o serviço. Dados públicos de PokéAPI, TCGdex e Smogon não
                incluem informações da sua conta.
            </p>

            <h2>Retenção</h2>
            <ul>
                <li>Dados da conta ficam armazenados até você excluir a conta pelo perfil.</li>
                <li>Cópias de backup podem permanecer por até 30 dias após a exclusão.</li>
                <li>Logs técnicos são mantidos por até 30 dias, salvo necessidade de investigação de segurança.</li>
                <li>
                    Revisões de notícias podem ser mantidas de forma pseudonimizada após a exclusão, para auditoria
                    editorial.
                </li>
            </ul>

            <h2>Seus direitos</h2>
            <p>
                Você pode baixar uma cópia dos seus dados e excluir a conta em <Link href="/perfil">Perfil</Link>. Para
                dúvidas, solicitações ou correções, use a página de <Link href="/contato">contato</Link>. Respondemos em
                até 15 dias.
            </p>

            <h2>Segurança</h2>
            <p>
                Senhas são armazenadas com hash, o acesso usa sessão e CSRF, e endpoints sensíveis têm validação. Nenhum
                sistema é infalível; se você identificar um problema, entre em contato de forma responsável.
            </p>
        </LegalPage>
    );
}
