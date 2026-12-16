---
id: live-library-and-tree-space-map
title: Live-Updating Library, Batch MCP Seeding & Library-Backed 2D Tree-Space Explorer
after: [public-tree-library, studio-tree-space-explorer, studio-remote-mcp-bridge]
---

## Goal

Let the owner film a 500-species timelapse into an empty local Library and then explore every species on one continuous 2D map (owner, 15 Dec 2026: "Other engines ship templates. Telperion is a continuous tree space you can explore for whatever tree you want."). Today the Library reads `/api/trees` only on open and search, a publish is held to 5 an hour whoever sends it, and the Explorer blends only the built-in presets.

## Acceptance Criteria

- **R1 Live Library.** `GET /api/trees/summary` answers `{ total, latestCreatedAt, revision }` from one query over published rows. The open Library shows a species counter (`0 species`, `1 species`, `500 species`), checks the summary about every 1.5 s while the page is visible and at once on a same-origin `BroadcastChannel` publish, and fetches only the cards newer than its newest (`since=`), prepending them with an entrance transition and without replacing cards already shown. A count that falls reloads the first page. A reachable Library holding no species says so and that it is waiting; a search with no match still says "No matching trees."
- **R2 Trusted batch publishing.** `POST /api/trees` skips Turnstile and the 5 an hour and 20 a day limits only for a bearer token equal to `ADMIN_TOKEN`, compared in constant time, or for a loopback host with `LOCAL_DEV=true` and `TELPERION_LOCAL_BATCH_PUBLISH=1`. A wrong bearer is refused 401; the local flag on any other host changes nothing. Every trusted publish still passes the family, revision, 32 KiB, 60 KiB WebP and storage-cap checks. `DELETE /api/admin/trees` empties the Library on a loopback `LOCAL_DEV` host only, for the same two credentials. `scripts/mcp-seed-library.mjs` publishes species files (`.json` submissions, library rows or bare tune families; `.values` rows over a named preset) with `--delay-ms` pacing, draws a missing portrait once and keeps it beside the file, and offers `--reset-local` and `--synthetic N`. Studio's MCP `publish_to_library` publishes repeatedly through the same local path.
- **R3 Space Map.** The line and triangle keep working and their pickers offer every loaded Library species beside the built-ins. A third mode places every species on a fixed plane (crown habit across, apical control up) computed from named catalogue rows, so a dot never moves when another species lands. Pressing or dragging anywhere blends the three nearest species with weights that change continuously across the plane everywhere except at the isolated points equally far from the three nearest species and the fourth, where no three-species blend can be continuous (by symmetry) and the three share equally (host, 16 Dec 2026, on review finding F4: the three-corner `a,b,c,w` contract stays); pressing on a dot gives that species alone, and species sharing a spot count as one place, read as its first species under a free point, and take turns under repeated presses, so a shared spot adds no further ties; pressing a dot snaps to it and names it with its two axis readings; arrows nudge. Labels never overlap at 8, 50 or 500 species and the rest appear on hover. "Edit in Studio" moves the point into the dials. New Library species appear on the map as they land.
- **R4 Proof.** Vitest covers R1 merging and polling, R2's refusals, and R3's projection, weights and labels at 8, 50 and 500 species. `npm test`, `npm run typecheck` and the site build pass. Screenshots at 1280×900 and 390×844 show the empty Library, a populated live Library and the map under a 100 to 500 species stress set, with no horizontal overflow and no console errors. Cross-family review reaches SHIP.

## Boundaries

Studio, `functions/`, `library/`, `workers/mcp/` and `scripts/` only. No change under `crates/`, no generator, renderer or preset change, no release and no production deploy.

## Decision Context

Checked against origin/master 929bdacd. The existing admin check in `functions/api/[[path]].ts` compares with `!==`; both admin paths move to one constant-time comparison of SHA-256 digests. The browser cannot hold the admin token (the bundle test forbids it), so the MCP path through the Studio tab rests on the local flag and the script may use either credential. The reset refuses production even with the token: emptying the public Library is not something a leaked token should be able to do.

The plane is fixed rather than a PCA so the timelapse's dots stay put: a PCA turns and rescales each time a species lands. Across uses twig droop (`twigDroopHi`, `twigDroopLo`) and lateral elevation (`lateralAngleTarget`); up uses `apicalControl`, `sympodialAbort` and `whorlStrength`. On the twelve built-ins the two readings span 0.10 to 0.73 and 0.19 to 0.86 (measured 15 Dec 2026). Map weights are inverse squared distance over the three nearest dots, tapered to zero at the fourth, so a dot entering or leaving the three does so at weight zero. The three nearest become the triangle's A, B and C, strongest first, which keeps the weights overlay, the trait list and the `/blend` link working unchanged.

Library families reach the map through `GET /api/trees?families=1`, are hydrated like `libraryTree` does and held to `validateFamily`; one that fails is left off the map. [inferred] The map's point is session state and is not in the URL, since the tree at a point changes as species land; the `/blend` link carries the three species and weights, which is the tree on screen. [inferred] Hover names the nearest species without growing a tree; press and drag blend.

`.values` files state rows off core's default family, which no JavaScript reads; the script applies them over a named preset (`--base`, `ordinary` unless given) and says so. A tune iteration's `family.json` is the exact point.

## Open Questions

None.
