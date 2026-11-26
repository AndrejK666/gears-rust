ALTER TABLE gm_repositories ADD COLUMN forge VARCHAR(16) NOT NULL DEFAULT 'github';

ALTER TABLE gm_repositories ADD COLUMN api_base_url VARCHAR(512);

ALTER TABLE gm_repo_sync_status ADD COLUMN forge VARCHAR(16) NOT NULL DEFAULT 'github';

ALTER TABLE gm_repo_sync_status ADD COLUMN api_base_url VARCHAR(512);

ALTER TABLE gm_active_syncs ADD COLUMN forge VARCHAR(16) NOT NULL DEFAULT 'github';

ALTER TABLE gm_active_syncs ADD COLUMN api_base_url VARCHAR(512);
