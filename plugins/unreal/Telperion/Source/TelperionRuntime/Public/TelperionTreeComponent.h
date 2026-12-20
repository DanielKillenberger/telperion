#pragma once

#include "CoreMinimal.h"
#include "Components/SceneComponent.h"
#include "ProceduralMeshComponent.h"
#include "TelperionFFIWrappers.h"
#include "TelperionTreeComponent.generated.h"

class UProceduralMeshComponent;
class UInstancedStaticMeshComponent;
class UCapsuleComponent;
class UMaterialInterface;
class UMaterialInstanceDynamic;
class UStaticMesh;
class UStaticMeshComponent;
class UTexture2D;
class ATelperionTreeActor;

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

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    int32 Seed = 42;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species", meta = (ClampMin = "1", ClampMax = "250"))
    int32 InitialAgeYears = 18;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species", meta = (ClampMin = "1", ClampMax = "400"))
    int32 MaxAgeYears = 80;

    /** Fractional progress within the committed year in (0, 1] (1.0 = full summer leaf, 0.25 = autumn colour, 0.55 = bare winter, 0.85 = spring budburst). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Phenology", meta = (ClampMin = "0.05", ClampMax = "1.0"))
    float SeasonFraction = 1.0f;

    /** Optional custom Substrate/Lumen materials for bark, leaves, and flowers. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> BarkMaterial = nullptr;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> LeafMaterial = nullptr;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Materials")
    TObjectPtr<UMaterialInterface> FlowerMaterial = nullptr;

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

    /** Whether BeginPlay automatically generates a tree from PresetId (set false for spawned detached pieces). */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Species")
    bool bAutoGenerateOnBeginPlay = true;

    /** Actor class spawned when a branch is severed or the trunk is felled. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    TSubclassOf<ATelperionTreeActor> DetachedPieceClass;

    /** Render wood as a runtime static mesh. CPU deformation always uses procedural sections. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Rendering")
    bool bUseStaticMeshWood = true;

    /** Opt-in O(N_vertices + N_leaves) CPU deformation fallback for custom materials that do not read LimbPoseTex.
     *  Defaults to false so trees deform on the GPU in O(N_limbs) via LimbPoseTex WPO. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Physics")
    bool bUseCpuPoseFallback = false;

    /** Dynamic NextPow2(PoseCount) x 5 PF_A32B32G32R32F texture updated every tick:
     *  Row 0 = RestPivotUE (W = InvLenCm), Row 1 = DeformedPivotUE (W = Gust),
     *  Row 2 = BaseQuatUE, Row 3 = DirUE (W = signed flex weight), Row 4 = BendUE (rad).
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

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool SetSeason(float NewSeasonFraction);

    /**
     * Delivers a physical axe swing at WorldPoint along WorldDir:
     * injects a localized + crown shockwave impulse, deepens structural notch
     * damage scaled by limb radius, and on fracture spawns a detached physical
     * branch or felled Chaos rigid-body trunk while registering the botanical Cut.
     */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    FTelperionStrikeOutcome ApplyAxeStrike(
        FVector WorldPoint,
        FVector WorldDir,
        float ImpulseNs = 45.0f,
        float CutWidthMeters = 0.05f
    );

    /** Cleanly prunes the branch nearest WorldPoint in one cut and registers epicormic regrowth. */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    bool PruneAtPoint(FVector WorldPoint, FVector WorldDir, float RadiusMeters = 0.15f);

    /** Initializes this component as a detached falling branch or felled Chaos trunk piece,
     *  partitioned strictly on the detached side of (CutPointTelperion, CutNormalTelperion). */
    void InitializeDetachedPiece(
        FTelperionMesh&& InMesh,
        FTelperionWindSolver&& InSolver,
        const TSet<uint32>& InIncludedLimbs,
        uint32 InCutLimbId,
        float InCutChordS,
        const FVector& CutPointTelperion,
        const FVector& CutNormalTelperion,
        const FVector& InitialImpulseWorld,
        bool bIsFelledTrunk
    );

    /** Returns the local UE-space bounds center and radius of the active wood mesh. */
    void GetActiveWoodLocalBounds(FVector& OutCenterUE, float& OutRadiusCm) const;

    /** Only the active renderer is returned. Select procedural wood before generation for section access. */
    UProceduralMeshComponent* GetWoodMeshComponent() const { return bStaticWoodActive ? nullptr : WoodMesh.Get(); }
    UStaticMeshComponent* GetWoodStaticMeshComponent() const { return bStaticWoodActive ? WoodStaticMeshComponent.Get() : nullptr; }
    UMeshComponent* GetActiveWoodComponent() const;
    UInstancedStaticMeshComponent* GetLeafInstancesComponent() const { return LeafInstances; }
    UInstancedStaticMeshComponent* GetFlowerInstancesComponent() const { return FlowerInstances; }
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
        UMaterialInterface* InFoliageMat
    );

