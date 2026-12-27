---
id: the-website-is-one-product-from-the-first-tree-to-the
title: The website is one product, from the first tree to the landscape
---

## Goal

The owner, 27 Dec 2026: "overhaul the entire web ui. Tie everything together in a way that makes sense. … make this UI/UX absolutely AAA in terms of usability and looks. Also make the landscape scene nicely integrated. (you can remove the grove). we'll update the landscape to also get the triple a treatment later."

Today the site is five pages with four looks and four menus. Explore, the tree page and About share dark green and a serif title; the tree page crowds a second bar, a light switch, a tool switch, a six-tab side panel and a bottom dock around the tree; the landscape is a navy developer panel with frame counts, draw counts and a detail inspector; the grove is a second such panel; Use it is a plain table with a menu of its own. A visitor cannot tell what belongs together or where to go next.

After this, a visitor who has never heard of Telperion finds a tree they like, makes it theirs, sees it stand in a landscape and takes it into their own project, on one site with one menu and one look, on a phone as well as on a desk.

## Acceptance Criteria

- **R1 One product.** Every page (explore, tree, library of known trees, landscape, use it, about, gift) has the same header, type, colours, buttons, panels, spacing and icons, from one shared set of tokens and components. The current place is always visible in the menu, and the menu is the same on every page.
- **R2 A path that makes sense.** From a tree one step leads to: more like it, its parameters, the landscape with this tree standing in it, export or code for a project, and sharing or adding it to the library. From the landscape one step leads back to the tree one looks at. The browser's back button returns to the same place with the same state.
- **R3 The tree is the hero.** On the tree page the tree has the screen; the few things everyone uses (age, light, wind, view) are at hand, everything else opens when asked for and closes again. Nothing covers the tree at rest except what is needed. Every function that exists today is still reachable; an inventory of all functions with where each one went is in the evidence folder. A function dropped on purpose is named there with the reason.
- **R4 Landscape integrated.** The landscape has the site's header and look, a calm start with a picture and a sentence while it plants, tour and free look, light, wind and number of trees as its few controls. Frame counts, draw counts and the detail inspector stay behind a developer switch (key and address option), off by default. It can be opened with the tree the visitor came from. What the landscape draws is not part of this spec.
- **R5 Grove removed.** The page, its code, tests, menu entries and mentions are gone; /grove leads to /landscape. Tests that check the engine and only used the grove as a stage keep their check elsewhere.
- **R6 Ready for 200 species.** The library of known trees stays quick and clear with 200 entries and many finds: search, a few filters, large pictures. Shown with test data, not with invented public entries.
- **R7 Every state is designed.** Loading, growing, empty, error, no WebGPU, slow device, offline and reduced motion each have a designed state. No raw error text, no jump of layout, no blank dark screen.
- **R8 Phone and desk.** Looked at in real pictures at 390 x 844, 375 x 812, 768 x 1024, 1280 x 900 and 3440 x 1440: text at least 16 px for reading and 13 px for labels, touch targets at least 44 px, native gestures, no sideways scrolling, nothing cut off.
- **R9 Accessible.** Keyboard reaches everything with a visible focus, contrast meets WCAG 2.2 AA, controls have names for screen readers, an automated accessibility check runs on every page without serious findings.
- **R10 Links keep working.** Every existing address, shared tree link and social preview opens the same tree or page as before; the router's tests stay and grow.
- **R11 Not slower.** The first useful picture on explore and on a tree page comes no later than today, measured before and after on the same machine, and the script a first visit loads does not grow by more than 5 %.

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

## Open Questions

None that block the start.
