# Can Telperion trees stand in Valheim?

Study for R1 of `telperion-trees-in-valheim`, 22 Dec 2026. Nothing was installed in the game, no game file was changed, and the game was not started. Installed game: version 1.0.32, native Linux build 27032906, Unity 6000.0.85f2.

How each claim is marked:

- **[game]** read in the installed game's files or decompiled code
- **[source]** read in the linked page
- **[ours]** read in this repository
- **[calculated]** worked out from marked facts, not measured
- **[unknown]** not settled

## Verdict

**Possible, with a condition.** One Telperion tree in a test world needs only a mod loader, our library and the game's own tree shader. A whole forest that looks right and runs smoothly needs our own shaders, and those need a bundle built with the Unity editor. Drawing cost is the open question, not access to the game.

One matter comes before both. The game's licence forbids decompiling and modifying, while its developer publicly welcomes free mods. See "Terms".

## 1. Drawing

**Pipeline.** Unity's built-in pipeline with deferred shading. No URP or HDRP. The build carries Vulkan first and OpenGL Core second. [game]

**Trees today.** There are 24 tree prefabs. Each is an ordinary object with one to three meshes in a Unity LOD group with crossfade. No Unity terrain trees and no billboards were found on them. [game]

- A beech has 432, 114 and 22 triangles at its three levels. Most kinds have about 270 to 2,500 at the nearest level. [game]
- All 24 use one shader, `Custom/Vegetation`. It has deferred, forward and shadow passes, sway in wind, snow, rain and instancing. [game]
- Because many trees share a mesh, the graphics card can draw them in batches. Unique trees lose that. [calculated]

**Our geometry.** Unity's calls for making meshes, GPU buffers and indirect draws at run time are present in the game's assemblies. [game] Our C interface returns positions, normals, tangents, UVs and indices for the wood, and a leaf mesh with one transform per leaf. [ours] These are the inputs `Custom/Vegetation` reads: its tree meshes carry position, normal, tangent and one UV set. [game] Unity is left-handed and we are right-handed, so one axis must be mirrored.

**Our shaders.** There are four ways in:

| Way | Needs the Unity editor | Judgement |
|---|---|---|
| Use the game's `Custom/Vegetation` with our meshes and textures | No | Best first step. It should bring the game's light, shadow, wind and snow. Not tried. |
| Our own surface and compute shaders in an asset bundle | Yes | Needed for our bark, leaves, wind and culling at forest scale. |
| Native rendering plugin | No | Possible in principle, far more work. |
| Patch a compiled shader from the game | No | One mod does it on Windows. Fragile, not recommended. |

