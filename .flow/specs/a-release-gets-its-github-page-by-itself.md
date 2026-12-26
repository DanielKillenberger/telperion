---
id: a-release-gets-its-github-page-by-itself
title: A release gets its GitHub page by itself
---

## Goal

Every version on npm has its GitHub release page without anybody making it. `release.yml` publishes to npm and pushes the tag, but nobody made the page: 0.6.2 stood on npm without one until it was noticed.

Owner, asked for on 26 Dec 2026.

## Acceptance Criteria

- **R1:** After `npm publish` succeeds, `release.yml` makes the GitHub release for the version's tag with `gh release create`, titled with the version and marked as the latest.
- **R2:** The text comes from `CHANGELOG.md` alone: the install line with the three.js version the README names, then the opening of the version's section (from its date to its first `###`, or the whole section when it has none), then a link to all changes at that tag. Relative links are absolute at that tag.
- **R3:** It is safe to run again. A version that is on npm without a page gets its page when its tag names the tested commit. A page that is there is never changed. A prerelease never gets one.
- **R4:** A version whose section is missing or has an empty opening is refused in the package check on the pull request, not after npm has it.
- **R5:** Tests hold the text on the real sections of 0.6.1 and 0.6.2, and the four cases (new, on npm without a page, on npm with one, prerelease) with npm, gh and git faked.
- **R6:** The documents that describe releasing say so.

## Boundaries

- No new permission, secret, action or token.
- Who may publish and the checks before publishing stay as they are.
- No real release or tag is made, changed or removed while testing.

## Decision Context

- **The page comes after the publish,** so it never stands for a version npm does not have. When only the page fails, the run is red and running it again makes the page alone.
- **An older version is not marked as the latest.** The run of an old version may be started again after a newer one is out. `--latest` is therefore true only when npm's latest is not above the version.
- **The four cases run the workflow's own steps.** The test takes the scripts and conditions of the publish job from `release.yml` and runs them with an `npm`, a `gh` and a `git` that answer from a folder of the test's own.
- **The node suite's key holds `release.yml`, the page's script and both release tests,** so a change to them runs the tests. `CHANGELOG.md` is not in it: an edit to an old section would start the suite for nothing, and the package check, which has no receipt, reads the section that ships.
- The script is read from the tested commit. A commit from before this change has none: running its release again would stop at the page with nothing written, and only where its page is missing.

## Open Questions

None.
