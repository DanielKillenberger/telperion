#pragma once

#include "CoreMinimal.h"
#include "Components/SceneComponent.h"
#include "ProceduralMeshComponent.h"
#include "Engine/OverlapResult.h"
#include "TelperionCut.h"
#include "TelperionFFIWrappers.h"
#include "TelperionTreeComponent.generated.h"

class UProceduralMeshComponent;
class UStaticMeshComponent;
class UInstancedStaticMeshComponent;
class UCapsuleComponent;
class UMaterialInterface;
class UMaterialInstanceDynamic;
class UStaticMesh;
class UTexture2D;
class ATelperionTreeActor;
class FTelperionYearBuild;
class UTelperionTreeComponent;
struct FTelperionPlanting;
struct FTelperionCut;
struct FTelperionDraftSettings;
struct FTelperionPiece;
struct FTelperionTreeDraft;
struct FTelperionYear;
struct FTelperionYearRequest;

USTRUCT(BlueprintType)
struct TELPERIONRUNTIME_API FTelperionStrikeOutcome
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    bool bHit = false;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    int32 LimbId = -1;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    float CutDepth = 0.0f;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    float StiffnessFactor = 1.0f;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    bool bFractured = false;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    bool bTrunkFelled = false;
};

DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FTelperionTreeReady, UTelperionTreeComponent*, Tree, bool, bStands);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTelperionPieceFell, ATelperionTreeActor*, Piece);

/**
 * Always-physical botanical tree component backed by libtelperion_ffi.
 *
 * Builds procedural wood (with per-vertex limb_id, tangents, UVs, and bark
 * maturation), hardware-instanced 3D leaves and flowers, and per-limb collision
 * capsules. Every frame—whether standing, being chopped, falling via Chaos
 * physics, or resting on sloped terrain—gathers overlapping UE5 actors/rocks/
 * neighbor trees and Landscape ground-plane traces, feeds body acceleration and
 * contacts into telperion_wind_step, and updates deformed wood & foliage live.
 */
UCLASS(ClassGroup = (Telperion), meta = (BlueprintSpawnableComponent))
class TELPERIONRUNTIME_API UTelperionTreeComponent : public USceneComponent
{
    GENERATED_BODY()

public:
    UTelperionTreeComponent();

    virtual void BeginPlay() override;
    virtual void EndPlay(const EEndPlayReason::Type EndPlayReason) override;
    virtual void PostLoad() override;
    virtual void OnRegister() override;
    virtual void OnUnregister() override;
#if WITH_EDITOR
    virtual void PreSave(FObjectPreSaveContext SaveContext) override;
#endif
    virtual void TickComponent(
        float DeltaTime,
        ELevelTick TickType,
        FActorComponentTickFunction* ThisTickFunction
    ) override;

    /** Preset species ID from Telperion's catalogue (e.g. "oregon-white-oak", "norway-spruce"). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    FString PresetId = TEXT("oregon-white-oak");

    /** Optional Family JSON file (Studio, MCP or Library export) that BeginPlay grows instead of PresetId, at the
     *  file's own seed and age. Absolute, or relative to the project directory (e.g. "Content/Species/my-cherry.family.json").
     *  A file that cannot be read or parsed logs an error and grows no tree. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    FString FamilyJsonPath;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    int32 Seed = 42;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species", meta = (ClampMin = "1", ClampMax = "250"))
    int32 InitialAgeYears = 18;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species", meta = (ClampMin = "1", ClampMax = "400"))
    int32 MaxAgeYears = 80;

    /** Fractional progress within the committed year in (0, 1] (1.0 = preset display phase, typically summer or peak bloom). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Phenology", meta = (ClampMin = "0.001", ClampMax = "1.0"))
    float SeasonFraction = 1.0f;

    /** Animate successive years on the GPU when FinalizeGrowthMesh swaps meshes. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Growth")
    bool bEnableIntraYearGrowthTransition = false;

    /** Set the current transition fraction. One shows the complete committed tree. */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Growth")
    void SetGrowthProgress(float Progress);

