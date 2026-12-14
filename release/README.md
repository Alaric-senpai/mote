// SPDX-License-Identifier: GPL-3.0-or-later

# Releasing Mote

Releases are cut from `main` after an approved pull request from `dev`
carrying the release tag. The full procedure lives in `AGENTS.md`
Section 12 and is summarised here for operators.

1. On `dev`, run `cargo xtask release prepare X.Y.Z`, finish
   `release-notes/vX.Y.Z.md`, and commit with sign-off.
2. Sign and push the tag `vX.Y.Z` on `dev`.
3. The release-candidate workflow validates the tag, runs the full
   checks and a packaging dry run, then opens the pull request to
   `main`. The owner reviews and merges it.
4. The release workflow builds, signs and publishes the GitHub
   Release with `release-notes/vX.Y.Z.md` as the body.

Release notes describe what changed for users in that release.
`CHANGELOG.md` is the running history of all releases.
