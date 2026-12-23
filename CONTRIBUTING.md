# Contributing

Thanks for your interest in contributing. This project is part of an active development portfolio; APIs and behavior may change between releases. Issues and PRs are welcome.

## Finding and claiming work

- Start with the [`good first issue` list](https://github.com/neul-labs/rpytest/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22). Each one names the files involved and has a **Done when** section, so you know when the PR is finished. `help wanted` issues are larger; `agent-ready` ones are precise enough for a coding agent to pick up from the issue alone.
- Compatibility gaps with pytest make some of the best first issues: if something behaves differently from pytest, open an issue with the command, what pytest does and what rpytest does.
- **To claim an issue, comment "I'd like to take this".** It is yours for 7 days. If there is no PR or update by then, anyone else may take it. Ask in the issue if you need more time or get stuck.
- One issue per pull request. Link it with `Fixes #N`, say how you tested it, and run the checks CI runs (listed in `AGENTS.md`) before pushing. Bug fixes need a test that failed before the fix.
- Small PRs are reviewed quickly. The organization-wide guide is [neul-labs/.github CONTRIBUTING.md](https://github.com/neul-labs/.github/blob/main/CONTRIBUTING.md).
- Once a PR of yours is merged, you can list yourself in [neul-labs/talent](https://github.com/neul-labs/talent), a directory that links your merged work for people hiring Rust and Python engineers.

## Reporting issues

When opening an issue, please include:

- The version (or commit) you're on
- Your platform / language runtime version
- A minimal reproduction
- What you expected vs. what happened

If you have a fix or workaround, mention it — even partial information helps.

## Pull requests

1. **Fork** the repository and create a feature branch from `main`.
2. **Make focused changes**: keep each PR scoped to one logical change.
3. **Add tests** for new behavior or bug fixes when there's a reasonable place to put them.
4. **Run existing tests** locally and ensure they pass.
5. **Write a clear commit message** that explains *why* the change is needed, not just *what* changed.
6. **Open a PR** with a description that covers motivation, approach, and any tradeoffs.

Smaller, well-described PRs are merged faster than large multi-purpose ones.

## Code style

- Match the existing style in the file you're editing.
- If the repo has a formatter or linter configured (`rustfmt`, `black`, `prettier`, etc.), run it before pushing.
- Add type annotations where the language supports them.
- Avoid drive-by reformatting unrelated code in the same PR.

## Tests

- Add tests for new behavior when there's a reasonable place to put them.
- Update tests that the change breaks rather than deleting them; if behavior is genuinely deprecated, document why in the PR.

## Documentation

- Update the README or docs site (`documentation/`) when public behavior changes.
- New features that are reachable from the public API need at least a one-paragraph note.

## Areas that need help

- Documentation polish and missing examples
- Test coverage on edge cases
- Platform-specific bug reports
- Real-world usage notes

## Releasing

Maintainers only. Add the release's entries under a new `## [X.Y.Z] - YYYY-MM-DD` heading in `CHANGELOG.md` (and the docs changelog page), bump the package versions, and merge that to `main`.
Then tag the merge commit `vX.Y.Z` and push the tag (`git tag vX.Y.Z && git push origin vX.Y.Z`).
The release workflow builds the binaries, creates the GitHub Release with that `CHANGELOG.md` section as its notes, and publishes to PyPI, crates.io, npm and Homebrew. It stops before releasing if `CHANGELOG.md` has no section for the tag.

## Code of conduct

This project follows the [Neul Labs code of conduct](CODE_OF_CONDUCT.md).

## Questions

Open an issue tagged `question` if you're unsure about:

- Whether a contribution is in scope
- How to set up the development environment
- Architecture or design decisions
- Whether a feature is planned

For security matters, report privately through [Report a vulnerability](https://github.com/neul-labs/rpytest/security/advisories/new). For everything else, open an issue or start a discussion.

## Roadmap, labels and mentorship

- All open work for this project is on the Neul Labs roadmap board: https://github.com/orgs/neul-labs/projects/1
- `good first issue` marks small, self-contained tasks; `help wanted` marks work the maintainers would welcome; `agent-ready` marks issues that name the files involved and have "Done when" criteria, so a coding agent can pick them up.
- Comment "I'd like to take this" on an issue to claim it; the claim lapses after 7 days without a PR or update.
- `AGENTS.md` in this repository lists the build, test and lint commands and the project layout.
- Ask questions in this repository's Discussions (Q&A category).
- If you'd like ongoing guidance while contributing, see the [Open Source Mentorship Programme](https://github.com/orgs/neul-labs/discussions/1).
- The organization-wide guide is at https://github.com/neul-labs/.github/blob/main/CONTRIBUTING.md and the code of conduct at https://github.com/neul-labs/.github/blob/main/CODE_OF_CONDUCT.md.
