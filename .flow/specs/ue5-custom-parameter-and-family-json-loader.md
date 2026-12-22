# UE 5.9 Custom Parameter and Family JSON Loader

## Problem

`UTelperionTreeComponent` currently exposes `SetPreset(PresetId)` and `BlendPresets(A, B, Alpha)`, which can only load species baked into Telperion's built-in catalogue. Its underlying `RebuildSessionFromParams(const TArray<float>& Params, int32 TargetAge)` helper is private, and `libtelperion_ffi` has no C ABI function to parse Telperion's canonical Family JSON (the format exported by Telperion Studio, MCP coding-harness sessions, and the Community Species Library). As a result, a custom species created in chat or downloaded from the community library cannot be planted directly in Unreal Engine 5.9 without baking a new built-in preset.

## Design Principles

- **One parser, one pipeline:** `telperion-ffi` delegates JSON parsing directly to `telperion_core::params::parse` (with `telperion-core`'s existing `json` feature enabled on the native FFI crate only — zero bytes added to `dist/telperion.wasm`). No duplicate JSON schema or parameter parser in C++ or FFI.
- **Strictly additive C ABI:** Zero breaking changes to any existing struct or function in `crates/telperion-ffi/include/telperion.h`.
- **Fail loudly on invalid input:** Malformed JSON, unknown parameter paths, out-of-range values, wrong parameter array lengths, or unreadable files fail with an explicit error status / `false` return and log message — never silently fall back to a default preset.
- **Minimal diff:** Zero changes to `crates/telperion-core`, `crates/telperion-render`, or the four `.uasset` materials.

## Architecture

### 1. Native FFI (`crates/telperion-ffi`)
- Enable `features = ["json"]` on the `telperion-core` dependency in `crates/telperion-ffi/Cargo.toml` (plus `serde_json` matching the workspace version).
- Add `telperion_params_from_json` in `crates/telperion-ffi/src/params.rs`, exported from `lib.rs` and declared in `crates/telperion-ffi/include/telperion.h`:
  ```c
  /**
   * Parses a Telperion Family JSON document (Studio export, MCP recipe, or
   * Community Library entry containing either a top-level Family object or an
   * envelope with a `"family"` or `"rows"` / `"parameters"` object — check
   * actual Studio/Library JSON export format in `apps/studio/` & `library/`!)
   * through `telperion_core::params::parse`, validates it, and writes its flat
   * catalogue-ordered float parameters into `out_params` (`len == telperion_param_count()`).
   *
   * Optional outputs (`out_seed`, `out_age_years`) may be NULL; when non-NULL
   * they receive the parsed `skeleton.seed` and `age` (rounded to whole years,
   * clamped >= 1 when finite > 0).
   */
  TelperionStatus telperion_params_from_json(
      const char* json_utf8,
      float* out_params,
      uint32_t len,
      uint32_t* out_seed,
      uint32_t* out_age_years
  );
  ```
- Inspect `apps/studio/publish.ts`, `library/schema.ts`, and `crates/telperion-core/src/params.rs` before implementing so `telperion_params_from_json` accepts:
  1. Direct canonical `telperion_core::params::parse` JSON objects (as produced by Studio `.family.json` export and `Family` serialization), AND
  2. Community Library / MCP wrapper JSON envelopes if they wrap the family rows under a documented field (e.g., `params` / `family` / `rows` + optional `seed`/`age`), without ever accepting malformed/unknown keys silently!
- Reject null pointers, invalid UTF-8, wrong `len`, malformed JSON, unknown keys, or invalid parameter bounds cleanly with `TelperionStatus::ErrNullPtr` / `ErrInvalidArg` and a descriptive `telperion_last_error()`.

### 2. Unreal Engine 5.9 Runtime (`plugins/unreal/Telperion`)
- Add an optional `UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species") FString FamilyJsonPath;` on `UTelperionTreeComponent` (empty by default; when non-empty on `BeginPlay` with `bAutoGenerateOnBeginPlay == true`, loads from that `.family.json` file instead of `PresetId` — failing cleanly with an error log if unreadable or invalid, never silently falling back to `PresetId`).
- Expose public Blueprint-callable & C++ APIs on `UTelperionTreeComponent`:
  - `UFUNCTION(BlueprintCallable, Category = "Telperion") bool SetParameters(const TArray<float>& Params);` — validates length (`== telperion_param_count()`) and rebuilds the tree at `InitialAgeYears` using `Seed`.
  - `UFUNCTION(BlueprintCallable, Category = "Telperion") bool LoadFamilyJson(const FString& FamilyJson, bool bUseJsonSeedAndAge = true);` — parses via `telperion_params_from_json`, optionally updates `Seed` and `InitialAgeYears` from the JSON when `bUseJsonSeedAndAge` is true, and rebuilds the tree.
  - `UFUNCTION(BlueprintCallable, Category = "Telperion") bool LoadFamilyJsonFile(const FString& FilePath, bool bUseJsonSeedAndAge = true);` — reads UTF-8 file via `FFileHelper::LoadFileToString` and delegates to `LoadFamilyJson`.
  - `bool InitializeEmptySessionFromParams(const TArray<float>& Params, int32 InSeed, int32 InMaxAgeYears);` — initializes an age-0 live growth session directly from custom parameters (matching `InitializeEmptySession` for presets, enabling competing multi-tree growth with custom chat/library species!).
  - `bool InitializeEmptySessionFromJson(const FString& FamilyJson, int32 InSeedOverride, int32 InMaxAgeYears);` — parses via `telperion_params_from_json` and initializes an age-0 live growth session (uses JSON seed when `InSeedOverride < 0`, else `InSeedOverride`).
  - `UFUNCTION(BlueprintCallable, Category = "Telperion") TArray<float> GetCurrentParameters() const;` — returns a copy of `CurrentParams` so Blueprints/tools can inspect or tweak active parameters.
- Update `docs/unreal-plugin.md` documenting `FamilyJsonPath`, `SetParameters`, `LoadFamilyJson`, `LoadFamilyJsonFile`, `InitializeEmptySessionFromParams`, `InitializeEmptySessionFromJson`, and `GetCurrentParameters`.

## Acceptance Criteria

1. **Rust FFI & C++ Smoke Tests:**
   - Unit tests in `crates/telperion-ffi/src/tests.rs` verifying:
     - Round-trip of canonical Family JSON (including custom non-preset parameter edits, optional/NaN rows, seed & age extraction) produces a valid session & identical grown mesh to building from those parameters directly.
     - Explicit refusal (`ErrNullPtr` / `ErrInvalidArg` + descriptive `telperion_last_error()`) on null pointers, wrong `len`, malformed JSON, unknown parameter path, and out-of-range values.
   - C++ smoke test (`crates/telperion-ffi/tests/ffi_smoke.cpp`) exercises `telperion_params_from_json` and builds a custom-parameter tree session end-to-end.
2. **UE 5.9 Compilation & Runtime Verification:**
   - Rebuild release `libtelperion_ffi.so`, deploy to `plugins/unreal/Telperion/`, compile the UE 5.9 plugin cleanly with `0` errors / `0` warnings under `flock /tmp/telperion-gpu.lock`.
   - Verify `LoadFamilyJson`, `SetParameters`, and `InitializeEmptySessionFromJson` live in UE 5.9 (building a custom non-preset parameter tree — e.g. a modified Sargent-cherry-like custom recipe — and verifying non-zero wood/foliage/flower meshes, `0` material fallbacks, and clean `scripts/ue-visual-qa.sh` pass).
3. **Zero Regressions & Clean Review:**
   - `cargo fmt --all --check`, `cargo test --profile ci -p telperion-ffi`, C++ FFI smoke test pass.
   - Cross-family Flow code review returns **`SHIP`** on `GF-Codex` / `gpt-6.3-astra`.
   - Hosted GitHub Actions CI passes green on the pushed branch, and a clean **Draft PR** is opened (do NOT merge).

## Decision Context

Decided while building, 2026-12-22, from the code the spec said to inspect:

- **Envelope fields are `family` and `family_json` only.** No exporter wraps a family in `rows`, `parameters` or `params`: Studio, `tune export`, the MCP publish payload and a Library submission use `family`, and a Library entry uses `family_json`. A field beside the family that no exporter writes is refused by name.
- **A `seed` or `age` beside the family must match the family's own.** The Library already refuses a mismatch, so the loader never has to choose between two answers.
- **A family that states no value is refused,** whether it is `{}` or holds only empty groups. It would otherwise grow the `ordinary` preset, which the spec's "never silently fall back" rules out. A partial family is accepted, as `params::parse` defines it.
- **`/space` is refused as unknown.** Core still reads the retired engine species' rows and drops them. No Library entry has any.
- **Values are judged as written, then as floats.** A value just past its bound would otherwise round onto it and pass.
- **`FamilyJsonPath` is absolute or relative to the project directory.** `LoadFamilyJsonFile` takes any path Unreal's file API opens.
- **`BeginPlay` grows `FamilyJsonPath` at the file's own seed and age,** the default of `LoadFamilyJsonFile`.
- **A refused document or array keeps the current tree.** The component replaces its session, parameters, seed and age only once the new tree's mesh exists.
- **`telperion_params_validate` is one more additive C function.** `telperion_session_create` turns any number into a switch or a count, so an array with a switch of 2 grew a tree. Refusing it there would change an existing function, which the spec rules out. The component calls the new function before it uses an array.

Evidence: `.flow/evidence/ue5-custom-parameter-and-family-json-loader/RESULT.md`.