    /** Optional custom Substrate/Lumen materials for bark, leaves, and flowers. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> BarkMaterial = nullptr;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> LeafMaterial = nullptr;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> FlowerMaterial = nullptr;

    /** Replaces the wood a cut lays bare. Its UVs are TelperionWoodDraft.cpp's PackCuts. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> CutWoodMaterial = nullptr;

    /** Optional overrides for 3D leaf/flower meshes; built procedurally from FFI when null. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UStaticMesh> LeafStaticMeshOverride = nullptr;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UStaticMesh> FlowerStaticMeshOverride = nullptr;

    /** Enables continuous Landscape / world-static ground plane tracing for underside branches. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    bool bEnableTerrainContacts = true;

    /** Enables continuous actor / pawn / rock / neighbor tree sphere contacts. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    bool bEnableActorContacts = true;

    /** Ground-plane restoring stiffness fed to telperion_wind_apply_ground_planes. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics", meta = (ClampMin = "0.1"))
    float TerrainContactStiffness = 1.4f;

    /** Ground-plane tangential sliding friction fed to telperion_wind_apply_ground_planes. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics", meta = (ClampMin = "0.0"))
    float TerrainContactFriction = 0.4f;

    /** Whether BeginPlay plants a tree from FamilyJsonPath or PresetId (set false for spawned detached pieces). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    bool bAutoGenerateOnBeginPlay = true;

    /** Actor class spawned when a branch is severed or the trunk is felled. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    TSubclassOf<ATelperionTreeActor> DetachedPieceClass;

    /** A cut can go through limbs beside the trunk too, and then lets go of several stems. Each from this weight up
     *  is a piece of its own, a body that lands and rolls. Lighter ones share one actor without a body, in which each
     *  falls to the ground by itself, through all but that. The heaviest stem of a cut is a piece whatever it weighs,
     *  so a twig pruned alone comes by OnPieceFell. A body weighs 50 g at least. 0 makes every twig a piece, which can
     *  be hundreds of actors high in a crown. The 1 kg is chosen by eye and cost, not taken from a source. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics",
        meta = (DisplayName = "Smallest Piece", ClampMin = "0.0", Units = "kg"))
    float SmallestPieceKg = 1.0f;

    /** Opt-in O(N_vertices + N_leaves) CPU deformation fallback for custom materials that do not read LimbPoseTex.
     *  Defaults to false so trees deform on the GPU in O(N_limbs) via LimbPoseTex WPO. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    bool bUseCpuPoseFallback = false;

    /** Render wood via UStaticMeshComponent with direct FStaticMeshRenderData (HWRT BLAS + multi-LOD).
     *  Set false to force legacy UProceduralMeshComponent wood (also used automatically if bUseCpuPoseFallback). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering")
    bool bUseStaticMeshWood = true;

    /** Draw far wood with fewer sides and rings. Every level keeps each twig that carries a leaf. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering")
    bool bEnableMultiLodWood = true;

    /** Distance in cm beyond which UE disables WorldPositionOffset on wood and foliage (0 = never disable). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering", meta = (ClampMin = "0.0"))
    float WindWpoDisableDistanceCm = 3200.0f;

    /** Evaluate dynamic WPO in Hardware Ray Tracing BLAS updates for wood and foliage.
     *  Defaults to false so trees use static HWRT BLAS proxies for Lumen GI and RT shadows
     *  without per-frame dynamic RT rebuild overhead on dense forests (raster & velocity keep live WPO). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering")
    bool bEvaluateWpoInRayTracing = false;

    /** How many pixels at 1080p a coarser level of a broad leaf may be off its finest one, its outline included.
     *  Higher is cheaper and more angular: at 3 a beech's leaves show corners from 5 m away, at 6.4 from 1.6 m.
     *  Needles, scales and flowers keep to a pixel or two of their own, however high this is. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering", meta = (ClampMin = "0.25", ClampMax = "16.0"))
    float FoliageLodPixelError = 1.0f;

    /** Merge the coarse canopy into StaticMesh BLASes for Hardware Ray Tracing when HWRT is active: one for an
     *  evergreen, at most eight for a tree that sheds, instead of 10k-30k individual leaf TLAS instances. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering")
    bool bUseMergedFoliageRayTracingProxy = true;

    /** Minimum wood segment radius (meters) included in the built mesh (0 = keep all hairline shoots). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering", meta = (ClampMin = "0.0", ClampMax = "0.05"))
    float MinWoodRadiusMeters = 0.0f;

    /** Maximum radial ring segments on wood cylinders (0 = uncapped native core detail; 8-12 recommended for dense forests). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering", meta = (ClampMin = "0", ClampMax = "32"))
    int32 WoodRadialSegmentsCap = 0;

    /** Dynamic power-of-two width x 10 PF_A32B32G32R32F texture updated every tick:
     *  Rows 0..4 = Limb poses (RestPivot/InvLen, DefPivot/Gust, BaseQuat, Dir/Flex, Bend/GroundPinCm),
     *  Rows 5..6 = Twig whip/core/reach/root, Rows 7..9 = 8 spring slots plus independent live colliders.
     *  Automatically bound as "LimbPoseTex" on component MIDs (identity when bUseCpuPoseFallback). */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Rendering")
    UTexture2D* GetLimbPoseTexture() const { return LimbPoseTexture; }

