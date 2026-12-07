import LegalPage from '../../components/LegalPage';

export default function Contact() {
    return (
        <LegalPage title="Contato" updatedAt="07/12/2026">
            <p>
                Para dúvidas sobre o produto, privacidade ou remoção de conteúdo, use o canal público do projeto. Não
                envie senhas, tokens ou dados sensíveis.
            </p>

            <h2>Issues do projeto</h2>
            <p>
                Abra uma issue em{' '}
                <a href="https://github.com/ferforastieri/Claudemon/issues" target="_blank" rel="noreferrer">
                    github.com/ferforastieri/Claudemon/issues
                </a>
                . Para assuntos de privacidade, descreva o pedido sem incluir documentos pessoais; combinaremos um canal
                seguro se necessário.
            </p>

            <h2>Prazos</h2>
            <p>
                Pedidos de acesso, exportação ou exclusão são respondidos em até 15 dias. A exportação e a exclusão da
                conta também podem ser feitas diretamente no perfil.
            </p>

            <h2>Conteúdo de terceiros</h2>
            <p>
                Notícias e dados pertencem às fontes originais. Se você é titular de conteúdo e acredita haver uso
                indevido, informe a URL e a base legal do pedido.
            </p>
        </LegalPage>
    );
}
