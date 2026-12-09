-- The first public API key, made before the server could mint one itself (2026-12-09).
-- Only the SHA-256 of the key is stored here, like every row in api_keys; the key was handed
-- to its holder directly. Revoke it like any other key (DELETE /api/editor/keys/{id}).
INSERT INTO api_keys (name, scope, prefix, key_hash, created_at)
VALUES ('First partner key', 'data', 'act_6d05df7b', '0580339bf87df56d18c99db006728d327e1a182d7273bbf3cec04ea2e7983a89', '2026-12-09T10:15:00Z');
