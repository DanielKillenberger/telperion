# Friction

- 2026-12-27, first memory run on the Mac: headless Chromium fell back to software rendering and the script hung, because `landscape-memory.mjs` and `landscape-near.mjs` passed only Linux's Vulkan flags. Cost about 7 minutes. Removed here: both scripts pass Metal's flags on a Mac.
- 2026-12-27, reading memory on the Mac: `/proc` does not exist, and the graphics process holds the card's memory too, so the bar's Linux definition cannot be read there. Cost: a second definition, and one Linux run still owed. What would remove it: a run on the owner's desk.
- 2026-12-27, R3's 12 planting runs: each opens the page and builds 1,024 trees first, about 2.2 minutes for some 8 s of planting, on a Mac three other workers share. Cost about 30 minutes. Removed the same day: `VIEWS=plant,plant` plants several rounds in one opened page, 12 in about 10 minutes.
- 2026-12-27, R7: the live check's 55 ms limits cannot be met on this Mac, where master misses them five-fold. Cost about 4 minutes and an open criterion. What would remove it: a run on the desk.
