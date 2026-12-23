# The way to the library, walked as a newcomer (23 Dec 2026, master 3786ef377)

Local stack from `docs/public-library-deploy.md`, built with Cloudflare's always-pass test key for the human check, a real picture drawn on WebGPU. Computer 1280 x 900, phone 390 x 844, and an AI client over the local MCP relay. The limit, the failed human check and the full library were answered by a stand-in for the server; every other answer is the real one. Pictures: `today-computer-1.jpg`, `today-computer-2-and-ai.jpg`, `today-phone.jpg`.

| Step | What happens | Verdict |
|---|---|---|
| Finished tree on Sculpt | Nothing on screen says it can be kept or shown. | Dead end |
| Find it, computer | Trees tab, then scroll past 11 species to "Community Library", "Publish to Library". | 3 steps, hidden |
| Find it, phone | Edit, Trees, scroll, Publish to Library. | 4 steps, hidden |
| The form | 7 fields, the phone shows none of the buttons without scrolling. "Author handle", "Research notes and attribution", "Reference URLs (space separated)". | Reads as paperwork |
| Licence | An empty required field with the hint "e.g. CC BY 4.0". "free" is accepted. | A newcomer cannot know what to write |
| Empty name | The browser's own "Please fill out this field". | Fine |
| Reference that is no address | "Invalid reference URL" at the bottom, away from the field, and the human check starts over. | Wrong place |
| Connection lost | "Cannot open tree". The human check disappears and the button stays grey after the connection is back. | Dead end; only closing helps |
| Closing and opening again | Everything typed is gone. | Loses work |
| Hourly limit | "Publish limit reached". Not how many, nor when it opens again, though the server says so. | No next step |
| Human check failed | "Turnstile verification failed". | Names a product, no next step |
| Library full | "Library storage limit reached". | No next step |
| Published | "Your tree is live.", an address in a box, Copy link. The library is not shown; it is behind Close and Browse Library. | The reward is missing |
| Back in the Studio | The tree is called "European beech" again, and a reload loses it. | Not kept |
| In the library | It stands first, unmarked. | Fine, unmarked |
| Second tree | Name and licence are asked again. | Repeats |
| AI client | The AI has to ask for author and licence before anything opens. Its last reply is "The user completes the human check and presses Publish." It does not say where, nor that nothing is published yet. | Easy to miss |

Server requirements, read in `library/schema.ts`: a name, an author and a licence. Everything else may be empty.
