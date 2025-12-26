-- Create the pages table
CREATE TABLE IF NOT EXISTS pages (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users (id)
);
--- This is needed to search for pages by user_id
CREATE INDEX IF NOT EXISTS idx_pages_user_id ON pages (user_id);
--- This is needed to search for pages by name
CREATE INDEX IF NOT EXISTS idx_pages_name ON pages (name);