- **Bundle.** "Every time you build your project, the Unity Editor compiles all the shaders that your build requires" ([Unity](https://docs.unity.com/en-us/engine/6000.0/manual/materials-and-shaders/shaders/shader-troubleshooting/shader-reducing/shader-compilation)). [source] I found no call that compiles shader source inside a game. That it does not exist is not proven. [unknown]
- **Editor version.** Bundles from older Unity versions are "usually compatible with newer versions", not the reverse ([Unity](https://docs.unity.com/en-us/engine/6000.0/manual/assets-and-media/assets-managing-runtime/assetbundles-section/asset-bundles-intro)). [source] So the editor should be 6000.0.85f2 or slightly older.
- **Precedent.** The avatar mod [EnhancedValheimVRM](https://github.com/aMidnightNova/EnhancedValheimVRM) publishes its build script. It targets Windows but adds Vulkan and OpenGL Core. I opened its bundle: all seven shaders carry both, built with 6000.0.75f1. Its author claims native Linux only with `-force-glcore`. [source] Whether such a bundle draws correctly under native Vulkan is **[unknown]**, and is the first thing to test.
- **Linux editor.** Unity supports it on Ubuntu 22.04 and 24.04 only ([Unity](https://docs.unity.com/en-us/engine/6000.0/manual/get-started/install-and-upgrade/getting-started-installing-unity/system-requirements)). [source] This desk runs Arch, so it would be unsupported here. No editor was found on the desk.
- **Compute shaders.** Unity supports them on Linux with Vulkan ([Unity](https://docs.unity.com/en-us/engine/6000.0/manual/materials-and-shaders/shaders/writing-custom/class-compute-shader/introduction)). [source]
- **Native plugin.** Unity's sample covers Linux with Vulkan ([GitHub](https://github.com/Unity-Technologies/NativeRenderingPlugin)). [source] A library that Unity did not load itself reportedly never gets Unity's start-up call ([forum](https://discussions.unity.com/t/unitypluginload-not-called-in-native-plugin/642901)). [source] We would also have to draw into the game's deferred buffers and shadow maps by hand.

## 2. Trees as game objects

**Placing.** The world is cut into zones of 64 m. When a zone is first visited, the server or host seeds a random generator from the world seed, the zone and the prefab name, and places each tree with a position, turn and scale. [game]

**Saving.** Each tree is stored with its prefab, position, turn, scale and, once hit, its health. There is no per-tree seed. The internal ID is renumbered on every load, and the turn is saved in rounded form, so neither may be used as a seed. [game]

**Our seed.** Derive it from the world seed, the prefab name and the stored x and z. Position is saved and sent at full precision, and clients receive the world seed when they join. Leave out the height, because the game moves a tree up or down when the ground changes. [game]

**Felling.** At zero health the tree is removed. A log with physics and a stump appear, and a few items drop. The log breaks into two halves, and each half drops wood: 10 for a beech half, 25 for an oak half. These numbers belong to the prefab, not the mesh, so they stay right if we change only the look. [game]

- The log is a new object at a new position. The mod must write the tree's seed into it. The save format accepts extra named numbers. [game]
- The tree's collision is a simple trunk mesh or capsule, separate from its look. A second mesh blocks the creatures' sight. [game] Both can stay at first, though they will not match our trunk. Later they can come from our capsules. [ours]

**Multiplayer.** Damage is handled by whichever player owns the tree at that moment. The others receive the result. [game] If we change only the look, a player without the mod should still see the old tree in the same place. Two players see the same tree only with the same Telperion version and settings. [calculated]

## 3. Distance

| At the default setting | Distance |
|---|---|
| Beech changes level | 79 m and 143 m |
| Beech disappears | 238 m |
| Edge of loaded trees | about 260 to 320 m, by where the player stands in the zone |
| Edge of loaded trees at the highest setting | about 560 m |
| Edge of the coarse ground | 1,200 m each way |

The settings and sizes are read in the game; the distances are [calculated] from them, for a beech at scale 1.

Beyond the loaded trees there is only a coarse ground mesh of 2,400 m on a side. No tree stand-ins were found. [game] A forest made of sums would therefore replace nothing. It would fill empty ground from about 240 m outward.

A player's machine does not know the trees out there. [game] The mod could run the placing rule itself, but that rule also checks for obstacles in the loaded world, so the result would be close, not exact. Trees felled far away would still stand. [calculated]

Two mods already draw far trees: [RenderHeim](https://thunderstore.io/c/valheim/p/RenderHeim/RenderHeim/) with simplified meshes to 700 m, and [New Horizons: Treelines](https://thunderstore.io/c/valheim/p/EchoesOfBunglas/New_Horizons_Treelines/) with flat tree cards. RenderHeim says "Actual Vulkan rendering has not been validated." [source]

## 4. Numbers

- 24 tree prefabs, 19 of them in the world's placing tables. They cover about 9 kinds: beech, birch, oak, fir, pine, snow fir, swamp tree, Ashlands tree and Yggdrasil shoot. Small beeches and firs are separate prefabs. [game]
- Black Forest, the densest common case: at most 105 trees a zone, about 256 a hectare. [game]
- Loaded at the default setting: 81 zones, so at most about 8,500 trees, of which 2,600 are in the 25 near zones. Slopes, water and clearings lower this. The real count is **[unknown]** without running the game. [calculated]
- Meadows forest: about 47 trees a zone, plus small ones. [game]

Set against our side: growing one tree takes 31 to 116 ms at age 25 and 151 to 901 ms at age 50, on one thread. [ours] For 8,500 trees that is 4 to 16 minutes, or 21 minutes to 2 hours. [calculated] Our Unreal notes count about 474,000 leaves on 48 trees, about 10,000 each. [ours]

## 5. The loader

**Version.** The Valheim pack of BepInEx, [5.4.2360](https://thunderstore.io/c/valheim/p/denikson/BepInExPack_Valheim/) of 28 Oct 2026, contains BepInEx 5.4.23.6 and a Linux start script. [source]

- A user log shows an earlier pack, 5.4.2350, running on Unity 6000.0.75 on Windows ([Jotunn 487](https://github.com/Valheim-Modding/Jotunn/issues/487)). A mod author reports testing on the Linux client with game version 1.0.21 ([Jotunn 509](https://github.com/Valheim-Modding/Jotunn/pull/509)). [source]
- No report for Unity 6000.0.85f2 was found. **[unknown]**

**Our `.so`.** Very likely loadable. The pack includes a helper, `DynDll`, that calls Linux's own `dlopen`; I read this in the downloaded pack. A BepInEx developer recommends it over C#'s usual `DllImport` ([issue 156](https://github.com/BepInEx/BepInEx/issues/156)). [source] No Valheim mod doing this on native Linux was found. **[unknown]** until tried.

## 6. Terms

**Iron Gate**, [Regarding Mods](https://www.valheimgame.com/news/regarding-mods), 29 May 2023 [source]:

> "while we don't have any official mod support, we are definitely happy to see that people are engaging with our game and creating their own mods for it."

> "any creating and using of mods is done at your own risk, and [...] we can't guarantee that mods will be compatible with newer versions of the game."

> "Iron Gate does not condone locking modded content behind a paywall."

It also asks that mods say clearly, in the game and on their page, that they are unofficial.

**The licence**, [EULA](https://www.valheimgame.com/eula), Coffee Stain Publishing, 11 June 2025 [source]. Clause 5.2.3: "do not modify or adapt the Game". Clause 5.2.5: "do not reverse engineer, decompile, disassemble". It refers to separate Content Usage Guidelines, which I did not read.

The two texts pull apart. The statement tolerates what the licence forbids, and it does not mention decompiling. This study decompiled the C# assemblies, as its brief allowed, before I had read the clause. The output is only in `~/.cache/valheim-study/`. This is a reading of the texts, not legal advice.

## Shortest route to one tree

1. Copy the game folder (about 4 GB). Give the copy its own home folder and keep Steam's cloud saves out of it, so the owner's worlds stay untouched. How to do that safely must be checked first. **[unknown]**
2. Put BepInEx into the copy. Start it once and read the log.
3. A small C# mod loads `libtelperion_ffi.so` and logs its version. This settles section 5.
4. The mod grows one beech and turns it into Unity meshes: wood as one mesh, leaves in instanced draws of at most 1,023 each.
5. When a `Beech1` appears, the mod hides its meshes and shows ours with the game's material. The object, collision and drops stay. This is R2.
6. Pass the seed to the log and stump, then leave and come back. This is R3.
7. Separately, build one tiny shader bundle and see whether it draws under Vulkan. Do this before any forest work, because R4 and R5 depend on it.

## The three largest risks

1. **Drawing and growing thousands of unique trees.** The game draws up to about 8,500 trees from a few light, shared meshes. Ours have about 10,000 leaves each and share nothing. This needs our own culling on the graphics card, stored or pre-grown trees, and cheaper forms with distance.
2. **Shaders on this platform.** The bundle route is proven by other mods, but not on native Linux with Vulkan as far as I could find. It also ties us to Unity's version, which moved from 6000.0.75f1 to 6000.0.85f2 between 15 September and 11 December. [game]
3. **The distant forest.** The game offers no tree list out there and no form to replace. Ours depends on `forest-averages-from-the-growth-law`, which has no verdict yet, and the sums must match the game's own light and fog.

## What the owner would have to approve

1. **Going on under the licence**, given clauses 5.2.3 and 5.2.5. Asking Iron Gate is an option, and it is the owner's message to send. Also whether the decompiled output is kept or deleted.
2. **A copy of the game** with BepInEx 5.4.2360 in it, and a throwaway world.
3. **A .NET SDK** to compile the mod. The desk has only the runtime.
4. **The Unity editor** 6000.0.85f2 with a Unity account and its licence, before the forest step. Not needed for the first tree.
5. **Where the mod lives.** Its own repository, free of charge and marked unofficial.
