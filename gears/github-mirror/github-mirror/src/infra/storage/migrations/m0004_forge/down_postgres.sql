ALTER TABLE gm_active_syncs DROP COLUMN IF EXISTS api_base_url;

ALTER TABLE gm_active_syncs DROP COLUMN IF EXISTS forge;

ALTER TABLE gm_repo_sync_status DROP COLUMN IF EXISTS api_base_url;

ALTER TABLE gm_repo_sync_status DROP COLUMN IF EXISTS forge;

ALTER TABLE gm_repositories DROP COLUMN IF EXISTS api_base_url;

ALTER TABLE gm_repositories DROP COLUMN IF EXISTS forge;