    /** Width (power-of-two texels) of GetLimbPoseTexture(); bound as "LimbPoseTexWidth". */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Rendering")
    int32 GetLimbPoseTextureWidth() const { return LimbPoseTextureWidth; }

    // ---- Blueprint-callable botanical & physical API ----

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool StepYears(int32 Years);

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool SetPreset(const FString& NewPresetId);

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool BlendPresets(const FString& PresetIdA, const FString& PresetIdB, float Alpha);

    /** Changes parameters by their path, such as "/canopy/scatter" = 40, and rebuilds the tree once at Seed and
     *  InitialAgeYears. docs/parameters.md lists the paths. A switch is 0 or 1. "/skeleton/seed" and "/age" set the
     *  two properties. A name or value it refuses returns false, logs why, and keeps the current tree. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool ChangeParameters(const TMap<FString, double>& Rows);

    /** Opens a saved tree, an older one too, and rebuilds the tree from it. FamilyJson states the whole tree;
     *  to change some of its parameters, use ChangeParameters.
     *  bUseJsonSeedAndAge also takes Seed and InitialAgeYears from the document.
     *  A document it refuses returns false, logs why, and keeps the current tree. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool LoadFamilyJson(const FString& FamilyJson, bool bUseJsonSeedAndAge = true);

    /** LoadFamilyJson on a UTF-8 file. FilePath is any path Unreal's file API opens, such as FPaths::ProjectContentDir() / Name. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool LoadFamilyJsonFile(const FString& FilePath, bool bUseJsonSeedAndAge = true);

    /** The tree on screen as Family JSON: every parameter, its seed and its age in years. LoadFamilyJson grows it
     *  again, the Studio opens it. Cuts and neighbours are not in it. Empty before the first tree and on a felled piece. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    FString GetFamilyJson() const;

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool SetSeason(float NewSeasonFraction);

    /**
     * Delivers a physical axe swing at WorldPoint along WorldDir:
     * injects a localized + crown shockwave impulse and deepens structural notch
     * damage scaled by limb radius. A strike that breaks the limb cuts it there with an axe,
     * as CutTree does, and throws the piece the way of the blow.
     */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    FTelperionStrikeOutcome ApplyAxeStrike(
        FVector WorldPoint,
        FVector WorldDir,
        float ImpulseNs = 45.0f,
        float CutWidthMeters = 0.05f
    );

    /** Cuts the branch nearest WorldPoint with a chainsaw, in one go. True when it was cut through. */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    bool PruneAtPoint(FVector WorldPoint, FVector WorldDir, float RadiusMeters = 0.15f);

    /**
     * Cuts the tree along a plane through WorldPoint. WorldNormal is the way out of what falls: straight down
     * fells the tree or takes its top. The cut is made on a worker. The whole tree stays drawn until both halves
     * are ready and in the scene, which takes the piece a few frames more. A plane that goes through limbs beside
     * the trunk too lets go of several pieces at once, see SmallestPieceKg. A frame after they are shown, OnPieceFell
     * hands each over, a body with its real weight. Until then its actor is not to be touched. Where no wood is
     * behind the plane nothing happens. The tree grows on from the cut. False on a fallen piece, which is not cut
     * again, and before the first tree.
     */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    bool CutTree(FVector WorldPoint, FVector WorldNormal, ETelperionCutTool Tool = ETelperionCutTool::Chainsaw);

    /** Something came off the tree and falls now: by CutTree, PruneAtPoint or a strike that went through. It is called
     *  for each piece of a cut, all in one frame and in no set order; PhysicsRoot->GetMass() tells the trunk. */
    UPROPERTY(BlueprintAssignable, Category = "Telperion|Physics")
    FTelperionPieceFell OnPieceFell;

    /** The stems of a cut too light for a piece of their own (SmallestPieceKg) fall now, all in this one actor. Its
     *  PhysicsRoot is no body. Called in the frame of OnPieceFell, and not at all where there are none. */
    UPROPERTY(BlueprintAssignable, Category = "Telperion|Physics")
    FTelperionPieceFell OnTwigsFell;

    /** Every cut this tree has had since it was planted, for a saved game. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    TArray<FTelperionCutRecord> GetCuts() const { return CutRecords; }

    /** Grows the tree again to the age it has, with these cuts, each in its year. No piece falls. With
     *  GetFamilyJson and LoadFamilyJson this brings a saved tree back; its neighbours are not remembered.
     *  A cut later than the tree is old returns false and leaves the tree as it is. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool ApplyCuts(const TArray<FTelperionCutRecord>& Cuts);

    /** Initializes an age-0 growth session for live competing multi-tree growth stepping. */
    bool InitializeEmptySession(const FString& InPresetId, int32 InSeed, int32 InMaxAgeYears);

