# Working on Bodima.lk

## Start with one issue

Update your copy of main and create a short branch. For example, for KAN-87
you could use the following commands.

```sh
git switch main
git pull --ff-only origin main
git switch -c feat/KAN-87-sessions
```

Use a branch for each reviewable change. Agree on shared API fields, database
keys and migration order with the other owners before changing them.

## Keep local settings local

Use [the environment template](.env.example) for variable names. Set both
values in the server process environment for live authentication. The Rust
server does not load `.env.local` automatically. The health check and Rust
tests work without credentials. Keep example values blank and explain new
names in comments. Never put a secret in browser code.

Use synthetic data. Leave private identity documents, database dumps, tokens
and screenshots containing personal information out of commits and PRs.

## Commit and check your work

Run the [component checks](backend/tests/README.md) for the files you changed.
For assisted changes, follow the [agent guide](AGENTS.md). Stage only related
files. Write a short subject that says what changed.
Put the issue key in the commit body if it isn't in the subject.

```sh
git diff --cached
git diff --cached --check
python .github/scripts/check_repository.py
git commit -m "check expired sessions before loading a profile" -m "KAN-87"
git push -u origin HEAD
```

The repository check uses Python 3.10+ and Git. It reads the Git index, so
stage new files first. It checks filenames and blank example values. It
cannot detect every credential. Run the relevant component tests as well.

## Review and merge

- Put the Jira key in the PR title and link the PR from the issue.
- Include the checks you ran and anything you couldn't test. Leave incomplete
  integration work in draft and name the missing dependency.
- Ask another contributor to review. For changes to workflows, permissions,
  secrets or migrations, include a maintainer familiar with that area.
- Wait for approval, passing checks and resolved discussions. Update the branch
  if main has moved. Use a merge commit to preserve the individual commits.
- Enable auto-merge only after main enforces those rules. Until then a
  maintainer should verify them manually. Delete the branch after merging.

Merging does not deploy the application. Production credentials belong in
a protected deployment environment with separate approval.
