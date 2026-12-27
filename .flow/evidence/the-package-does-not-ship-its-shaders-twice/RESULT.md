# Result: the package does not ship its shaders twice

27 Dec 2026. The declarations and bundles were built twice over the same Wasm module, with and without the change, and packed with `npm pack --dry-run`.

| | Before | After | Change |
|---|---|---|---|
| Declarations of the four shader files | 128,081 B | 234 B | −127,847 B |
| `stalk.d.ts`, which held a shader through a template | 6,207 B | 2,130 B | −4,077 B |
| Package, packed | 876,261 B | 827,261 B | −49,000 B (−5.6 %) |
| Package, unpacked | 2,327,198 B | 2,195,274 B | −131,924 B (−5.7 %) |

One checksum over every `.js` file in `dist` is the same before and after.

The Wasm module that lay in `dist` was a smaller trial build, so the two totals are about 150 KB unpacked under a real package. The differences hold for any module.
