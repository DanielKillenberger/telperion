# Placement on touch screens

Headless Chromium, NVIDIA Ampere WebGPU. On the live site at d54e84005
the cut and wall bars sat behind the canvas. At both phone sizes Edit hit
Mix and Done hit Similar. At 768×1024 neither hit a button.

After entering 1 m for a Silver birch, the feedback link took all three
button centres on the phones. On the tablet the row was below the screen.
Scrolling to the end already exposed the actions on all three.

| Screen | Action row after entering 1 m, live | Local build | Feedback starts |
| --- | --- | --- | --- |
| 375×812 | 747–791 | 701–745 | 758 |
| 390×844 | 771–815 | 733–777 | 790 |
| 768×1024 | 1093–1137 | 913–957 | 970 |

Values are vertical CSS pixels. On the local Studio served by `npm run dev`,
Edit and Done received their own centre hits for both tools. Tapped Edit on
the cut, checked the instructions and action row, scrolled to the bottom,
applied a 1 m cut, undid it and tapped Done on the wall. No page, console or request errors.
The cut editor uses 65dvh instead of 58dvh to fit its instructions at 375×812.
The title returned after Apply cut while the year was still selected. The
year view keeps its existing Back to 40y button in Shape. Its separate
canvas Done button remains obscured outside placement.

`PHONE_ONLY=375,390,768 node tests/browser/studio-phone.mjs` with
`BROWSER_URL` set to the dev server, layout only on European beech, failed
on unchanged Studio with `375: tree controls cover Cut above a plane` and
passed at all three sizes after the change. The same test with
`PHONE_GPU=1 PHONE_ONLY=390` passed including Apply cut and Undo.
