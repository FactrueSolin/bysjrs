CREATE TABLE IF NOT EXISTS qa_pairs (
    id BIGSERIAL PRIMARY KEY,
    question TEXT NOT NULL,
    answer TEXT NOT NULL,
    solution_process TEXT,
    batch_id VARCHAR(128) NOT NULL,
    source VARCHAR(255),
    tags TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_qa_pairs_batch_id ON qa_pairs (batch_id);
CREATE INDEX IF NOT EXISTS idx_qa_pairs_created_at ON qa_pairs (created_at);