private:
    void EnsureRenderSubcomponents();
    bool RebuildSessionFromParams(const TArray<float>& Params, int32 TargetAge);
    bool RebuildMeshAndSolver(bool bPreserveDamage = true);
    void PopulateVisualComponentsFromMesh();
    void BuildElementStaticMeshes(const TelperionElementView& LeafView, const TelperionElementView& OrganView);
    UStaticMesh* CreateRuntimeStaticMesh(const TelperionElementView& View, const FName& MeshName, const float* Frames = nullptr);
    void RebuildLimbCapsules(const TelperionColliderView& Colliders);

    void UpdateBodyMotion(float DeltaTime);
    void GatherActorContacts();
    void GatherTerrainGroundPlanes();
    void ApplyLimbPosesToGeometry();
    void EnsureLimbPoseTexture(uint32 PoseCount);
    void UpdateLimbPoseTexture(const TelperionLimbPose* Poses, uint32 PoseCount);
    void RefreshMaterialInstances();
    void ApplyProceduralMaterialParameters();
    void BindLimbPoseParameters();
    void ApplyLimbPosesCpuFallback(const TelperionLimbPose* Poses, uint32 PoseCount);
    void UpdateLimbCapsules(const TelperionLimbPose* Poses, uint32 PoseCount);
    bool HandlePendingFractures();

    bool FindNearestLimb(const FVector& LocalTelperionPoint, uint32& OutLimbId, float& OutChordS) const;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMeshComponent> WoodStaticMeshComponent = nullptr;

    bool bStaticWoodActive = false;

    UPROPERTY(Transient)
    TObjectPtr<UProceduralMeshComponent> WoodMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UInstancedStaticMeshComponent> LeafInstances = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UInstancedStaticMeshComponent> FlowerInstances = nullptr;

    UPROPERTY(Transient)
    TArray<TObjectPtr<UCapsuleComponent>> LimbCapsules;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedLeafMesh = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UStaticMesh> GeneratedFlowerMesh = nullptr;

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInBarkMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UMaterialInterface> BuiltInFoliageMaterial = nullptr;

    UPROPERTY()
    TObjectPtr<UTexture2D> BuiltInIdentityPoseTexture = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UTexture2D> LimbPoseTexture = nullptr;

    int32 LimbPoseTextureWidth = 0;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> BarkMID = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> LeafMID = nullptr;

    UPROPERTY(Transient)
    TObjectPtr<UMaterialInstanceDynamic> FlowerMID = nullptr;

    TWeakObjectPtr<UMaterialInterface> BarkMIDSource;
    TWeakObjectPtr<UMaterialInterface> LeafMIDSource;
    TWeakObjectPtr<UMaterialInterface> FlowerMIDSource;
    FLinearColor CachedLeafColor = FLinearColor(0.14f, 0.28f, 0.07f, 1.0f);
    FLinearColor CachedFlowerColor = FLinearColor(0.95f, 0.80f, 0.85f, 1.0f);
    TelperionProceduralPbrInfo CachedPbrInfo{};
    bool bHasCachedPbrInfo = false;
    TelperionUnifiedMaterialParams CachedUnifiedMaterial{};
    float LeafBackPubescence{};
    float BladeVariation[2]{};
    float Shedding[4][4]{};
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
    TArray<float> CurrentParams;

    struct FSavedLimbDamage
    {
        FVector PivotT;
        float ChordS = 0.0f;
        float CutDepthRatio = 0.0f;
        FVector NotchDirT = FVector::DownVector;
    };

    TArray<FSavedLimbDamage> SnapshotIntactDamage() const;
    void RestoreSavedDamage(const TArray<FSavedLimbDamage>& Saved);
    bool PassesCutPartition(uint32 LimbId, const float PosT[3]) const;

    // Optional subset of active limbs & cut plane (for detached pieces).
    TSet<uint32> IncludedLimbs;
    bool bIsDetachedPiece = false;
    bool bHasCutPartition = false;
    uint32 CutPartitionLimbId = 0;
    FVector CutPartitionPointT = FVector::ZeroVector;
    FVector CutPartitionNormalT = FVector::UpVector;

    // Cached rest geometry for fast per-frame CPU pose deformation.
    struct FRestWoodVertex
    {
        float Pos[3];
        float Normal[3];
        uint32 LimbId;
    };
    struct FRestFoliageItem
    {
        float Pivot[3];
        FTransform RestUETransform;
        uint32 LimbId;
        bool bIsFlower;
    };
    struct FCapsuleRef
    {
        float A[3];
        float B[3];
        float Radius;
        uint32 LimbId;
        FVector LastLocUE = FVector::ZeroVector;
        FQuat LastRotUE = FQuat::Identity;
    };

    TArray<FRestWoodVertex> RestWoodVertices;
    FBox RestWoodBounds = FBox(ForceInit);
    TArray<FVector> DeformedWoodPositions;
    TArray<FVector> DeformedWoodNormals;
    TArray<FVector2D> WoodUV0;
    TArray<FVector2D> WoodUV1;
    TArray<FVector2D> WoodUV2;
    TArray<FLinearColor> WoodColors;
    TArray<FProcMeshTangent> WoodTangents;
    TArray<int32> WoodIndices;

    TArray<FRestFoliageItem> RestLeaves;
    TArray<FRestFoliageItem> RestFlowers;
    TArray<FTransform> ScratchLeafTransforms;
    TArray<FTransform> ScratchFlowerTransforms;
    TArray<FCapsuleRef> CapsuleRefs;

    bool bCpuFallbackActive = false;

    // Contact & ground-plane throttling state.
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
