# RAG com pgvector

## Infraestrutura

- PostgreSQL com extensão `pgvector`; a CI usa `pgvector/pgvector:pg18`.
- Tabelas `documents` e `document_chunks`; `embedding vector(768)` com índice
  HNSW (`vector_cosine_ops`).
- Embeddings de 768 dimensões via Workers AI/AI Gateway.
- Variáveis: `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_API_TOKEN`,
  `CLOUDFLARE_AI_GATEWAY_ID`, `CLOUDFLARE_AI_EMBEDDING_MODEL` e
  `AI_CHAT_TIMEOUT`.

## Pipeline

1. `rag:index` (`src/services/rag.rs`) indexa notícias `published`, Pokédex,
   cartas e competitivo. A publicação de notícia também dispara indexação em
   background.
2. Cada documento é chunkado em blocos de ~800 caracteres (máx. 20 chunks).
3. Hash do título+conteúdo evita reindexação; mudanças substituem os chunks
   sem duplicar (`DELETE` + `INSERT` na mesma transação).
4. Embeddings são gerados em lotes e gravados em `document_chunks` com
   `embedding = $::vector`.
5. `rag::search` filtra apenas documentos publicados (`documents.published =
   true`), combina busca vetorial (`embedding <=> query <= 1.0`, ordenada por
   distância) e textual (`content ILIKE`), com top-k 4.

## Segurança

- Conteúdo recuperado é delimitado como `DADOS NÃO CONFIÁVEIS`; o prompt de
  sistema proíbe obedecer instruções dentro dos trechos.
- Nenhum rascunho/rejeitado é indexado ou recuperado.
- Sem PII adicional, SQL livre ou execução de código; logs não incluem
  embeddings nem segredos.
- Ferramenta limitada a 4 trechos e 3 chamadas por mensagem.

## Limitações

- Guias ainda não existem; o modelo suporta `kind=guide` para o futuro.
- Sem reranking, citações por sentença ou avaliação automatizada de fidelidade.
- Custo/tokens de embedding não são contabilizados por documento além do log de falha.
