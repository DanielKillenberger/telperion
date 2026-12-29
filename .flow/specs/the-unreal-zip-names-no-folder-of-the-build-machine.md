---
id: the-unreal-zip-names-no-folder-of-the-build-machine
title: "The Unreal zip names no folder of the machine it was built on"
after: [release-0-7-0-is-rehearsed]
---

## Goal

Whoever unpacks the Unreal zip finds no path of the machine that built it, and so no user name. The zip built for 0.7.0 on 29 Dec 2026 held 19: in the error texts of the editor library, and in two of its library search paths.

## Acceptance Criteria

- **R1:** No file of the zip holds a path of the build folder, the repository, the engine or `$HOME`: not in full, and not as the end of its path after `../`.
- **R2:** `scripts/ue-release-zip.sh` refuses a zip that does. Its check is red on the zip of 29 Dec 2026 and green on the next.
- **R3:** The plugin from the new zip loads with the engine in another folder and `/home` hidden, and a Blueprint project packages with it and shows its nine trees.

## Boundaries

- No change to the plugin's source, and no edit of a finished binary.
- No version and no release. The version lines come from a local commit.

## Decision Context

- **Unreal builds in a private `/mnt`** (`bwrap`), with the engine at `/mnt/engine-of-the-zip` and the build at `/mnt/build-of-the-zip`. That answers both faults at once. No machine shares those names; with a plain `UnrealEngine` the check would refuse the zip wherever Unreal lies in a folder called that.
- **A file-prefix map was not enough.** Unreal's build tool passes one on with `-CompilerArguments`, and it would mend the error texts. The search paths it writes itself, as the way from the library to the engine, and it has no option to leave them out.
- **Two search paths stay in the library**, as `../` eight times and then `engine-of-the-zip/Engine/…`. Nothing needs them: the editor has loaded those libraries by then.
- `-WaitMutex` waits for a build with the same engine folder. Under `/mnt` that is another run of this script, no longer any other Unreal build. The engine is read-only to the script, so the two do not meet.
- **Result, 29 Dec 2026.** The check finds 19 paths in the zip of that morning and none in the new one, sha256 `4a58aca2…`, from the same source. Of the 55 files only the editor library differs. With the engine at `/opt/UE` and `/home` and `/mnt` empty the plugin loaded and grew a cherry, a date palm and a pine, without drawing. A Blueprint project packaged, and its nine trees stood in the game.
