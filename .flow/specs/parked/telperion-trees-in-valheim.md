---
id: telperion-trees-in-valheim
title: Telperion trees in Valheim
---

# Telperion trees in Valheim

## Goal

A Valheim mod in which the world's trees are grown by Telperion, each from its own seed, and look good and run smoothly from any distance. Owner, 22 Dec 2026: "it'd be also interesting if it can be integrated into Valheim, so we could mod Valheim and have that work. So that's the final, like, that was always the goal, to be able to procedurally generate trees. And have it look good and run smoothly from any distance."

STRATEGY.md, "The core and integration", already names it as the proof after Unreal and the forests: each world tree has its own reproducible structure and takes part in the game's interactions, multiplayer and persistence.

## Order of the work

1. `forest-averages-from-the-growth-law`: the distant forest worked out by the growth law. Started 22 Dec 2026 on a branch.
2. `forested-planet-prototype-on-mote`, R3: a real tree and a summed hectare drawn in another engine. Started 22 Dec 2026 on a branch.
3. R1 of this spec: a read-only study of the game. Started 22 Dec 2026.
4. The mod itself, after 1 and 2 give a verdict and the owner says go.

## Findings (host, read on the desk's install, 22 Dec 2026)

- Valheim is installed as the native Linux build, build 27032906, Unity 6000.0.85f2, drawing with Vulkan.
- It runs on Mono, not IL2CPP: `valheim_Data/Managed/assembly_valheim.dll` is an ordinary C# assembly, so a mod can patch it.
- No mod loader is installed.
- Our core has a C interface (`crates/telperion-ffi/include/telperion.h`). A C# mod should be able to load it as a native library. Not tried.

From the web, second-hand, to be checked: a BepInEx 5 pack was rebuilt for Valheim 1.0; existing mods change how far zones are drawn and add simpler meshes for distance.

## Acceptance Criteria

- **R1** A written study, nothing installed and no game file changed. It says how the game places, stores, draws, fells and simplifies its trees, what a mod can replace, how our geometry and our shaders could reach its renderer without the Unity editor if possible, and what blocks us. Each claim is marked as read in the game, read in a source, or unknown.
- **R2** One Telperion tree stands in a test world in place of one of the game's trees, with the game's light, shadow and fog.
- **R3** It can be felled and gives wood as the game's tree does, and it is the same tree after leaving and coming back.
- **R4** Every tree of one species in the loaded area is a Telperion tree from its own seed. Frame time and memory are measured beside the unmodded game on the same spot.
- **R5** The distant forest is drawn from the growth law's averages, with no visible jump on walking up to it.
- **R6** Two players see the same trees.

## Boundaries

- Installing a mod loader or changing anything in the game folder needs the owner's yes. Work uses a copy of the game and a throwaway world, never the owner's worlds or characters.
- No game code or assets in our repository.
- No stand-in trees at a distance.
- The game's constraints do not shape the core (STRATEGY.md).

## Decision Context

- Owner, 22 Dec 2026: Valheim is the long-term goal; prototype on mote first.
- Host: this spec stays parked until the forest prototypes give a verdict, so no unattended run picks it up.

## Open Questions

- Where the mod's code lives: its own repository is the host's recommendation.
- What Iron Gate's modding terms allow. To be read in R1.
