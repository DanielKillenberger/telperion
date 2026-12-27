# Friction

## 27 Dec 2026

- **The Unreal harness cannot only compile.** `scripts/ue-visual-qa.sh` always starts the editor after its build, so checking that the plugin compiles needs a copy of the script with an `exit` in it. Cost: a few minutes per checkout. A `--compile-only` flag would remove it.
- **The harness has one stage folder for the whole machine.** Comparing the plugin with its base needs two, so the copy also had to change the folder and the lock. A `--stage=` flag would remove it.
- **Editing the C page alone ran no test.** `tests.yml` leaves out `docs/**`, and `docs/native-entry.md` is now compiled by a test. It is on the list since this change; the list is kept by hand, twice.
- **Packaging a game with the plugin stopped in the cook, on master too.** #358 raised the leaf graph to 6.0 and did not cook `M_TelperionDefaultFoliage.uasset` again; #419 changed the bark shader and did not either. `cooked_materials.rs` compares only the shader calls, so nothing said so. Cost: about 15 minutes to find. Holding the graph versions in the code against those in the cooked files would remove it, and so would a packaged game among the release checks.
- **A plugin check could run for 255 frames at most.** The stage opened each frame and never closed it, and the engine stops at the 256th. The wind check is the first that is longer. Cost: one run and one compile. Fixed here.
- **A fix was built on a reading of one file.** The code that passes the wind on shows no turn, and the turn is in the solver, two calls away. It went through six review rounds before the wind check could run on the old plugin, because the card was in use. Running the check on the old code before writing the fix would have removed it.
