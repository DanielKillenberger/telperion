---
id: windows-build-of-the-unreal-plugin
title: Windows build of the Unreal plugin
after: [release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip]
---

# Windows build of the Unreal plugin

## Goal

A Windows user downloads the Telperion plugin for Unreal 5.9 and it works without building anything, as the Linux zip of 0.6.0 does.

Owner, 22 Dec 2026: "Linux zip now, Windows as a follow-up". Parked until a Windows machine with Unreal 5.9 is available.

## Checked (host, 22 Dec 2026, master at `a67eae2e5`)

- `TelperionRuntime.Build.cs` has a Win64 branch that expects `telperion_ffi.dll` and `telperion_ffi.dll.lib`.
- No workflow runs on Windows, so neither the library nor the plugin is known to build or run there.

## Acceptance Criteria

- **R1** CI builds `telperion_ffi.dll` on Windows and runs the FFI tests there.
- **R2** The plugin is packaged for Win64 with Unreal 5.9 on Windows, by the release script's Windows counterpart.
- **R3** The zip, unpacked into an empty Unreal 5.9 project on a Windows machine without this repository, loads, grows a tree and cooks. A still is looked at.
- **R4** The zip and its sha256 are attached to a GitHub release, and the docs name Windows as supported.

## Boundaries

- No macOS build and no Fab marketplace listing.

## Decision Context

- The Linux release does not wait for this (owner, 22 Dec 2026).

## Open Questions

- Which Windows machine with Unreal 5.9 builds and tests it?
