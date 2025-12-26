-- Drop the old table and recreate with name as primary key
DROP TABLE IF EXISTS pages;

CREATE TABLE pages (
    name TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users (id)
);

-- Create index for user_id lookups
CREATE INDEX IF NOT EXISTS idx_pages_user_id ON pages (user_id);