    /** InitializeEmptySession from a Family JSON document, at its own seed when InSeedOverride is negative. */
    bool InitializeEmptySessionFromJson(const FString& FamilyJson, int32 InSeedOverride, int32 InMaxAgeYears);

    /** Sets competing neighbor crowns / obstacles on the live growth session.
     *  While StepGrowthYearAsync builds, they are kept for the years after that one.
     *  An obstacle out of range returns false and keeps the ones before. */
    bool SetGrowthObstacles(const TArray<TelperionObstacle>& Obstacles);

    /** Advances the growth session by Years without rebuilding render geometry yet. */
    bool StepGrowthYearOnly(int32 Years, int32* OutCommittedAge = nullptr);

    /**
     * Grows Years and builds the tree on a worker thread, while the current tree stays drawn, moving and
     * cuttable. Years 0 builds the session's own year, as FinalizeGrowthMesh does. TickComponent commits the
     * tree when it is ready; a component that does not tick calls CommitGrowthBuild itself. One build runs at
     * a time: false while one does, while GrowthYearsAhead builds wait to be shown, or without a session.
     * docs/unreal-plugin.md lists what each call does meanwhile.
     */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Growth")
    bool StepGrowthYearAsync(int32 Years = 1, bool bFastGrowthStep = false);

    /**
     * How many StepGrowthYearAsync builds may be in work or waiting to be shown, however many years each
     * grows. More than 1 lets a component that commits on its own beat start the next year as soon as the
     * last one is built, so a year that takes longer than the beat is ready in time. Every build waiting
     * holds its whole tree in memory.
     */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Growth", meta = (ClampMin = "1"))
    int32 GrowthYearsAhead = 1;

    /** Whether a tree is still to be shown: the one BeginPlay planted, one of StepGrowthYearAsync, or one with a cut. */
    UFUNCTION(BlueprintPure, Category = "Telperion|Growth")
    bool IsGrowthBuildRunning() const { return Planting.IsValid() || !YearBuilds.IsEmpty(); }

    /** Whether a tree stands here. BeginPlay only plants it: it is made on a worker, one tree of the level after the
     *  other and the nearest to the player first, and shown when it is ready. CommitGrowthBuild(true) waits for it.
     *  docs/unreal-plugin.md lists what each call does until then. */
    UFUNCTION(BlueprintPure, Category = "Telperion")
    bool IsTreeReady() const { return Mesh.IsValid(); }

    /** Called once in a play, when the first tree is on screen (bStands is true) or cannot be made (bStands is
     *  false, and the log says why). Later rebuilds answer by what they return.
     *  The tree BeginPlay plants is never answered before BeginPlay has ended, so an event bound there is in time. */
    UPROPERTY(BlueprintAssignable, Category = "Telperion")
    FTelperionTreeReady OnTreeReady;

    /** Shows the tree StepGrowthYearAsync or a cut built, if it is ready, or once it is when bWait is set. True when one was shown.
     *  Without bWait each call brings one part of a cut's piece into the scene, and the one after the last shows both halves. */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Growth")
    bool CommitGrowthBuild(bool bWait = false);

    /** Queries the current tree crown summary in local Telperion coordinates (meters).
     *  While StepGrowthYearAsync builds, the summary of the year before the next one to show. */
    bool GetCrownSummary(TelperionCrownSummary& OutSummary) const;

    /** Rebuilds render geometry and wind solver from the current growth session.
     *  When bFastGrowthStep is true, skips coarse wood LODs and capsule rebuild overhead for rapid annual stepping. */
    bool FinalizeGrowthMesh(bool bFastGrowthStep = false);

    /** Uploads current LimbPoseTex (limb poses + twig poses + impulses + live colliders) to GPU immediately. */
    void UpdateGpuPosesNow();

    /** Sets explicit local-space wind contacts on the active solver (bypasses world overlap query for one step).
     *  Optional PhysicalRadiiMeters carries each contact's solid collider radius for GPU surface clearance. */
    void SetCustomWindContacts(
        const TArray<TelperionContact>& Contacts,
        const TArray<float>& PhysicalRadiiMeters = TArray<float>());

    /** Evaluates the exact GPU deformed local UE position (cantilever + flex_twig + collider clearance). */
    FVector EvaluateDeformedPointLocal(uint32 LimbId, const float RestPosT[3]) const;

    /** Evaluates the exact GPU deformed local UE position for a foliage blade vertex
     *  (pivot cantilever + flex_twig + rigid pivot clearance + rotated blade offset). */
    FVector EvaluateDeformedFoliageVertexLocal(
        uint32 LimbId,
        const float RestPivotT[3],
        const FVector& RestBladeOffsetLocalUE) const;

