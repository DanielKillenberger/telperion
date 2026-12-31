---
id: the-readme-shows-the-release
title: The README shows the release
after: [release-0-8-0-is-rehearsed, a-release-gets-its-github-page-by-itself]
---

## Goal

Show a new visitor what grows in Telperion and get a tree on their screen in minutes. Keep the instructions and pictures true when the package changes.

## Acceptance Criteria

- **R1** Open with a fresh engine picture and a sentence. Give short paths to three.js, a forest, a cut, Unreal, Studio and MCP, the limits, documentation and licence. Move the reference into docs and account for every section.
- **R2** Draw shipped trees with one command. Check the pictures at GitHub width and on phones in both themes. Keep the media under 12 MB and out of npm.
- **R3** Before publication, run every example against the built package. Reject stale versions, figures, links and pictures. Prove the failures and put the visual check in the release guide.

## Boundaries

No engine, version or publishing changes. No new tree traits or species. The owner sees the draft before merge.

## Decision Context

The owner chose Astra for the rewrite and checks on 31 Dec 2026. The package test compiles examples linked from the import table. The Node smoke exercises the API separately. Neither runs the pasted browser page.
The shared package action covers the master artifact and a dispatch before its temporary suffix. The host agreed to check master URLs against the checkout and refuse 404 or 410 from other pages. A site that cannot answer twice gets a warning. The Studio picture shows a tree, with the controls explained in the text.

## Outcome

On 0.8.0, `npm run readme:draw` made four WebPs totalling 1,381,456 bytes. Inspected the pictures at 832, 358 and 343 px in light and dark GitHub styles. The live Use page still has nine import rows and leads to the first example. Its only edit is a comment.

`npm run test:readme` installed the local build in an empty project. It drew the oak with 8,974 leaves, the forest and the cut in software WebGL. No pictures entered the package. Separate runs rejected 18,974 leaves, a missing forest method and a blank canvas. The import guide compiled in both TypeScript modes. The 109 focused checks across readme, ci-key, release-page, release-workflow and sight included stale versions, extra commands and fences, missing files and headings, changed pictures and dead links.

The old line-of-sight test failed because it compared the guide to a removed copy in the README. It now runs the guide directly and still checks the occlusion behind the birches.

## Friction

- Local scratch redirection and a stopped link cost a minute. Creating fresh files and resuming the build sufficed.
- A shared card turn took over four minutes. Short turns help. The release check uses software rendering.
- Vite moved the module away from its Wasm file. The example excludes it from prebundling and tests a cold start.
- Software rendering redrew the oak continuously. The example now draws on changes.
- Studio needed its Light panel opened and its first picture drawn. The command opens the panel and waits for More like this to become available.
