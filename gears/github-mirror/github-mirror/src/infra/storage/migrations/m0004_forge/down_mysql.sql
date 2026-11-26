ALTER TABLE gm_active_syncs DROP COLUMN api_base_url;

ALTER TABLE gm_active_syncs DROP COLUMN forge;

ALTER TABLE gm_repo_sync_status DROP COLUMN api_base_url;

ALTER TABLE gm_repo_sync_status DROP COLUMN forge;

ALTER TABLE gm_repositories DROP COLUMN api_base_url;

ALTER TABLE gm_repositories DROP COLUMN forge;
