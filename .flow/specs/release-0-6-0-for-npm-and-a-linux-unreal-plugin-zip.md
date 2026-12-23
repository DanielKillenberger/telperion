---
id: release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip
title: Release 0.6.0 for npm and a Linux Unreal plugin zip
after: [ue5-motion-vectors-autumn-shedding-flower-stalks-and-async, cherry-flowers-that-hold-up-close]
---

# Release 0.6.0 for npm and a Linux Unreal plugin zip

## Goal

People who install Telperion get what master has. `telperion` on npm, which carries the three.js adapter as `telperion/three`, moves from 0.5.0 to 0.6.0, and the Unreal 5.9 plugin gets its first ready-to-use download, a Linux zip on a GitHub release with the same version.

Owner, 22 Dec 2026: "we should have the three js and UE packages updated", and on platforms: "Linux zip now, Windows as a follow-up".

**Changed on 23 Dec 2026.** Owner: "let's just make that version 1.0 and make sure it's stunning 1.0 release". There is no 0.6.0. This spec now prepares that release on master and publishes nothing. R1 and R7 move to `telperion-1-0` (its R6 and R7), R8 to R10 below are new.

## Checked (host, 22 Dec 2026, master at `a67eae2e5`)

- npm `latest` is 0.5.0, published 13 Dec 2026. 82 merged pull requests since, #222 to #314.
- `.github/workflows/release.yml` publishes to npm by itself when a green Tests run on a master push finds a `package.json` version npm does not have, and pushes the tag `v<version>`. Merging the version bump is therefore the publish step.
- The repository has tags up to v0.5.0 and no GitHub releases.
- `Telperion.uplugin` says VersionName 0.1.0, Version 1, IsBetaVersion true. No workflow builds the plugin for Windows or macOS.
- `docs/unreal-plugin.md` section 3 has the staging steps and the `RunUAT.sh BuildPlugin` command.
- CHANGELOG's Unreleased section says it covers #255 to #268 only.

Not checked: whether the packaged plugin loads in a project on a machine without this repository or a Rust toolchain. R3 settles it.

## Acceptance Criteria

- **R1 Version.** (Moved to `telperion-1-0`, 23 Dec 2026.) `package.json`, its lockfile and the plugin's `VersionName` say 0.6.0, and the plugin's integer `Version` goes up by one. The plugin stays marked beta.
- **R2 npm package.** The package check and `npm run test:dist` pass. The packed tarball, installed into an empty project outside the repository, grows a tree and draws it through `telperion/three` with Three.js 0.187.
- **R3 Unreal zip.** `Telperion-0.6.0-UE5.9-Linux.zip` is built from the release commit with `BuildPlugin`, holds the plugin, its cooked default materials, `libtelperion_ffi.so` and the licence, and holds no absolute path of the build machine that the plugin needs to run. Unpacked into a new, empty UE 5.9 project with `TELPERION_REPO_ROOT` and `LD_LIBRARY_PATH` unset, it loads, grows a tree, and a still of that tree is looked at. The packaged project cooks without an error.
- **R4 Repeatable.** One checked-in script makes the zip and its sha256 from a commit, so the next release does not repeat hand steps.
- **R5 Changelog.** (Replaced by R9.) CHANGELOG has a 0.6.0 section covering every user-facing merge since 0.5.0, grouped as before, with any breaking change and how to migrate named first. The Unreleased section is empty again.
- **R6 README, landing page and Unreal docs.** (Replaced by R10.) They describe the released state, name the Unreal zip and how to install it, and say Linux only, beta, Unreal 5.9. They claim nothing about three.js materials it does not draw: the adapter uses simpler Three.js materials than Studio and Unreal. The wording is "parameters", never "dials".
- **R7 Release.** (Moved to `telperion-1-0`, 23 Dec 2026.) After the owner approves the merge: npm shows 0.6.0 as `latest` with provenance, the tag v0.6.0 names the merged commit, and a GitHub release v0.6.0 on that tag carries the notes, the zip built from that same commit and its sha256. The zip is downloaded again from the release and its hash compared.
- **R8 Nothing is published.** `package.json`, its lockfile and the plugin descriptor carry master's versions (0.5.0 and 0.1.0), so the merge starts no npm publish, no tag and no GitHub release. Shown from `release.yml` and npm.
- **R9 Changelog and migration.** The changelog covers every user-facing merge since 0.5.0 under "Unreleased", with breaking changes first. The migration guide goes from 0.5.0 to 1.0.
- **R10 Docs true on merge day.** README, Unreal docs and Studio's export dialog say that npm has 0.5.0, that the plugin is built from the repository for now, and that 1.0 brings the zip. They claim no material that three.js does not draw. The wording is "parameters", never "dials".

## Boundaries

- No generator, renderer or plugin behaviour changes. A fault found while packaging that needs one goes to the host.
- Windows is its own parked spec, `windows-build-of-the-unreal-plugin`. macOS, the Fab marketplace, and bringing Studio's bark and leaf materials to three.js are out of scope.
- No announcement is posted anywhere.

## Decision Context

- Prepare the release now, and release only after five more changes are on master: phone (#317), pine (#318), `pushing-moves-branches-not-only-twigs`, `bark-relief-that-is-clean-close-and-lasts-with-distance` and `flower-stalks-and-cups-in-their-own-colour`. The pull request stays a draft until then and until the owner approves (owner, 23 Dec 2026).
- That plan and the draft status ended with the change to 1.0: this pull request publishes nothing and does not wait for the release (host, 23 Dec 2026).
- The zip in the evidence was built when both versions said 0.6.0. The script refuses a commit whose two versions differ, so it makes no zip from master until 1.0 sets both. That stop stays. The plugin's integer `Version` goes up then too.
- One version number for both packages, so a user can match them (host, 22 Dec 2026).
- (Now for `telperion-1-0`.) The merge that changes the version publishes to npm and cannot be cleanly undone, so it needs the owner's word for this pull request; no approval for another pull request covers it.
- This spec takes in the README, CHANGELOG and landing page follow-up planned after #314 and the Unreal pull request.

## Open Questions

None.
