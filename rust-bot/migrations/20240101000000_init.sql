-- 1. Enable pgvector extension
CREATE EXTENSION IF NOT EXISTS vector;

-- 2. Create Signals table (Structured Data)
CREATE TABLE IF NOT EXISTS signals (
    id UUID PRIMARY KEY,
    related_stimulus_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    priority TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- 3. Create Embeddings table (Vector Data)
CREATE TABLE IF NOT EXISTS embeddings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    stimulus_id UUID NOT NULL,
    content TEXT NOT NULL,
    vector VECTOR(3072), -- Assuming 768 dimensions (Gemini/BERT standardish)
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Index for faster similarity search
-- CREATE INDEX ON embeddings USING hnsw (vector vector_cosine_ops);
