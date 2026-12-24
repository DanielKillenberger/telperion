# The address follows the tree an agent chooses: results

## The defect, seen first

On 714a195aa, in a real browser with an MCP session paired over the local relay (`wrangler dev`), opened as `/?tree=tree-a`: after `select_preset` of tree-b the page showed "Bela's birch" under `/?tree=tree-a&tab=fit&age=10&seed=4`, with no new history entry. `npm run test:studio-address` failed on R1 to R5 there (commit 071d7ab62).

## After, the same way

WebGPU in MergeFoundry's browser on the MacBook, the real relay, two trees from the species library behind a stand-in for `/api/trees`. No console error; the one 404 is the tree asked for that does not exist.

| Done | Address | On the canvas | Entries |
|---|---|---|---|
| opened | `/?tree=tree-a&tab=fit` | Alba's alder, 5 y | 5 |
| `select_preset` tree-b | `/?tree=tree-b&tab=fit` | Bela's birch, 10 y | 6 |
| `set_tree_basics` 12, 77 | `/?tree=tree-b&tab=fit&age=12&seed=77` | Bela's birch, 12 y | 6 |
| `apply_patch` upward 0.3 | the same and `/canopy/upward=0.3` | Bela's birch, changed | 6 |
| `revert_to_step` 1 | `/?tree=tree-a&tab=fit` | Alba's alder, 5 y | 6 |
| `revert_to_step` 2 | `/?tree=tree-b&tab=fit` | Bela's birch, 10 y | 6 |
| `select_preset` missing, then stale | unchanged, both refused | Bela's birch | 6 |
| Back | `/?tree=tree-a&tab=fit` | Alba's alder, 5 y | 6 |
| Forward | `/?tree=tree-b&tab=fit` | Bela's birch, 10 y | 6 |

Opened on the built-in beech instead, the selection gave `/?tree=tree-b&tab=fit`, and a reload showed Bela's birch.

A refused build and an overtaken selection were not made by hand on the live page. `npm run test:studio-address` covers both, on a stand-in stage.
