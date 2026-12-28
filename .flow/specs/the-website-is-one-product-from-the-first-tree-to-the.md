---
id: the-website-is-one-product-from-the-first-tree-to-the
title: The website is one product, from the first tree to the landscape
---

## Goal

The owner, 27 Dec 2026: "overhaul the entire web ui. Tie everything together in a way that makes sense. … make this UI/UX absolutely AAA in terms of usability and looks. Also make the landscape scene nicely integrated. (you can remove the grove). we'll update the landscape to also get the triple a treatment later."

Today the site is five pages with four looks and four menus. Explore, the tree page and About share dark green and a serif title; the tree page crowds a second bar, a light switch, a tool switch, a six-tab side panel and a bottom dock around the tree; the landscape is a navy developer panel with frame counts, draw counts and a detail inspector; the grove is a second such panel; Use it is a plain table with a menu of its own. A visitor cannot tell what belongs together or where to go next.

After this, a visitor who has never heard of Telperion finds a tree they like, makes it theirs, visits a landscape and takes the tree into their own project, on one site with one menu and one look, on a phone as well as on a desk.

## Acceptance Criteria

- **R1 One product.** Every page (explore, tree, library of known trees, landscape, use it, about, gift) has the same header, type, colours, buttons, panels, spacing and icons, from one shared set of tokens and components. The current place is always visible in the menu, and the menu is the same on every page.
- **R2 A path that makes sense.** From a tree one can find others like it, change its parameters, export or get code for a project, share it and add it to the library. Studio returns to that tree after a visit to the valley. The browser's back button returns to the same place with the same state.
- **R3 The tree is the hero.** On the tree page the tree has the screen; the few things everyone uses (age, light, wind, view) are at hand, everything else opens when asked for and closes again. Nothing covers the tree at rest except what is needed. Every function that exists today is still reachable; an inventory of all functions with where each one went is in the evidence folder. A function dropped on purpose is named there with the reason.
- **R4 Landscape integrated.** The landscape has the site's header and look, a calm start with a picture and a sentence while it plants, tour and free look, light, wind and number of trees as its few controls. Frame counts, draw counts and the detail inspector stay behind a developer switch (key and address option), off by default. The valley is independent of the tree open in Studio. What the landscape draws is not part of this spec.
- **R5 Grove removed.** The page, its code, tests, menu entries and mentions are gone; /grove leads to /landscape. Tests that check the engine and only used the grove as a stage keep their check elsewhere.
- **R6 Ready for 200 species.** The library of known trees stays quick and clear with 200 entries and many finds: search, a few filters, large pictures. Shown with test data, not with invented public entries.
- **R7 Every state is designed.** Loading, growing, empty, error, no WebGPU, slow device, offline and reduced motion each have a designed state. No raw error text, no jump of layout, no blank dark screen.
- **R8 Phone and desk.** Looked at in real pictures at 390 x 844, 375 x 812, 768 x 1024, 1280 x 900 and 3440 x 1440: text at least 16 px for reading and 13 px for labels, touch targets at least 44 px, native gestures, no sideways scrolling, nothing cut off.
- **R9 Accessible.** Keyboard reaches everything with a visible focus, contrast meets WCAG 2.2 AA, controls have names for screen readers, an automated accessibility check runs on every page without serious findings.
- **R10 Links keep working.** Every existing address, shared tree link and social preview opens the same tree or page as before; the router's tests stay and grow.
- **R11 Not slower.** The first useful picture on explore and on a tree page comes no later than today, measured before and after on the same machine, and the script a first visit loads does not grow by more than 5 %.
- **R12 One continuous workspace.** The owner asked that “the exploration and tree builder should move seamlessly from one to another.” A picture opens into that live tree in place, with immediate shaping, no reload, blank or change of frame. More like this puts neighbours beside the current tree, including hand edits, and the walk continues from there. Known trees work the same way. Back restores the sheet, trees and scroll position. This holds on phones, on cold shared links and with reduced motion.

