# Contributing to Nonsible

Thanks for considering a contribution.

## Before opening a PR

- Open an issue first for large features or behavior changes.
- Keep PRs focused. Avoid unrelated refactors.
- Update documentation when behavior, flags, workflows, or examples change.
- Add or update tests for behavior changes.

## Local validation

Run these commands before sending a PR:

```bash
cargo test --locked
```

Use the locked test run to match CI.

If `rustfmt` is available locally, also run:

```bash
cargo fmt --all --check
```

## Style guidelines

- Prefer small, explicit functions.
- Reuse existing helpers instead of duplicating SSH or YAML logic.
- Keep task semantics predictable across interactive and unattended modes.
- Avoid logging secrets or sudo passwords.

## Pull requests

- Describe the problem and the chosen approach.
- Mention any trade-offs, especially around SSH behavior and compatibility.
- Include example YAML changes when relevant.

## Security-sensitive changes

If your change affects authentication, SSH behavior, sudo handling, or secrets, mention it clearly in the PR description.
