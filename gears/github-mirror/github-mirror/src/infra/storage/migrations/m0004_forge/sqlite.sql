ALTER TABLE gm_repositories ADD COLUMN forge TEXT NOT NULL DEFAULT 'github';

ALTER TABLE gm_repositories ADD COLUMN api_base_url TEXT;

ALTER TABLE gm_repo_sync_status ADD COLUMN forge TEXT NOT NULL DEFAULT 'github';

ALTER TABLE gm_repo_sync_status ADD COLUMN api_base_url TEXT;

ALTER TABLE gm_active_syncs ADD COLUMN forge TEXT NOT NULL DEFAULT 'github';

ALTER TABLE gm_active_syncs ADD COLUMN api_base_url TEXT;