    TelperionWindSolver* GetWindSolver() const { return Solver.Get(); }
    TelperionMesh* GetTelperionMesh() const { return Mesh.Get(); }

    UProceduralMeshComponent* GetWoodMeshComponent() const { return WoodMesh; }
    UStaticMeshComponent* GetWoodStaticMeshComponent() const { return WoodStaticMeshComponent; }
    UPrimitiveComponent* GetActiveWoodComponent() const;
    UInstancedStaticMeshComponent* GetLeafInstancesComponent() const { return LeafInstances; }
    UInstancedStaticMeshComponent* GetFlowerInstancesComponent() const { return FlowerInstances; }
    /** How many days off the season its fruit hangs, and how far apart the two days are it hangs between, 0 on one;
     *  a year of each on a tree without fruit. */
    FVector2D GetFruitDays() const;
    /** The stalks several flowers share; null until a tree has some. */
    UInstancedStaticMeshComponent* GetRachisInstancesComponent() const { return RachisInstances; }
    /** The crown's ray-traced shadow, the leaves that stay on longest first. */
    TArray<UStaticMeshComponent*> GetLeafShadowPieces() const;
    UStaticMeshComponent* GetLeafRtProxyComponent() const;
    UStaticMesh* GetLeafRtProxyMesh() const;
    const TArray<TObjectPtr<UCapsuleComponent>>& GetLimbCapsules() const { return LimbCapsules; }

    /** Returns LOD0 Section 0 MaterialIndex for the active leaf/flower static mesh (-1 if unbound). */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Rendering")
    int32 GetLeafSectionMaterialIndex() const;

    UFUNCTION(BlueprintCallable, Category = "Telperion|Rendering")
    int32 GetFlowerSectionMaterialIndex() const;

    /** Total simulation seconds stepped by TickComponent (used by benchmarks to verify live ticks). */
    double GetSimElapsedSeconds() const { return SimElapsedSeconds; }

    /** Assigns cookable built-in default assets (used by module startup and CDO/fracture wiring). */
    void AssignBuiltInDefaults(
        UTexture2D* InIdentityTex,
        UMaterialInterface* InBarkMat,
        UMaterialInterface* InFoliageMat,
        UMaterialInterface* InFoliageRtMat = nullptr,
        UMaterialInterface* InCutWoodMat = nullptr
    );

private:
    friend class UTelperionNursery;

    /** Opens the family BeginPlay names and lets the tree wait its turn. False where it cannot be opened. */
    bool Plant();
    /** Begins the tree that waits its turn, if one does. */
    void StartPlanting();
    /** Whether the worker has the tree BeginPlay asked for. */
    bool IsBeingPlanted() const;
    void TellReady(bool bStands);
    /** OnTreeReady has been called in this play. */
    bool bToldReady = false;
    /** False, with a line in the log, before the first tree. */
    bool TreeStands(const TCHAR* Asked) const;
    /** The tree BeginPlay asked for, until its build begins. Its family is empty where it could not be opened. */
    TSharedPtr<FTelperionPlanting> Planting;

    void EnsureRenderSubcomponents();
    UInstancedStaticMeshComponent* MakeFoliageInstances(const TCHAR* Name);
    UStaticMeshComponent* MakeShadowPiece();

    // Growing and building a tree (TelperionTreeComponentGrowth.cpp).
    bool RebuildSession(const FString& Family, int32 TargetAge, const TArray<FTelperionCutRecord>& Cuts = {});
    /** RebuildSession at another seed and age, which the component keeps only if the tree stands. */
    bool RebuildAt(const FString& Family, int32 NewSeed, int32 NewAgeYears);
    bool StartEmptySession(const FString& Family, int32 InSeed, int32 InMaxAgeYears);
    FTelperionYearRequest YearRequest(int32 Years, bool bFastGrowthStep) const;
    bool RebuildMeshAndSolver(int32 Years = 0, bool bFastGrowthStep = false);
    /** `OutWhole` is given for this tree after a cut: it sways on as it did, and its solver from before goes there. */
    void CommitYear(FTelperionYear&& Year, bool bPreserveDamage, bool bFastGrowthStep, FTelperionWindSolver* OutWhole = nullptr);
    void AbandonGrowthBuild();
    bool ReadSeasonState();
    /** The years being built, the next one to show first. The last one holds the session. */
    TArray<TSharedPtr<FTelperionYearBuild>> YearBuilds;
    bool CommitGrowthBuilds(int32 Count, bool bWait);
    /** Shows the newest year asked for, whatever comes before it, and every cut, and takes the session back. */
    void CommitNewestGrowthBuild();
    /** Hands `From`, which it leaves empty, to a worker. */
    void LaunchBuild(FTelperionSession& From, FTelperionYearRequest&& Request);
    void PlaceHeldObstacles(const FTelperionSession& On);
    /** The same parameters one year old: answers for the session while the build holds it. */
    const FTelperionSession& Seedling();
    FTelperionSession SeedlingSession;
    TOptional<TArray<TelperionObstacle>> HeldObstacles;

