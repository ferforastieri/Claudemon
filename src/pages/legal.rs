use dioxus::prelude::*;

use crate::components::LegalPage;

#[component]
pub fn Privacy() -> Element {
    rsx! {
        document::Title { "Política de privacidade · Claudemon" }
        LegalPage { title: "Política de privacidade".to_string(), updated_at: "07/12/2026".to_string(),
            p {
                "O Claudemon é um projeto independente de fã. Esta política descreve quais dados o portal trata, por quê, por quanto tempo e como você pode exercer seus direitos previstos na LGPD."
            }
            h2 { "Dados tratados" }
            ul {
                li { strong { "Conta:" } " nome, e-mail, hash da senha, data de verificação de e-mail e papel administrativo." }
                li { strong { "Sessão:" } " cookie essencial de sessão e token CSRF, necessários para manter o login seguro." }
                li { strong { "Uso do site:" } " registros técnicos de acesso (IP, data, rota e erros), mantidos para segurança e diagnóstico." }
                li { strong { "Moderação:" } " quando você é administrador, decisões, notas e datas de revisão de notícias." }
                li { strong { "Conteúdo público:" } " times compartilhados, sem expor e-mail ou senha." }
            }
            h2 { "Finalidades e bases legais" }
            ul {
                li { "Autenticar sua conta e proteger o serviço (execução de contrato e legítimo interesse)." }
                li { "Enviar verificação de e-mail e recuperação de senha (execução de contrato)." }
                li { "Operar a moderação de notícias e cumprir obrigações de segurança (legítimo interesse)." }
                li { "Melhorar o produto com métricas agregadas, sem perfilamento publicitário." }
            }
            h2 { "Compartilhamento" }
            p {
                "Não vendemos dados pessoais. Provedores de hospedagem, banco de dados, e-mail e borda (como Cloudflare) podem processar dados estritamente para operar o serviço. Dados públicos de PokéAPI, TCGdex e Smogon não incluem informações da sua conta."
            }
            h2 { "Retenção" }
            ul {
                li { "Dados da conta ficam armazenados até você excluir a conta pelo perfil." }
                li { "Cópias de backup podem permanecer por até 30 dias após a exclusão." }
                li { "Logs técnicos são mantidos por até 30 dias, salvo necessidade de investigação de segurança." }
                li { "Revisões de notícias podem ser mantidas de forma pseudonimizada após a exclusão, para auditoria editorial." }
            }
            h2 { "Seus direitos" }
            p {
                "Você pode baixar uma cópia dos seus dados e excluir a conta em "
                Link { to: "/perfil", "Perfil" }
                ". Para dúvidas, solicitações ou correções, use a página de "
                Link { to: "/contato", "contato" }
                ". Respondemos em até 15 dias."
            }
            h2 { "Segurança" }
            p {
                "Senhas são armazenadas com hash, o acesso usa sessão e CSRF, e endpoints sensíveis têm validação. Nenhum sistema é infalível; se você identificar um problema, entre em contato de forma responsável."
            }
        }
    }
}

