# Guia de páginas e acessibilidade

Normas curtas para novas páginas Inertia.

## Estrutura

- Use `AppLayout`; o skip link aponta para `#main-content`.
- Tenha um único `h1`, com `h2`/`h3` em ordem hierárquica.
- Use `main`, `nav`, `header` e `footer` como landmarks; links internos usam `<Link>`.
- Não remova o foco visível global; prefira `focus-visible`.

## Formulários e imagens

- Use `FormField` para label, dica e erro associados.
- Todo input/select precisa de label visível ou `aria-label` quando o desenho não tiver label.
- Imagens informativas precisam de `alt`; imagens decorativas usam `alt=""` ou `aria-hidden`.
- Mensagens de status usam `role="status"` (`StatusBanner`).

## Estados

- Vazio: `EmptyState` com título, descrição e ação opcional.
- Erro: `ErrorState` ou a página `Error`.
- Carregamento: `Skeleton`/`PageSkeleton`, reservando a altura para evitar layout shift.

## Metadados

- Defina `title` e `description` no handler com `head::merge`.
- Áreas de conta/admin usam `hidden_from_robots()`.
- Novas rotas públicas entram em `/sitemap.xml` e não entram nas regras `Disallow` do `robots.txt`.
- Títulos e descrições devem ser factuais, em pt-BR e sem promessas de disponibilidade.