    // Cutting the tree (TelperionTreeComponentCut.cpp).
    FTelperionStrikeOutcome Strike(
        const FVector& WorldPoint, const FVector& WorldDir, float ImpulseNs, float CutWidthMeters, ETelperionCutTool Tool);
    bool FindNearestLimb(const FVector& LocalTelperionPoint, uint32& OutLimbId, float& OutChordS) const;
    /** Asks for a cut wherever a strike has just gone through. False when none has, or this is a fallen piece. */
    bool TakeBreaks(ETelperionCutTool Tool);
    /** The limb of a break, where it is on a tree grown on since. */
    void BreakAgain(const FTelperionCut& Cut);
    /** Begins the cuts asked for, once no build holds the session. */
    void StartCuts();
    /** `Whole` is the solver of the tree before the cuts. `bNow` lets the pieces fall in this call instead of a frame later. */
    void CommitCuts(FTelperionYear& Year, const FTelperionWindSolver& Whole, bool bNow);
    /** A solver whose broken limbs are whole again, after cuts that met no wood. */
    void HealSolver();
    /** Asked for and not begun. */
    TArray<TSharedPtr<FTelperionCut>> WaitingCuts;
    TArray<FTelperionCutRecord> CutRecords;
    bool bIsDetachedPiece = false;
    /** A piece of light stems that fall each by itself: every limb of its solver is one. */
    bool bTwigs = false;
    bool bTwigsHaveGround = false;

    // What a cut took off, on its way into the scene (TelperionTreeComponentFall.cpp).
    /** An empty piece of this tree, waiting far below it. */
    ATelperionTreeActor* SpawnPiece();
    /** Brings a frame's share of the first build's pieces into the scene. True once none is missing. */
    bool PreparePieces();
    /** One part of the piece in the making, or the next piece's actor. False where there is none left. */
    bool PreparePart(TArray<FTelperionPiece>& Pieces);
    /** On a piece: takes its next part, for the renderer needs too long for all of them in one frame. False once it has all. */
    bool TakePart(FTelperionPiece& Piece);
    void DropPieces(TArray<FTelperionPiece>& Pieces, const FTelperionWindSolver& Whole, bool bNow);
    /** On a piece: goes to its place on `Tree`, bent as `Whole` held it there, and falls a frame later, or `bNow`. */
    void ComeFrom(UTelperionTreeComponent* Tree, const FTelperionPiece& Piece, const FTelperionWindSolver& Whole, bool bNow);
    void Fall();
    /** The pieces of the first build that wait. */
    TArray<TWeakObjectPtr<ATelperionTreeActor>> Falling;
    TWeakObjectPtr<UTelperionTreeComponent> CutFrom;
    int32 PartsTaken = 0;
    double FallMassKg = 0.0;
    FVector FallCentre = FVector::ZeroVector;
    FVector FallCmPerS = FVector::ZeroVector;
    uint64 FallFrame = 0u;
    bool bToFall = false;

    // Putting a drafted tree on screen (TelperionTreeComponentCommit.cpp).
    FTelperionDraftSettings DraftSettings(bool bFastGrowthStep) const;
    void RedrawMesh();
    void CommitDraft(FTelperionTreeDraft&& Draft, bool bFastGrowthStep, bool bAnimated);
    /** One of the parts CommitDraft is made of, from 0. False once there is none left. */
    bool CommitDraftPart(FTelperionTreeDraft& Draft, int32 Part, bool bFastGrowthStep, bool bAnimated);
    /** The components, materials and wood, with everything the parts after it are drawn by. */
    bool CommitFrame(FTelperionTreeDraft& Draft, bool bAnimated);
    void CommitPoses(FTelperionTreeDraft& Draft);
    bool ReadMeshMaterials(FTelperionTreeDraft& Draft);
    void CommitWood(FTelperionTreeDraft& Draft);
    void CommitCutWood(const FTelperionTreeDraft& Draft);
    void CommitElements(FTelperionTreeDraft& Draft);
    void CommitFoliage(FTelperionTreeDraft& Draft);
    /** The texture its flowers' year is read from, and what keeps its fruit gliding (TelperionFruit.h). */
    void CommitFruit(struct FTelperionFruitDraft& Draft);
    void BindFruit();
    void MoveFruit(float DeltaTime);
    /** The mesh with or without petals, as the season asks. */
    void ShowFlowerMesh();
    TSharedPtr<const class FTelperionFruit, ESPMode::ThreadSafe> Fruit;
    TSharedPtr<class FTelperionFruitGlide> FruitGlide;
    void MakeShadowPieces(const FTelperionTreeDraft& Draft);
    void ApplyShadowPieceVisibility();
    /** The tree on screen: its rest geometry, and the keys of the element meshes it is drawn with. */
    TSharedPtr<FTelperionTreeDraft> Drawn;

