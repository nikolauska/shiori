-- Existing rows have no reliable starting count or source.
ALTER TABLE history ADD COLUMN previous INTEGER;
ALTER TABLE history ADD COLUMN player TEXT;
