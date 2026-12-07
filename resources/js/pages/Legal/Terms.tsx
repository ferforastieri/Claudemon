import { Link } from '@inertiajs/react';

import LegalPage from '../../components/LegalPage';

export default function Terms() {
    return (
        <LegalPage title="Termos de uso" updatedAt="07/12/2026">
            <p>Ao usar o Claudemon, você concorda com estes termos. Se não concordar, não utilize o portal.</p>

            <h2>Projeto de fã</h2>
            <p>
                O Claudemon é um projeto independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou
                Game Freak. Pokémon e nomes relacionados pertencem aos seus respectivos titulares. Dados de PokéAPI,
                TCGdex e Smogon são atribuídos às fontes originais.
            </p>

            <h2>Conta</h2>
            <ul>
                <li>Você é responsável pelas credenciais e pelas atividades na sua conta.</li>
                <li>Não compartilhe acesso, não automatize abuso e não tente contornar limites de segurança.</li>
                <li>Podemos suspender contas que violem estes termos ou prejudiquem o serviço.</li>
            </ul>

            <h2>Conteúdo e dados</h2>
            <ul>
                <li>Notícias são resumos com link para a fonte original; o conteúdo completo pertence à fonte.</li>
                <li>
                    Preços de cartas são referências de mercado, não ofertas de venda nem aconselhamento financeiro.
                </li>
                <li>Estatísticas competitivas vêm do Smogon e podem ficar indisponíveis ou desatualizadas.</li>
                <li>
                    Times e conteúdos enviados por usuários devem respeitar direitos autorais e a legislação aplicável.
                </li>
            </ul>

            <h2>Disponibilidade e responsabilidade</h2>
            <p>
                O serviço é fornecido “como está”, sem garantia de disponibilidade, exatidão ou adequação a um fim
                específico. Na máxima extensão permitida pela lei, não respondemos por danos indiretos decorrentes do
                uso do portal ou de serviços de terceiros.
            </p>

            <h2>Alterações</h2>
            <p>
                Podemos atualizar estes termos para refletir mudanças no produto ou na lei. A data no topo indica a
                versão vigente. Uso contínuo após a atualização representa concordância.
            </p>

            <h2>Contato</h2>
            <p>
                Dúvidas podem ser enviadas pela página de <Link href="/contato">contato</Link>. Veja também a{' '}
                <Link href="/privacidade">política de privacidade</Link>.
            </p>
        </LegalPage>
    );
}
