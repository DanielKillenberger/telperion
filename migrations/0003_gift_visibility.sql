ALTER TABLE gifts ADD COLUMN in_landscape INTEGER NOT NULL DEFAULT 1 CHECK(in_landscape IN (0, 1));