#[component]
pub fn Terms() -> Element {
    rsx! {
        document::Title { "Termos de uso · Claudemon" }
        LegalPage { title: "Termos de uso".to_string(), updated_at: "07/12/2026".to_string(),
            p { "Ao usar o Claudemon, você concorda com estes termos. Se não concordar, não utilize o portal." }
            h2 { "Projeto de fã" }
            p {
                "O Claudemon é um projeto independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou Game Freak. Pokémon e nomes relacionados pertencem aos seus respectivos titulares. Dados de PokéAPI, TCGdex e Smogon são atribuídos às fontes originais."
            }
            h2 { "Conta" }
            ul {
                li { "Você é responsável pelas credenciais e pelas atividades na sua conta." }
                li { "Não compartilhe acesso, não automatize abuso e não tente contornar limites de segurança." }
                li { "Podemos suspender contas que violem estes termos ou prejudiquem o serviço." }
            }
            h2 { "Conteúdo e dados" }
            ul {
                li { "Notícias são resumos com link para a fonte original; o conteúdo completo pertence à fonte." }
                li { "Preços de cartas são referências de mercado, não ofertas de venda nem aconselhamento financeiro." }
                li { "Estatísticas competitivas vêm do Smogon e podem ficar indisponíveis ou desatualizadas." }
                li { "Times e conteúdos enviados por usuários devem respeitar direitos autorais e a legislação aplicável." }
            }
            h2 { "Disponibilidade e responsabilidade" }
            p {
                "O serviço é fornecido “como está”, sem garantia de disponibilidade, exatidão ou adequação a um fim específico. Na máxima extensão permitida pela lei, não respondemos por danos indiretos decorrentes do uso do portal ou de serviços de terceiros."
            }
            h2 { "Alterações" }
            p {
                "Podemos atualizar estes termos para refletir mudanças no produto ou na lei. A data no topo indica a versão vigente. Uso contínuo após a atualização representa concordância."
            }
            h2 { "Contato" }
            p {
                "Dúvidas podem ser enviadas pela página de "
                Link { to: "/contato", "contato" }
                ". Veja também a "
                Link { to: "/privacidade", "política de privacidade" }
                "."
            }
        }
    }
}

#[component]
pub fn Cookies() -> Element {
    rsx! {
        document::Title { "Política de cookies · Claudemon" }
        LegalPage { title: "Política de cookies".to_string(), updated_at: "07/12/2026".to_string(),
            p {
                "Cookies são pequenos arquivos armazenados pelo navegador. O Claudemon usa apenas o necessário para autenticação e segurança."
            }
            h2 { "Cookies essenciais" }
            ul {
                li { strong { "Sessão:" } " identifica sua sessão autenticada e permite manter o login." }
                li { strong { "CSRF:" } " protege formulários contra requisições forjadas." }
                li { strong { "Preferências de segurança:" } " podem registrar estado necessário para concluir login ou verificação." }
            }
            p { "Esses cookies não podem ser desativados sem comprometer o funcionamento da conta." }
            h2 { "Analytics e publicidade" }
            p {
                "Atualmente não usamos cookies de analytics, publicidade ou rastreamento entre sites. Se isso mudar, cookies não essenciais só serão ativados após consentimento explícito, com opção de recusar."
            }
            h2 { "Como controlar" }
            p {
                "Você pode bloquear ou apagar cookies nas configurações do navegador. Bloquear os cookies essenciais impede o login e o uso de áreas autenticadas. Para excluir sua conta e os dados associados, use o "
                Link { to: "/perfil", "perfil" }
                "."
            }
            h2 { "Mais informações" }
            p {
                "Consulte a "
                Link { to: "/privacidade", "política de privacidade" }
                " e os "
                Link { to: "/termos", "termos de uso" }
                "."
            }
        }
    }
}

#[component]
pub fn LegalContact() -> Element {
    rsx! {
        document::Title { "Contato · Claudemon" }
        LegalPage { title: "Contato".to_string(), updated_at: "07/12/2026".to_string(),
            p {
                "Para dúvidas sobre o produto, privacidade ou remoção de conteúdo, use o canal público do projeto. Não envie senhas, tokens ou dados sensíveis."
            }
            h2 { "Issues do projeto" }
            p {
                "Abra uma issue em "
                a { href: "https://github.com/ferforastieri/Claudemon/issues", target: "_blank", rel: "noreferrer",
                    "github.com/ferforastieri/Claudemon/issues"
                }
                ". Para assuntos de privacidade, descreva o pedido sem incluir documentos pessoais; combinaremos um canal seguro se necessário."
            }
            h2 { "Prazos" }
            p {
                "Pedidos de acesso, exportação ou exclusão são respondidos em até 15 dias. A exportação e a exclusão da conta também podem ser feitas diretamente no perfil."
            }
            h2 { "Conteúdo de terceiros" }
            p {
                "Notícias e dados pertencem às fontes originais. Se você é titular de conteúdo e acredita haver uso indevido, informe a URL e a base legal do pedido."
            }
        }
    }
}
