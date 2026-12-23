# Friction

All 23 December 2026.

- **Unreal's build tool runs once per machine.** The first BuildPlugin stopped with "ConflictingInstance" because another builder's Unreal build was running. Cost: one run, about 3 minutes. Fixed in the script with `UBT_EXTRA_ARGS=-WaitMutex`.
- **The plugin did not compile for games on master.** One include was missing, and only a full BuildPlugin finds that. Cost: about 7 minutes. A check that builds the game target would have found it, but no CI runner has Unreal.
- **Packaging a Blueprint project stops after 2 s with an unhelpful message.** Unreal does not count a project plugin that is enabled by default as code, so it makes no build target. Cost: about 20 minutes, most of it two trial packages.
- **The queue waits long for 6 and 8 GB.** 4 GB with two threads is enough for BuildPlugin and for packaging (3.2 to 3.4 GiB measured). This is now in `docs/unreal-plugin.md`.
- **The editor quits after `-ExecutePythonScript` before the tree is drawn.** Cost: one still, about 2 minutes. `-ExecCmds="py ..."` keeps it open.
- **Nothing frames a single leaf in Unreal or three.js, or compares them.** Four small scripts were needed for one picture. Cost: about 25 minutes. `headless --view leaf` does this for the Studio only.
- **`BuildPlugin` silently drops `EnabledByDefault`.** The setting was in the commit and not in the zip. Cost: one zip build and one failed packaging run, about 10 minutes plus the queue. The script now checks it.
- **A filtered log hid an engine error.** The first game log was cut at 30 matching lines, and the run was reported as clean. Cost: one wrong report. Read the whole log, or count errors before cutting.
- **The migration guide was wrong and no check runs it.** Its function dropped four live parameters and lost the flowers of Telperion and Laurelin. My own check only asked whether each preset grows. The review found it. Cost: one review round. Comparing every parameter and count of a converted preset with 0.5.0 finds it in seconds.
- **Unreal's helper servers can keep the graphics lock.** They inherit it from the editor. `flock -o` avoids that.
- **Waiting for memory and the graphics card took longer than the work.** The pine comparison waited 15 minutes for 7 minutes of work.
- **The gate cannot take the graphics card in turns.** It has no switch for the device tests, and they hold the card far longer than ten minutes when the desk is busy. I ran the gate with the card hidden (`WGPU_BACKEND=vulkan VK_DRIVER_FILES=/nonexistent`) and the device suites in short holds beside it. Without `WGPU_BACKEND=vulkan` the tests find OpenGL and fail with "Parent device is lost": one wasted gate run, about 12 minutes. A `--no-device` switch in `gate.py`, and one that runs the device suites in parts under the lock, would remove both.
- **`concurrent_request` no longer ends on the new driver.** Each run costs 120 s of the card, and it cut one ten-minute hold short.
