CREATE TABLE trees (
  id TEXT PRIMARY KEY, slug TEXT UNIQUE NOT NULL,
  tier TEXT NOT NULL CHECK(tier IN ('official','community')),
  status TEXT NOT NULL CHECK(status IN ('reserved','published','stale','hidden')),
  common_name TEXT NOT NULL, scientific_name TEXT NOT NULL, tags_json TEXT NOT NULL,
  author TEXT NOT NULL, licence TEXT NOT NULL, summary TEXT NOT NULL,
  family_json TEXT NOT NULL, seed INTEGER NOT NULL, age INTEGER NOT NULL,
  core_version TEXT NOT NULL, params_revision TEXT NOT NULL,
  provenance_json TEXT NOT NULL, metrics_json TEXT NOT NULL,
  thumb_key TEXT UNIQUE, thumb_bytes INTEGER NOT NULL,
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
);
CREATE INDEX browse ON trees(status, created_at DESC, id DESC);
CREATE TABLE rate_limits (
  ip_hash TEXT NOT NULL, window_start INTEGER NOT NULL, count INTEGER NOT NULL,
  PRIMARY KEY(ip_hash, window_start)
);
CREATE INDEX expiry ON rate_limits(window_start);

-- Avoid scanning every specimen on each publication. Include reservations
-- and hidden entries until their R2 objects have actually been removed.
CREATE TABLE capacity (trees INTEGER NOT NULL, bytes INTEGER NOT NULL);
INSERT INTO capacity VALUES (0,0);
CREATE TRIGGER charge AFTER INSERT ON trees WHEN NEW.tier='community' BEGIN
  UPDATE capacity SET trees=trees+1, bytes=bytes+NEW.thumb_bytes;
END;
CREATE TRIGGER refund AFTER DELETE ON trees WHEN OLD.tier='community' BEGIN
  UPDATE capacity SET trees=trees-1, bytes=bytes-OLD.thumb_bytes;
END;