    /** The age of the tree on screen, or of the one BeginPlay planted until that stands. */
    uint32 MeshAge = 0;
    bool bGrowthTransitionActive = false;
    float GrowthFold = 0.f;
    int32 GrowthLeafIndex = INDEX_NONE;
    int32 GrowthBarkIndex = INDEX_NONE;
    void RebuildLimbCapsules();
    void ApplySeasonalMaterialState();
    /** Whether a flower, or a fruit, is there this day of the year. */
    bool ShowsFlowers() const;
    /** Leaves farther than this many centimetres stand still and at their built size; 0 moves all of them. */
    int32 LeafMotionDistance() const;
    /** Farther than this many centimetres wood and flowers stand still; 0 moves all of them. */
    int32 MotionDistance() const;
    void ApplyWpoDistanceSettings();

    void UpdateBodyMotion(float DeltaTime);
    void GatherActorContacts();
    void GatherTerrainGroundPlanes();
    void FindGroundUnderTwigs(const UWorld& World);
    void ApplyLimbPosesToGeometry();
    bool EnsureLimbPoseTexture(uint32 PoseCount);
    void UpdateLimbPoseTexture(const TelperionLimbPose* Poses, uint32 PoseCount);
    UMaterialInterface* DefaultCutWood() const;
    void RefreshMaterialInstances();
    void ApplyProceduralMaterialParameters();
    void BindLimbPoseParameters();
    void ApplyLimbPosesCpuFallback(const TelperionLimbPose* Poses, uint32 PoseCount);
    void UpdateLimbCapsules(const TelperionLimbPose* Poses, uint32 PoseCount);

    UPROPERTY(Transient)
    TObjectPtr<UProceduralMeshComponent> WoodMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMeshComponent> WoodStaticMeshComponent = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedWoodMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UInstancedStaticMeshComponent> LeafInstances = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UInstancedStaticMeshComponent> FlowerInstances = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UInstancedStaticMeshComponent> RachisInstances = nullptr;

    UPROPERTY(Transient)
    TArray<TObjectPtr<UCapsuleComponent>> LimbCapsules;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedLeafMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedFlowerMesh = nullptr;

    /** Drawn in its place while no petal can show. */
    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedFruitMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedRachisMesh = nullptr;

    UPROPERTY(Transient)
    TArray<TObjectPtr<UStaticMeshComponent>> ShadowPieces;

    /** The colouring clock at which each shadow piece in use hides; one entry per piece. */
    TArray<float> ShadowPieceHidesAt;

    bool bStaticWoodActive = false;
    bool bHasPendingCustomContacts = false;
    TelperionSeasonState CachedSeasonState{};
    bool bHasCachedSeasonState = false;
    bool bMaterialParamsDirty = true;
    bool bSeasonUniformsBound = false;
    bool bFlowerUniformsBound = false;
    bool bLeafRtColorBound = false;
    FLinearColor LastBoundLeafPhase = FLinearColor(-1.0f, -1.0f, -1.0f, -1.0f);
    FLinearColor LastBoundSeasonLeaf = FLinearColor(-1.0f, -1.0f, -1.0f, -1.0f);
    FLinearColor LastBoundFlowerClock = FLinearColor(-1.0f, -1.0f, -1.0f, -1.0f);
    FLinearColor LastBoundLeafRtColor = FLinearColor(-1.0f, -1.0f, -1.0f, -1.0f);

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInBarkMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInFoliageMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInFoliageRtMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInCutWoodMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UTexture2D> BuiltInIdentityPoseTexture = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> LimbPoseTexture = nullptr;

    /** The pose the last frame was drawn with: where a motion vector starts. */
    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> LimbPoseTexturePrev = nullptr;

    int32 LimbPoseTextureWidth = 0;

    /** On a tree that flowers. */
    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> FruitTexture = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> BarkMID = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> LeafMID = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> FlowerMID = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> LeafRtMID = nullptr;

    /** Only on a tree with cut wood to show. */
    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> CutWoodMID = nullptr;

    /** What CutWoodMID reads of the tree's cuts. */
    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> CutRowsTexture = nullptr;

