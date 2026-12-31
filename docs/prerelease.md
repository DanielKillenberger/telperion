# Prerelease

A prerelease puts a branch's package on npm under the dist-tag `next`, so a
consumer such as killenberger.com can install and test it before the
release. It is published only when the owner asks, by dispatching
`.github/workflows/release.yml`, which then runs only its `prerelease`
job; nothing publishes one on a push or on a schedule. The released
package is unchanged: `release.yml` still publishes it from a green master
Tests run, under `latest`, and then makes the version's GitHub release
page ("A release's page" below). A prerelease gets no page.

## Refresh the README before a release

After raising the package version, update the README's version, counts and
install lines. Follow [the build setup](development.md) and install
ImageMagick. With the current checkout's Wasm modules, Playwright Chromium
and a Linux WebGPU device, run `npm run readme:draw`. It renders the close-ups
with the native example and captures the three.js forest and Tree Studio.
Commit the pictures and `docs/readme/gallery.json` together. Keep the same
file names on master so older npm pages still show pictures.

**Check by eye.** Read the rendered page in light and dark themes at desktop
width and at 390 px. Use the checkout's images while reviewing a branch.
Look for a clear crown, legible details, a working path from the first screen
to a tree and instructions that still match Studio and the Unreal plugin.

Run `npm run build` and `npm run test:readme`. The shared package action
does this before the Tests run packs a release and before a dispatch adds
its temporary next suffix. It tries each block with a local tarball in an
empty folder and checks for a nonblank frame in software WebGL. It checks
figures against the build, checks repository files and headings locally
and refuses a public link that returns 404 or 410. A site that cannot
answer after two requests gets a warning.

## Publishing one

```sh
gh workflow run release.yml -r <branch>                 # publish the branch's tip
gh workflow run release.yml -r <branch> -f dry_run=true # pack and list it, publish nothing
```

Or, from the Actions tab, open Release, choose Run workflow, pick the
branch and tick dry run if wanted. The release branch is the usual choice.

GitHub dispatches a workflow only when its file is on the default branch,
so `release.yml` with its dispatch trigger has to be on `master` before
the first run; until then `gh workflow run` cannot dispatch it.

The job checks out the commit it was dispatched on (the branch's tip), so
the provenance names the commit that was built. It builds the package
through the package job's own build (`.github/actions/package`: the pinned
toolchain, `npm run build` and the artifact-size check), then sets the
version, packs the tarball, lists its files and runs
`npm publish --tag next --provenance` on it. A dry run runs the same
command with `--dry-run`.

## The version

`<package.json version>-next.<YYYYMMDD>.<short sha>`, for example
`0.2.0-next.20261024.dc42612`: the branch's version, the UTC date of the run
and the commit's seven-character hash. It is set in the job only and never
committed. The job refuses before publishing when the version has no
`-next.` suffix, when the tag is not `next`, or when the version is already
on npm, which is what a second run at the same commit on the same day finds.
A hash of digits only with a leading zero is not valid semver, and that run
fails at the version step; a later commit publishes.

`next` names the newest prerelease, whatever its version. When the branch's
version is already released, the prerelease sorts below it
(`0.2.0-next.…` precedes `0.2.0`), so `next` can trail `latest`.

## Installing it

```sh
npm install telperion@next                          # the newest prerelease
npm install telperion@0.2.0-next.20261024.dc42612   # one exact prerelease
```

The run's log lists the version it published, and
`npm view telperion dist-tags` shows what `next` points at.

## Going back

```sh
npm install telperion@latest   # the released version
npm install telperion@0.1.4    # or an exact one
```

`npm dist-tag rm telperion next` takes the `next` tag off npm; it is
optional, since nothing installs `next` unless it asks for it.

## A release's page

After a release is on npm, `release.yml` makes its GitHub release page.
The text comes from `CHANGELOG.md` by itself: the opening of the version's
section, which is what stands between its date and its first `###` heading,
or the whole section when it has none. Before it goes the install line, with
the three.js version the README names, and after it a link to all changes.
Write the opening for somebody who decides whether to update.

`node scripts/release-page.mjs` prints the page for the version in
`package.json`. The `package` job of the Tests run does the same and shows
the page in the run's summary; it is red when the version has no section or
an empty opening, so the pull request that raises the version is refused
rather than the release.

When the publish went through and the page did not, run the failed Release
run again: it finds the version on npm and its tag on the tested commit, and
makes the page alone. It never changes a page that is there, so a correction
made by hand on GitHub stays.

## Authentication

The prerelease publishes through npm trusted publishing, as the release
does: the job's OIDC token (`id-token: write`, npm 11.5.1 or later) under
the trusted publisher configured on npmjs.com for this repository and
`release.yml`. That is why the prerelease is a job of `release.yml` and not
a workflow of its own: the trusted publisher names one workflow file. No
npm token is stored, and no secret needs adding.
