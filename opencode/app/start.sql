-- Startwerte für OpenCode Desktop 2.7.0: Kolk-Farben, dunkle Ansicht, keine Begrüßung und kein Importhinweis.
-- Aufbau wie in der Datenbank der App selbst. Kolk legt sie nur an, wenn es noch keine gibt.
PRAGMA journal_mode=WAL;
CREATE TABLE boot (id INTEGER PRIMARY KEY, data BLOB NOT NULL);
CREATE TABLE journal (id INTEGER PRIMARY KEY, data BLOB NOT NULL);
CREATE TABLE journal_meta (id INTEGER PRIMARY KEY, location BLOB NOT NULL);
CREATE TABLE draft_rev (key TEXT PRIMARY KEY, rev INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE migration (id TEXT PRIMARY KEY, time_completed INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE state (name TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY (name, key)) WITHOUT ROWID;
CREATE TABLE blob (id TEXT PRIMARY KEY, data BLOB NOT NULL, touched_at INTEGER NOT NULL DEFAULT 0);
CREATE INDEX blob_by_touch ON blob(touched_at);
CREATE TABLE plugin (id TEXT PRIMARY KEY, enabled INTEGER NOT NULL DEFAULT 1, manifest TEXT, revision TEXT) WITHOUT ROWID;
CREATE TABLE plugin_trust (id TEXT PRIMARY KEY, sha256 TEXT NOT NULL, trusted_at INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE window_state (id TEXT PRIMARY KEY, x INTEGER, y INTEGER, width INTEGER NOT NULL, height INTEGER NOT NULL, maximized INTEGER NOT NULL DEFAULT 0, full_screen INTEGER NOT NULL DEFAULT 0, display_x INTEGER, display_y INTEGER, display_w INTEGER, display_h INTEGER, updated_at INTEGER NOT NULL) WITHOUT ROWID;
CREATE TABLE outbox (server TEXT NOT NULL, id TEXT NOT NULL, seq INTEGER NOT NULL, session TEXT NOT NULL, state TEXT NOT NULL, operation_json TEXT NOT NULL, draft_json TEXT NOT NULL, prompt_json TEXT, attachment_blobs_json TEXT NOT NULL DEFAULT '[]', paths_json TEXT NOT NULL DEFAULT '[]', inbox INTEGER NOT NULL DEFAULT 0, why TEXT NOT NULL DEFAULT '', after_check TEXT, restored INTEGER NOT NULL DEFAULT 0, durable INTEGER NOT NULL DEFAULT 1, legacy_json TEXT, updated_at INTEGER NOT NULL, PRIMARY KEY (server, id)) WITHOUT ROWID;
CREATE TABLE session_preview (server TEXT NOT NULL, session TEXT NOT NULL, updated_at INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY (server, session));
CREATE TABLE cache (key TEXT PRIMARY KEY, version INTEGER NOT NULL, data BLOB NOT NULL, touched_at INTEGER NOT NULL);
CREATE TABLE "document" (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);
PRAGMA application_id=3;
PRAGMA user_version=131327;
INSERT INTO migration VALUES('20261111000000_rune-storage',0);
INSERT INTO state VALUES('opencode.global.dat','rune.settings','{"theme": "kolk-app", "appearance": "dark", "backgroundNoticeShown": true, "chatgptPlanWelcomeSeen": true, "foldUserMessagesDefaultOn": true}',0);
INSERT INTO state VALUES('plugin.browser','preferences','{"welcomed":true}',0);
INSERT INTO state VALUES('opencode.settings','firstLaunchOnboardingComplete','true',0);