    TWeakObjectPtr<UMaterialInterface> CutWoodMIDSource;
    TWeakObjectPtr<UMaterialInterface> BarkMIDSource;
    TWeakObjectPtr<UMaterialInterface> LeafMIDSource;
    TWeakObjectPtr<UMaterialInterface> FlowerMIDSource;
    TWeakObjectPtr<UMaterialInterface> LeafRtMIDSource;
    FLinearColor CachedFlowerColor = FLinearColor(0.95f, 0.80f, 0.85f, 1.0f);
    TelperionProceduralPbrInfo CachedPbrInfo{};
    bool bHasCachedPbrInfo = false;
    TelperionUnifiedMaterialParams CachedUnifiedMaterial{};
    float LeafBackPubescence{};
    float LeafPhase[4]{};
    float BladeVariation[2]{};
    float LeafPoseParams[4]{};
    float Shedding[4][4]{};
    float BarkRows[20][4]{};
    TelperionStalkParams StalkParams{};
    bool bHasCachedUnifiedMaterial = false;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> CachedBarkAtlasA = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> CachedBarkAtlasB = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> CachedLeafAtlasA = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> CachedLeafAtlasB = nullptr;

    // Native RAII FFI handles.
    FTelperionSession Session;
    FTelperionMesh Mesh;
    FTelperionWindSolver Solver;
    /** The parameters the tree was grown from, and its seed. Its age is MeshAge. */
    FString CurrentFamily;

    struct FSavedLimbDamage
    {
        FVector PivotT;
        float ChordS = 0.0f;
        float CutDepthRatio = 0.0f;
        FVector NotchDirT = FVector::DownVector;
    };

    TArray<FSavedLimbDamage> SnapshotIntactDamage() const;
    void RestoreSavedDamage(const TArray<FSavedLimbDamage>& Saved);
    struct FCapsuleRef
    {
        float A[3];
        float B[3];
        float Radius;
        uint32 LimbId;
        FVector LastLocUE = FVector::ZeroVector;
        FQuat LastRotUE = FQuat::Identity;
    };

    TArray<FTransform> ScratchLeafTransforms;
    TArray<FTransform> ScratchFlowerTransforms;
    TArray<FCapsuleRef> CapsuleRefs;
    /** They stand as the tree was built, not yet as the wind holds it. */
    bool bCapsulesAtRest = false;

    bool bCpuFallbackActive = false;

    // Contact & ground-plane throttling state.
    struct FLiveCollider
    {
        FVector3f Center;
        float Radius;
        FVector3f Push;
        FVector3f Travel;
        int64 Source;
    };
    TArray<FLiveCollider, TInlineAllocator<8>> LiveColliders;
    TArray<FLiveCollider, TInlineAllocator<8>> PreviousColliders;
    TArray<TelperionContact> ActorContacts;
    TArray<FOverlapResult> ActorOverlaps;
    void BeginLiveContacts();
    void AddLiveCollider(const TelperionContact& Contact, float RadiusMeters, int64 Source);
    FVector ClearPivot(const FVector& Point) const;

    // The limb pose texture and last frame's (TelperionTreeComponentPose.cpp).
    struct FPoseUpload;
    using FPosePtr = TSharedPtr<FPoseUpload, ESPMode::ThreadSafe>;
    FPosePtr FreePoseUpload();
    void SendPose(UTexture2D* Texture, const FPosePtr& Pose, const FPosePtr& Held);
    void KeepLastFramesPose();
    void ForgetPoses();
    void WidenPoses();
    void BindPoseCounts();
    TArray<FPosePtr> PoseUploads;
    /** What LimbPoseTexture and LimbPoseTexturePrev hold. */
    FPosePtr DrawnPose;
    FPosePtr LastFramesPose;
    /** The frame LastFramesPose was last brought up to, and the last whose poses have no past. */
    uint64 PoseFrame = 0u;
    uint64 SeedFrame = 0u;
    FDelegateHandle BeginFrameHandle;
    /** The twig slots and colliders bound for this frame's pose and last frame's. */
    FIntVector4 BoundPoseCounts = FIntVector4(-1, -1, -1, -1);
    float ActiveContactTimer = 0.0f;
    uint32 ContactTickCounter = 0u;
    bool bActorContactsCleared = false;
    bool bTerrainPlanesCleared = false;

    // Rigid-body motion tracking for R1 inertial deceleration coupling.
    bool bHasPrevMotion = false;
    FVector PrevWorldPos = FVector::ZeroVector;
    FVector PrevWorldVel = FVector::ZeroVector;
    FQuat PrevWorldQuat = FQuat::Identity;
    FVector PrevLocalAngVel = FVector::ZeroVector;
    float SimElapsedSeconds = 0.0f;
};
