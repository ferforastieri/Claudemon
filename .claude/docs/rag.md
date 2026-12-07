# RAG com pgvector

## Infraestrutura

- PostgreSQL com extensão `pgvector`; a CI usa `pgvector/pgvector:pg18`.
- Embeddings de 768 dimensões via Workers AI/AI Gateway.
- Variáveis: `CLOUDFLARE_AI_EMBEDDING_MODEL`, além das credenciais de AI já usadas pelo chat.

## Pipeline

1. `rag:index` (ou job `IndexDocuments`, diário às 05:00) lê notícias `published`.
2. Cada documento é chunkado em blocos de ~800 caracteres (máx. 20).
3. O hash do conteúdo evita reindexação; mudanças substituem os chunks.
4. Embeddings são gravados em `document_chunks` com índice vetorial.
5. `search_documents` faz busca híbrida (vetor + texto), top-k 4, apenas documentos publicados, e devolve título, URL, trecho e citação.

## Segurança

- Conteúdo recuperado é delimitado como `DADOS NÃO CONFIÁVEIS`; o prompt de sistema proíbe obedecer instruções dentro dos trechos.
- Nenhum rascunho/rejeitado é indexado ou recuperado.
- Sem PII adicional, SQL livre ou execução de código; logs não incluem embeddings nem segredos.
- Ferramenta limitada a 4 trechos e 3 chamadas por mensagem.

## Limitações

- Guias ainda não existem; o modelo suporta `kind=guide` para o futuro.
- Sem reranking, citações por sentença ou avaliação automatizada de fidelidade.
- Custo/tokens de embedding não são contabilizados por documento além do log de falha.
