---
status: proposed
date: 2026-11-26
decision-makers: github-mirror owners
---

# ADR-0001: A Forge Provider Port — GitLab Beside GitHub in One Mirror


<!-- toc -->

- [Context and Problem Statement](#context-and-problem-statement)
- [Decision Drivers](#decision-drivers)
- [Considered Options](#considered-options)
- [Decision Outcome](#decision-outcome)
  - [Consequences](#consequences)
  - [Confirmation](#confirmation)
- [Pros and Cons of the Options](#pros-and-cons-of-the-options)
  - [A separate gitlab-mirror gear](#a-separate-gitlab-mirror-gear)
  - [GitLab served through a GitHub-shaped proxy](#gitlab-served-through-a-github-shaped-proxy)
  - [A forge provider port in this gear (chosen)](#a-forge-provider-port-in-this-gear-chosen)
- [More Information](#more-information)
- [Traceability](#traceability)

<!-- /toc -->

**ID**: `cpt-cf-github-mirror-adr-forge-provider-port`

## Context and Problem Statement

The mirror reads GitHub only, and PRD §4.2 lists non-GitHub forges as out of scope. Its
first in-process consumer, Studio, is moving every repository-metadata read behind the mirror
(studio-web#1095), and Studio serves GitLab connections (gitlab.com and self-managed) as well as
GitHub ones. Without a GitLab path in the mirror, Studio keeps a second, unmirrored reader for
GitLab — the very duplication the mirror exists to remove.

Almost everything the mirror does is not GitHub-specific: sessions, claims, the per-tenant queue,
resume, the index-then-refine phases, change gating, completeness verification, the HTTP cache,
the rate-limit admission controller, the tenant-scoped store and the credential binding (#5970).
GitHub enters through one seam: `MirrorWorker` calls `dyn GithubPort`
(`fetch_repository_metadata`, `list_issues`, `list_pull_requests`, `list_commits`, `refine_*`,
`list_metadata`, `list_actions`), and the domain sees only `*Record`s; GitHub's JSON lives in
`infra/github`. Where should a second forge plug in?

## Decision Drivers

* One sync engine: resumability, verification and tenant isolation must not be written twice.
* The SDK reads a consumer already uses (issues, pull requests and their files, comments, commits, workflow runs and jobs, artifacts, releases) should answer for a GitLab repository unchanged, so the consumer has one reader.
* A GitLab project lives in nested groups (`group/sub/project`) on a host the credential names; GitHub's `owner/name` on one configured host is not enough.
* GitLab and GitHub numeric ids overlap; one tenant must hold both without collisions.
* The GitHub-compatible REST surface (PRD §5.8) is a GitHub v3 contract and must not change meaning.
* No consumer may point the gear at an arbitrary host (SSRF).

## Considered Options

* A separate `gitlab-mirror` gear, sharing a crate with this one
* GitLab served through a GitHub-shaped proxy in front of this gear
* A forge provider port in this gear, with GitHub and GitLab adapters

## Decision Outcome

Chosen option: **a forge provider port in this gear**, because the seam already exists and
everything behind it is forge-neutral.

- `GithubPort` becomes `ForgePort`. The cache administration (`clear_cache`, `expire_cache`,
  `cache_size`) and GitHub's quota pools (`rate_limit`) move to their own ports, since a GitLab
  adapter has neither in that shape.
- `RepoRef` and `FetchOptions` carry a `ForgeKind`; `RepoRef.owner` may be a namespace path.
  The shared public-repository cache partition is keyed by forge and host.
- Credential clients are keyed by (forge, API base URL, token hash). `SyncOptions` (SDK) names
  the forge and base URL; the binding keeps them beside `credential_key`. Config lists the hosts a
  sync may name; any other is refused.
- Storage, first step: `gm_repositories`, `gm_repo_sync_status` and `gm_active_syncs` gain
  `forge` and `api_base_url` (migration m0004); a non-GitHub repository's `full_name` is
  host-qualified, so the unique index cannot collide; the GitLab adapter namespaces its numeric ids
  so entity keys cannot collide with GitHub's. A `forge` column in every entity key is left for
  later, when a second non-GitHub forge or a reader of raw ids needs it.
- `infra/gitlab` implements `ForgePort` over GitLab's REST API (no GraphQL): projects,
  issues, merge requests with diffs, commits, approvals and discussions, commits with stats and
  statuses, labels, milestones, releases, branches, tags, pipelines, jobs, job artifacts and
  deployments. It reuses the HTTP cache, `rel=next` pagination and the admission controller, with a
  `RateLimit-*` header parser.
- The GitHub-compatible `/repos/{owner}/{name}` surface stays GitHub-only. GitLab repositories
  are read through `/github-mirror/v1` and the SDK.

### Consequences

* Good, because one engine syncs both forges and the consumer reads both through the same SDK.
* Good, because the refactor is mechanical behind an existing seam, and the GitHub path keeps its tests unchanged.
* Bad, because GitHub-only fields (`node_id`, check runs, GraphQL review threads, `diff_hunk`, `run_attempt`, a workflow file per run) are absent for GitLab and must be optional and documented.
* Bad, because GitLab's reviews are approximate (approvals and the reviewer's requested-changes state, no review bodies), and commit logins are missing (GitLab gives names and e-mails).
* Bad, because namespaced ids show in API answers until entity keys gain a `forge` column.

### Confirmation

* The existing suites pass unchanged after the port refactor (phase 1).
* A recorded gitlab.com project syncs end to end and every SDK read answers for it (phase 5).
* One tenant holds a GitHub and a GitLab repository with overlapping numeric ids, and each read returns only its own rows.
* A sync naming a host outside the configured list is refused before any request leaves the gear.

## Pros and Cons of the Options

### A separate gitlab-mirror gear

* Good, because this gear does not change.
* Bad, because the sync engine, verification, cache, admission and storage would be copied or extracted into a shared crate first — a larger refactor than the port.
* Bad, because a consumer would read two SDKs with two sets of models.

### GitLab served through a GitHub-shaped proxy

* Good, because no mirror code changes.
* Bad, because nested groups, self-managed hosts and GitLab-only shapes (discussions, pipelines) do not fit GitHub's URLs, and every GitHub-only field would be faked.
* Bad, because rate limits and caching would be judged on the proxy's answers, not GitLab's.

### A forge provider port in this gear (chosen)

* Good, because the seam exists and the engine behind it is forge-neutral.
* Neutral, because the gear's name says GitHub; a rename (as #4529 did once) can follow if wanted.
* Bad, because the domain records carry a few GitHub concepts that become optional.

## More Information

Phases, each its own PR:

1. Port refactor, behaviour unchanged; migration m0004.
2. `infra/gitlab`: issues, merge requests and discussions; then commits; then pipelines and jobs; then releases and metadata.
3. Nested-group identity in validation, the service and a path-safe REST route.
4. Self-managed hosts per credential, with the host allow-list.
5. Verification counts and conversations from discussions; the field-mapping tables in DESIGN; end-to-end tests against a recorded gitlab.com project.

Builds on #5970 (credential per sync). Proposal: constructorfabric/gears-rust#6148.

## Traceability

- **PRD**: [PRD.md](../PRD.md) §4.2 (scope), §5.2 (entity coverage), §5.8 (GitHub-compatible surface)
- **DESIGN**: [DESIGN.md](../DESIGN.md) §2.2 (GitHub credentials), §3.3 (ports)
