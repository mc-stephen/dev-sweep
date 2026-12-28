// Single place to update the umbrella name, repository links, and legal date.
// Replace the placeholder GitHub URL before publishing.
const REPO_URL = 'https://github.com/your-username/dev_sweep';

export const SITE = {
  name: 'dev_sweep',
  project: 'sweep_box',
  version: 'v0.1.0',
  tagline: 'Small tools for clean workspaces.',
  description:
    'dev_sweep builds small, focused developer tools. Meet sweep_box, a calm desktop cleaner for build artifacts.',
  githubRepo: REPO_URL,
  license: 'MIT',
  year: 2026,
  updated: 'December 28, 2026',
} as const;

export const github = {
  repo: REPO_URL,
  issues: `${REPO_URL}/issues`,
  newIssue: `${REPO_URL}/issues/new`,
  license: `${REPO_URL}/blob/main/LICENSE`,
  security: `${REPO_URL}/security/advisories/new`,
} as const;
