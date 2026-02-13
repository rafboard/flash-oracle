-- Migration: Update vector dimensions from 768 to 3072
-- Reason: gemini-embedding-001 model outputs 3072 dimensions
-- NOTE: Existing embeddings must be removed as they have incompatible dimensions

-- Clear existing 768-dimension vectors (they are incompatible)
TRUNCATE TABLE embeddings;

-- Update the vector column to support 3072 dimensions
ALTER TABLE embeddings 
ALTER COLUMN vector TYPE VECTOR(3072);
