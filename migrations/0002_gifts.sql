-- One-time gift trees (Schrottwichtel): a token an admin mints redeems one
-- tree, designed in words and planted in a reserved valley clearing. Only the
-- token's SHA-256 is kept; the token itself lives in the QR code alone.
CREATE TABLE gifts (
  id TEXT PRIMARY KEY,
  token_hash TEXT UNIQUE NOT NULL,
  status TEXT NOT NULL CHECK(status IN ('unused','draft','planted')),
  slot_index INTEGER UNIQUE NOT NULL CHECK(slot_index BETWEEN 0 AND 15),
  recipient_name TEXT NOT NULL DEFAULT '',
  favorite_tree TEXT NOT NULL DEFAULT '',
  dedication TEXT NOT NULL DEFAULT '',
  clue TEXT NOT NULL DEFAULT '',
  design_turns INTEGER NOT NULL DEFAULT 0,
  -- Bumped by every saved design: the one a planting page grew must still be it.
  revision INTEGER NOT NULL DEFAULT 0,
  family_json TEXT,
  chnl_url TEXT, -- admin-supplied direct invite only, never a platform session
  seed INTEGER NOT NULL,
  age INTEGER,
  carving_json TEXT,
  face_key TEXT UNIQUE,
  preview_key TEXT UNIQUE,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  planted_at INTEGER
);
CREATE INDEX planted_gifts ON gifts(status, slot_index);
