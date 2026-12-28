---
id: the-website-opens-with-a-landing-page-that-shows-the-forest
title: The website opens with a landing page that shows the forest
after: [the-landscape-is-a-forest-worth-filming-live-in-the-browser]
---

## Goal

The owner, 28 Dec 2026, about a page that opens with a full-screen film drawn by its own engine: "could we give telperion landing page this treatment as well?"

Today the address opens Explore at once: a sheet of trees with a search. It is a good tool, but it does not say what Telperion is, what it can do or who it is for.

After this, the first screen is the forest, filling the window, with one sentence and two ways in: walk into it live, or find a tree. Scrolling down shows in a minute what Telperion does, each part with something real to look at or touch.

## Acceptance Criteria

- **R1 First screen.** The film of the forest fills the window behind a short headline, one line of explanation and two buttons: walk into the forest live, and find your tree. A still shows at once and the film follows. A row lets one choose another moment of the same wood.
- **R2 Live from the first screen.** The first button leads into the live landscape without a cut, as the landscape's own spec says. Where the device cannot, the button is not offered and a sentence says why.
- **R3 The story below.** In this order: trees anywhere between the known species (choose, mix); a tree growing through its years, with a parameter to move; an AI that makes a species by name; use in a project (three.js and Unreal), with the shortest working example; the numbers. Each part shows the real thing, live or recorded from it, and one link onward.
- **R4 Honest numbers.** Three or four large numbers, each measured, with the machine and a link to how. A film says whether it was recorded in real time. No claim to be the first, no comparison with named others.
- **R5 Our own face.** The site's dark green, its serif titles, its menu and its parts. Large type, calm space, few words, nothing that looks borrowed.
- **R6 Addresses hold.** The landing page is at /, Explore at /explore. Every address in use today, with its parameters, still opens what it opened, and a shared tree link never lands on the landing page. The menu, back button and social preview are right.
- **R7 Fast.** On a common phone over 4G the still and headline show within 2.5 s. The film's first load is at most 6 MB on a desk and 2.5 MB on a phone, and loads after the page can be used. The engine loads only when a part that needs it is near.
- **R8 Every device and state.** Looked at in real pictures at 390 x 844, 375 x 812, 768 x 1024, 1280 x 900 and 3440 x 1440. Reduced motion shows stills. Keyboard, contrast (WCAG 2.2 AA) and names for screen readers are checked.
- **R9 The owner sees it before it goes live.** The page is served locally for them, with film, before the merge.

## Boundaries

- Explore, Studio and Use it keep their function; only links and addresses change.
- No tracking, accounts or outside services.
- Words: "parameters", never "dials". Short, plain English.
- The repository is public: no private addresses, film plans or names of other projects.

## Decision Context

- Asked for by the owner on 28 Dec 2026. Moving Explore to its own address is the host's choice; the owner can veto it when they see the page.
- Its layout may be built beside the landscape's work with a stand-in film from today's valley. It is finished and merged after the landscape's film exists.
