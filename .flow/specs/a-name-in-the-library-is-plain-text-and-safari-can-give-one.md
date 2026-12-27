---
id: a-name-in-the-library-is-plain-text-and-safari-can-give-one
title: A name in the library is plain text, and Safari can give one
after: [the-studio-leads-to-trees-nobody-has-named]
---

## Goal

A visitor with Safari can claim a tree and add one to the library, and nobody can put a link or an unseen character where everybody reads a name. The host asked for both on 27 Dec 2026, before the explorer goes live, with the two links in the export dialog that are too low for a finger.

## Acceptance Criteria

- **R1** A browser that writes no WebP claims and publishes with a JPEG. The server takes it beside today's WebP under the same ceiling of 60 KiB and 512 × 512, checks its structure as closely, refuses anything before, beside or after the one picture, and serves it as a JPEG with the same headers.
- **R2** A tree's name and its maker's name with a link, or with a control or other unseen character, are refused by one rule on the page and on the server. The page says why in a plain sentence beside the field, before anything is sent. Names in other scripts, emoji and names with dots stay possible.
- **R3** The two links in the export dialog are at least 44 px high, and the phone walk passes at every size.

## Boundaries

- No report button: the owner decides on it.
- Names already in the library are not changed.
- No word list, no judging of what a name says.

## Decision Context

- 27 Dec 2026, checked: Safari writes no WebP from a canvas, on a Mac or a phone, up to 27.3; WebKit closed the request as WONTFIX ([caniuse](https://caniuse.com/mdn-api_htmlcanvaselement_toblob_type_parameter_webp), [bug 226950](https://bugs.webkit.org/show_bug.cgi?id=226950)). It writes JPEG from version 11 ([caniuse](https://caniuse.com/mdn-api_htmlcanvaselement_toblob_type_parameter_jpeg)). PNG is written everywhere and is far over 60 KiB for a tree.
- Unknown: whether Safari writes JPEG in a worker, which "Add to library" uses; no page says. Claiming draws on the page itself. No real Safari was used.
- A link is an address with a scheme, `www.`, a word with a path behind it, or a word under one of some forty common endings. Any dotted word would have caught "a.mueller"; a rare ending slips through, and it is shown as text, never as something to press.
- The joiners that emoji, Persian and Indic writing need are allowed where that writing uses them.

## Open Questions

None.
