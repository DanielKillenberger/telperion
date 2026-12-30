-- What visitors say of an offensive name. A report holds the tree, the words
-- and the time, and nothing about who sent it. It goes with its tree.
CREATE TABLE reports (
  id TEXT PRIMARY KEY,
  tree_id TEXT NOT NULL REFERENCES trees(id) ON DELETE CASCADE,
  reason TEXT NOT NULL,
  created_at INTEGER NOT NULL
);
CREATE INDEX reported ON reports(tree_id, created_at DESC);