- **R13 One explorer.** The owner added, “the website also needs clean transition between exploration and the tree studio for one tree. The nav bar just having "known trees" doesn't make sense imo. And explore should also contain "known trees"? like once we have hundreds of official species etc. you'd want to explore known and unknown stuff.” The menu is Explore, Studio, Landscape, Use it, About. Explore mixes known and unnamed trees by default, with either alone on request, the same mood filters and cards, search by common or botanical name, and a known species view at the existing address. Known trees lead to new neighbours. New trees show age and height when available. The owner’s review removed guesses about resemblance to a species. Opening Shape preserves the live tree, camera, age and light without regrowing. Closing and returning to the sheet are part of the same visit. Show the trip with a hand edit in an uncut clip.

- **R14 Follow a tree through the visit.** Begin opening the picture on click and bring the figure in after the tree settles. After shaping, show the changed tree on its own card with Undo. Include claimed trees in Explore. Show what the Shape values measure. Use Dusk for the sheet and the live tree, with a brief breeze on the lead tree when motion is welcome. Give every caption its own space below the tree. Bring the smaller trees to a common ground line and fill about three quarters of their cells, keeping the whole crown visible. Lift the shadows on the sheet without changing the light. Keep the valley controls to one slim bar.
- **R15 Portable imports.** Remove the two module name collisions in Studio. Check tracked paths and extensionless imports for names that collide on a case-insensitive disk.

- **R16 Shared reading layout and clear names.** About and Use it use the display type and margins of Explore. The current tree says “You are here” on both sizes. Name the valley stops and light after what is visible. The local preview uses its own library.

- **R17 Find, shape and return.** The owner asked how to get to the main Studio and asked for a single journey. Explore, Studio and Landscape stay in reach on desktop and phone. Studio opens Shape with the last tree in this browser, or a known species on a first visit. Choosing a card keeps its tree in place for shaping. Find neighbours from that edit. Keep, share, claim and export are grouped with the tree. The owner explicitly separated Landscape from the individual tree. The valley stands on its own. Returning to Studio restores the tree, age, edits and light. Record an uninterrupted visit on desktop and phone.

A kept library edit must reopen with the edit and its source. A failed save says why. Scene Undo survives Back between panels on the same tree, including library and gift trees, and stays with that tree. The saved light survives opening Studio before graphics startup. Returning to Explore during startup clears that pending light. Show Tree actions only where available. Test production rewrites for Studio, Blend and Two Trees as well as the development routes.

## Boundaries

- No change to the generator, the renderer's look, the packages' interfaces, presets or saved trees.
- The landscape's scene itself gets its own treatment later.
- No accounts, tracking or new outside services. Fonts are served by us, with a licence that allows it.
- Words: "parameters", never "dials". No claim to be the first, no count of kinds above what the library holds. Short, plain English.
- The maker's link and the licence of a new tree (free for anyone, CC0) stay visible where they are needed.
- The repository is public: no private addresses, plans or names of outside users.

## Decision Context

- Asked for by the owner on 27 Dec 2026; built by GPT-6.3 Astra at the owner's word.
- Exploring anywhere in the tree space is the site's main promise; the known species are landmarks in it (owner, 26 Dec 2026).
- It builds on the second landing of 27 Dec 2026 (#447 and #454), which holds the explorer's new opening sheet.
- The site goes live by itself after a merge, so the owner sees the finished pages before it merges.

## Evidence

[Site map and results](../evidence/the-website-is-one-product-from-the-first-tree-to-the/RESULT.md)

## Friction

- The first local browser had no WebGPU adapter. Two launches and a timeout cost about a minute. Switched to the headless browser with a working adapter. Probe it before captures.
- A narrow test paid over a minute for the native buffer build. The integrated base now runs it inside the parity test that consumes the binary.
- Stale local Wasm bindings cost a rebuild and another check, about two minutes. Rebuilt this checkout's own bindings before drawing.
- The full export browser suite exhausted one small local scope. Checked the export interface separately at a young age and left the full set of files to the GitHub bindings job.
- A graphics run waited over a minute for another suite. Used the shared device lock in short sections. Scheduling and local resource limits need no product change.
- The phone check reached 106 seconds. Removed repeated pixel sampling from checks that use only the frame and controls. Kept the original coverage measurement in both resting views.
- Four browser test pages in one small local scope were killed once during the Studio return check. Ran the focused cases in smaller groups. The new document transition also needed opt-in in the initial HTML before either page loaded its styles.

## Open Questions

None that block the start.
