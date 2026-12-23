#include "TelperionTreeComponent.h"

#include "Components/CapsuleComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/GameInstance.h"
#include "Engine/OverlapResult.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "Engine/World.h"
#include "Kismet/GameplayStatics.h"
#include "LandscapeHeightfieldCollisionComponent.h"
#include "LandscapeProxy.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "PhysicsEngine/BodySetup.h"
#include "ProceduralMeshComponent.h"
#include "RenderUtils.h"
#include "StaticMeshResources.h"
#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionFoliageComponent.h"
#include "TelperionRuntimeModule.h"
#include "TelperionSubsystem.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeDraft.h"
#include "TextureResource.h"
#if WITH_EDITOR
#include "UObject/ObjectSaveContext.h"
#endif

namespace
{
    constexpr float MinStructuralCapsuleRadiusMeters = 0.015f; // 1.5 cm
    constexpr int32 MaxLimbCapsules = 64;
    constexpr float CapsulePosEpsilonSqCm = 0.1f * 0.1f; // 1 mm
    constexpr float CapsuleRotEpsilon = 0.001f;

    bool ParseFamilyJson(const FString& FamilyJson, TArray<float>& OutParams, int32& OutSeed, int32& OutAgeYears)
    {
        const uint32 ParamCount = telperion_param_count();
        OutParams.SetNumZeroed(static_cast<int32>(ParamCount));
        const FTCHARToUTF8 Utf8(*FamilyJson);
        uint32 JsonSeed = 0u;
        uint32 JsonAge = 0u;
        if (telperion_params_from_json(Utf8.Get(), OutParams.GetData(), ParamCount, &JsonSeed, &JsonAge) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Family JSON refused: %s"), *FTelperionSession::LastError());
            return false;
        }
        OutSeed = static_cast<int32>(JsonSeed);
        OutAgeYears = FMath::Max(static_cast<int32>(JsonAge), 1);
        return true;
    }

    bool ValidateParameters(const TArray<float>& Params)
    {
        if (telperion_params_validate(Params.GetData(), static_cast<uint32>(Params.Num())) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Parameters refused: %s"), *FTelperionSession::LastError());
            return false;
        }
        return true;
    }

}

UTelperionTreeComponent::UTelperionTreeComponent()
{
    PrimaryComponentTick.bCanEverTick = true;
    PrimaryComponentTick.TickGroup = TG_PostPhysics;
    DetachedPieceClass = ATelperionTreeActor::StaticClass();

    // Hard CDO references ensure UE's cooker automatically packages the default
    // GPU-WPO materials and identity pose texture for UnrealGame Dev & Shipping builds.
    // Use LOAD_Quiet | LOAD_NoWarn so earlier engines (UE 5.4-5.8) do not emit CDO load
    // errors before StartupModule regenerates engine-compatible /Telperion/Materials assets.
    if (HasAnyFlags(RF_ClassDefaultObject))
    {
        BuiltInIdentityPoseTexture = FTelperionDefaultMaterials::LoadPackagedIdentityPoseTexture();
        BuiltInBarkMaterial = FTelperionDefaultMaterials::LoadPackagedDefaultBarkMaterial();
        BuiltInFoliageMaterial = FTelperionDefaultMaterials::LoadPackagedDefaultFoliageMaterial();
        BuiltInFoliageRtMaterial = FTelperionDefaultMaterials::LoadPackagedDefaultFoliageRtMaterial();
    }
    else if (const UTelperionTreeComponent* CDO = GetDefault<UTelperionTreeComponent>())
    {
        BuiltInIdentityPoseTexture = CDO->BuiltInIdentityPoseTexture;
        BuiltInBarkMaterial = CDO->BuiltInBarkMaterial;
        BuiltInFoliageMaterial = CDO->BuiltInFoliageMaterial;
        BuiltInFoliageRtMaterial = CDO->BuiltInFoliageRtMaterial;
    }
}

UPrimitiveComponent* UTelperionTreeComponent::GetActiveWoodComponent() const
{
    if (bStaticWoodActive && WoodStaticMeshComponent)
    {
        return WoodStaticMeshComponent.Get();
    }
    if (WoodMesh)
    {
        return WoodMesh.Get();
    }
    return WoodStaticMeshComponent.Get();
}

int32 UTelperionTreeComponent::LeafMotionDistance() const
{
    const int32 Wind = FMath::Max(FMath::RoundToInt(WindWpoDisableDistanceCm), 0);
    if (Wind == 0 || bGrowthTransitionActive)
    {
        return 0;
    }
    const float Scale = bHasCachedSeasonState ? CachedSeasonState.leaf_scale : 1.0f;
    if (Scale <= 0.001f || !LeafInstances || !LeafInstances->GetStaticMesh() || LeafInstances->GetInstanceCount() == 0)
    {
        return Wind;
    }
    // Beyond this distance a leaf stands at its built size. An opening leaf is smaller, so it keeps its own
    // size for as far as the difference spans a pixel: 1/1900 of the distance at 1080p through a 54-degree lens.
    FTransform Leaf;
    LeafInstances->GetInstanceTransform(0, Leaf, true);
    const float LeafCm = 2.0f * LeafInstances->GetStaticMesh()->GetBounds().SphereRadius * Leaf.GetMaximumAxisScale();
    const float SeenCm = 1900.0f * LeafCm * FMath::Abs(1.0f - Scale);
    // Each change costs the renderer an update of the tree, so the distance only doubles.
    int32 Distance = Wind;
    while (Distance < SeenCm)
    {
        Distance *= 2;
    }
    return Distance;
}

void UTelperionTreeComponent::ApplyWpoDistanceSettings()
{
    const int32 WpoDist = FMath::Max(FMath::RoundToInt(WindWpoDisableDistanceCm), 0);
    const bool bActiveFlowerBloom = bHasCachedSeasonState
        && CachedSeasonState.flower_presence > 0.001f;
    if (WoodStaticMeshComponent)
    {
        WoodStaticMeshComponent->bEvaluateWorldPositionOffset = !bUseCpuPoseFallback;
        WoodStaticMeshComponent->bEvaluateWorldPositionOffsetInRayTracing = bEvaluateWpoInRayTracing && !bUseCpuPoseFallback;
        WoodStaticMeshComponent->WorldPositionOffsetDisableDistance = bGrowthTransitionActive ? 0 : WpoDist;
    }
    if (LeafInstances)
    {
        LeafInstances->bEvaluateWorldPositionOffset = !bUseCpuPoseFallback;
        LeafInstances->bEvaluateWorldPositionOffsetInRayTracing = bEvaluateWpoInRayTracing && !bUseCpuPoseFallback;
        UTelperionFoliageComponent::SetMotionDistance(LeafInstances, LeafMotionDistance());
        const bool bMergedRtActive = ShadowPieceHidesAt.Num() > 0;
        LeafInstances->bVisibleInRayTracing = !bMergedRtActive;
        // When HWRT ray-traced shadows are active alongside the merged opaque canopy proxy,
        // the shadow pieces cast all canopy RT shadows, so skip redundant raster/VSM
        // shadow-depth culling and batch submission on LeafInstances.
        const IConsoleVariable* RtShadowsCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Shadows"));
        const bool bWantLeafRasterShadow = !(bMergedRtActive && RtShadowsCvar && RtShadowsCvar->GetInt() != 0);
        if (static_cast<bool>(LeafInstances->CastShadow) != bWantLeafRasterShadow)
        {
            LeafInstances->SetCastShadow(bWantLeafRasterShadow);
        }
    }
    ApplyShadowPieceVisibility();
    for (UInstancedStaticMeshComponent* Flowers : { FlowerInstances.Get(), RachisInstances.Get() })
    {
        if (Flowers)
        {
            Flowers->bEvaluateWorldPositionOffset = !bUseCpuPoseFallback;
            Flowers->bEvaluateWorldPositionOffsetInRayTracing = bEvaluateWpoInRayTracing && !bUseCpuPoseFallback;
            UTelperionFoliageComponent::SetMotionDistance(Flowers, bActiveFlowerBloom ? 0 : WpoDist);
        }
    }
}

void UTelperionTreeComponent::EnsureRenderSubcomponents()
{
    AActor* Owner = GetOwner();
    if (!Owner)
    {
        return;
    }

    const bool bWantStaticWood = bUseStaticMeshWood && !bUseCpuPoseFallback;
    if (bWantStaticWood && !WoodStaticMeshComponent)
    {
        WoodStaticMeshComponent = NewObject<UStaticMeshComponent>(Owner, TEXT("TelperionWoodStaticMesh"));
        WoodStaticMeshComponent->SetupAttachment(this);
        WoodStaticMeshComponent->RegisterComponent();
        WoodStaticMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        WoodStaticMeshComponent->BoundsScale = 1.35f;
        WoodStaticMeshComponent->CastShadow = true;
        WoodStaticMeshComponent->bCastDynamicShadow = true;
        WoodStaticMeshComponent->bCastStaticShadow = true;
        WoodStaticMeshComponent->bAffectDistanceFieldLighting = false;
        WoodStaticMeshComponent->SetCastShadow(true);
        WoodStaticMeshComponent->MarkRenderStateDirty();
    }
    if (!bWantStaticWood && !WoodMesh)
    {
        WoodMesh = NewObject<UProceduralMeshComponent>(Owner, TEXT("TelperionWoodMesh"));
        WoodMesh->SetupAttachment(this);
        WoodMesh->RegisterComponent();
        WoodMesh->bUseAsyncCooking = true;
        WoodMesh->BoundsScale = 1.35f;
        WoodMesh->CastShadow = true;
        WoodMesh->bCastDynamicShadow = true;
        WoodMesh->bCastStaticShadow = true;
        WoodMesh->bAffectDistanceFieldLighting = false;
        WoodMesh->SetCastShadow(true);
        WoodMesh->MarkRenderStateDirty();
    }
    if (!LeafInstances)
    {
        LeafInstances = MakeFoliageInstances(TEXT("TelperionLeafInstances"));
    }
    if (!FlowerInstances)
    {
        FlowerInstances = MakeFoliageInstances(TEXT("TelperionFlowerInstances"));
    }
    ApplyWpoDistanceSettings();
}

UInstancedStaticMeshComponent* UTelperionTreeComponent::MakeFoliageInstances(const TCHAR* Name)
{
    UInstancedStaticMeshComponent* Out = NewObject<UTelperionFoliageComponent>(GetOwner(), Name);
    Out->SetupAttachment(this);
    Out->RegisterComponent();
    Out->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    Out->BoundsScale = 1.35f;
    Out->bCastDynamicShadow = true;
    Out->bCastStaticShadow = true;
    Out->bAffectDistanceFieldLighting = false;
    Out->SetCastShadow(true);
    Out->MarkRenderStateDirty();
    return Out;
}

void UTelperionTreeComponent::AssignBuiltInDefaults(
    UTexture2D* InIdentityTex,
    UMaterialInterface* InBarkMat,
    UMaterialInterface* InFoliageMat,
    UMaterialInterface* InFoliageRtMat
)
{
    if (InIdentityTex)
    {
        BuiltInIdentityPoseTexture = InIdentityTex;
    }
    if (InBarkMat)
    {
        BuiltInBarkMaterial = InBarkMat;
    }
    if (InFoliageMat)
    {
        BuiltInFoliageMaterial = InFoliageMat;
    }
    if (InFoliageRtMat)
    {
        BuiltInFoliageRtMaterial = InFoliageRtMat;
    }
}

void UTelperionTreeComponent::BeginPlay()
{
    Super::BeginPlay();

    EnsureRenderSubcomponents();

    // Detached pieces are initialized directly via InitializeDetachedPiece.
    if (bAutoGenerateOnBeginPlay && !bIsDetachedPiece && !Session.IsValid() && YearBuilds.IsEmpty())
    {
        if (FamilyJsonPath.IsEmpty())
        {
            SetPreset(PresetId);
        }
        else
        {
            LoadFamilyJsonFile(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir(), FamilyJsonPath));
        }
    }
}

void UTelperionTreeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
{
    AbandonGrowthBuild();
    Solver.Reset();
    Mesh.Reset();
    Session.Reset();
    SeedlingSession.Reset();
    Super::EndPlay(EndPlayReason);
}

void UTelperionTreeComponent::PostLoad()
{
    Super::PostLoad();
    // Register any cooked default assets carried by a placed/serialized component so
    // later runtime-spawned actors and detached pieces resolve them automatically.
    FTelperionDefaultMaterials::RegisterCookedDefaults(
        BuiltInIdentityPoseTexture.Get(),
        BuiltInBarkMaterial.Get(),
        BuiltInFoliageMaterial.Get(),
        BuiltInFoliageRtMaterial.Get());
}

#if WITH_EDITOR
void UTelperionTreeComponent::PreSave(FObjectPreSaveContext SaveContext)
{
    if (SaveContext.IsCooking() &&
        (!BuiltInIdentityPoseTexture || !BuiltInBarkMaterial || !BuiltInFoliageMaterial || !BuiltInFoliageRtMaterial))
    {
        const bool bSharedReady = FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets();
        if (bSharedReady)
        {
            AssignBuiltInDefaults(
                FTelperionDefaultMaterials::GetIdentityPoseTexture(),
                FTelperionDefaultMaterials::GetDefaultBarkMaterial(),
                FTelperionDefaultMaterials::GetDefaultFoliageMaterial(),
                FTelperionDefaultMaterials::GetDefaultFoliageRtMaterial());
        }
        // If plugin Content dir was read-only (assets remain missing/transient), fall back to outer-owned cookables.
        if (!bSharedReady ||
            !BuiltInIdentityPoseTexture || BuiltInIdentityPoseTexture->GetOutermost() == GetTransientPackage() ||
            !BuiltInBarkMaterial || BuiltInBarkMaterial->GetOutermost() == GetTransientPackage() ||
            !BuiltInFoliageMaterial || BuiltInFoliageMaterial->GetOutermost() == GetTransientPackage() ||
            !BuiltInFoliageRtMaterial || BuiltInFoliageRtMaterial->GetOutermost() == GetTransientPackage())
        {
            BuiltInIdentityPoseTexture = nullptr;
            BuiltInBarkMaterial = nullptr;
            BuiltInFoliageMaterial = nullptr;
            BuiltInFoliageRtMaterial = nullptr;
            FTelperionDefaultMaterials::EnsureCookableDefaultsForOuter(
                GetOutermost(),
                BuiltInIdentityPoseTexture,
                BuiltInBarkMaterial,
                BuiltInFoliageMaterial,
                &BuiltInFoliageRtMaterial);
        }
    }
    Super::PreSave(SaveContext);
}
#endif

bool UTelperionTreeComponent::SetPreset(const FString& NewPresetId)
{
    PresetId = NewPresetId;
    const uint32 ParamCount = telperion_param_count();
    if (ParamCount == 0)
    {
        return false;
    }
    TArray<float> Params;
    Params.SetNumZeroed(static_cast<int32>(ParamCount));
    const FTCHARToUTF8 Utf8(*PresetId);
    if (telperion_preset_params_by_id(Utf8.Get(), Params.GetData(), ParamCount) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("SetPreset('%s') failed: %s"),
            *PresetId, *FTelperionSession::LastError());
        return false;
    }
    return RebuildSessionFromParams(Params, InitialAgeYears);
}

bool UTelperionTreeComponent::BlendPresets(const FString& PresetIdA, const FString& PresetIdB, float Alpha)
{
    const uint32 ParamCount = telperion_param_count();
    TArray<float> ParamsA, ParamsB, Blended;
    ParamsA.SetNumZeroed(static_cast<int32>(ParamCount));
    ParamsB.SetNumZeroed(static_cast<int32>(ParamCount));
    Blended.SetNumZeroed(static_cast<int32>(ParamCount));

    const FTCHARToUTF8 Utf8A(*PresetIdA);
    const FTCHARToUTF8 Utf8B(*PresetIdB);
    if (telperion_preset_params_by_id(Utf8A.Get(), ParamsA.GetData(), ParamCount) != TELPERION_OK ||
        telperion_preset_params_by_id(Utf8B.Get(), ParamsB.GetData(), ParamCount) != TELPERION_OK ||
        telperion_params_blend(ParamsA.GetData(), ParamsB.GetData(), ParamCount,
            FMath::Clamp(Alpha, 0.0f, 1.0f), Blended.GetData()) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("BlendPresets failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    return RebuildSessionFromParams(Blended, InitialAgeYears);
}

bool UTelperionTreeComponent::SetParameters(const TArray<float>& Params)
{
    return ValidateParameters(Params) && RebuildSessionFromParams(Params, InitialAgeYears);
}

bool UTelperionTreeComponent::LoadFamilyJson(const FString& FamilyJson, bool bUseJsonSeedAndAge)
{
    TArray<float> Params;
    int32 JsonSeed = 0;
    int32 JsonAgeYears = 0;
    if (!ParseFamilyJson(FamilyJson, Params, JsonSeed, JsonAgeYears))
    {
        return false;
    }
    const int32 CurrentSeed = Seed;
    const int32 CurrentAgeYears = InitialAgeYears;
    if (bUseJsonSeedAndAge)
    {
        Seed = JsonSeed;
        InitialAgeYears = JsonAgeYears;
    }
    if (!SetParameters(Params))
    {
        Seed = CurrentSeed;
        InitialAgeYears = CurrentAgeYears;
        return false;
    }
    return true;
}

bool UTelperionTreeComponent::LoadFamilyJsonFile(const FString& FilePath, bool bUseJsonSeedAndAge)
{
    FString FamilyJson;
    if (!FFileHelper::LoadFileToString(FamilyJson, *FilePath))
    {
        UE_LOG(LogTelperion, Error, TEXT("Cannot read Family JSON file '%s'"), *FilePath);
        return false;
    }
    if (!LoadFamilyJson(FamilyJson, bUseJsonSeedAndAge))
    {
        UE_LOG(LogTelperion, Error, TEXT("Family JSON file '%s' grew no tree"), *FilePath);
        return false;
    }
    return true;
}

TArray<float> UTelperionTreeComponent::GetCurrentParameters() const
{
    return CurrentParams;
}

bool UTelperionTreeComponent::InitializeEmptySession(const FString& InPresetId, int32 InSeed, int32 InMaxAgeYears)
{
    PresetId = InPresetId;
    const uint32 ParamCount = telperion_param_count();
    if (ParamCount == 0u)
    {
        return false;
    }
    TArray<float> Params;
    Params.SetNumZeroed(static_cast<int32>(ParamCount));
    const FTCHARToUTF8 Utf8(*PresetId);
    if (telperion_preset_params_by_id(Utf8.Get(), Params.GetData(), ParamCount) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("InitializeEmptySession('%s') failed: %s"),
            *PresetId, *FTelperionSession::LastError());
        return false;
    }
    return InitializeEmptySessionFromParams(Params, InSeed, InMaxAgeYears);
}

bool UTelperionTreeComponent::InitializeEmptySessionFromJson(const FString& FamilyJson, int32 InSeedOverride, int32 InMaxAgeYears)
{
    TArray<float> Params;
    int32 JsonSeed = 0;
    int32 JsonAgeYears = 0;
    return ParseFamilyJson(FamilyJson, Params, JsonSeed, JsonAgeYears) &&
        InitializeEmptySessionFromParams(Params, InSeedOverride < 0 ? JsonSeed : InSeedOverride, InMaxAgeYears);
}

void UTelperionTreeComponent::SetGrowthProgress(float Progress)
{
    if (!bGrowthTransitionActive || !FMath::IsFinite(Progress)) return;
    const float Fold = bEnableIntraYearGrowthTransition ? 1.f - FMath::Clamp(Progress, 0.f, 1.f) : 0.f;
    if (Fold == GrowthFold) return;
    GrowthFold = Fold;
    LastBoundSeasonLeaf.B = Fold;
    if (LeafMID) LeafMID->SetVectorParameterByIndex(GrowthLeafIndex, LastBoundSeasonLeaf);
    if (BarkMID) BarkMID->SetScalarParameterByIndex(GrowthBarkIndex, Fold);
}

void UTelperionTreeComponent::UpdateGpuPosesNow()
{
    if (!Solver.IsValid())
    {
        return;
    }
    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0u;
    if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
    {
        UpdateLimbPoseTexture(Poses, PoseCount);
    }
}

void UTelperionTreeComponent::SetCustomWindContacts(
    const TArray<TelperionContact>& Contacts,
    const TArray<float>& PhysicalRadiiMeters)
{
    if (!Solver.IsValid())
    {
        return;
    }
    // Reject the whole batch before replacing either snapshot.
    for (int32 i = 0; i < FMath::Min(Contacts.Num(), PhysicalRadiiMeters.Num()); ++i)
    {
        if (!FMath::IsFinite(PhysicalRadiiMeters[i] * TelperionCoords::MetersToCm)) return;
    }
    if (telperion_wind_set_contacts(Solver.Get(), Contacts.GetData(), static_cast<uint32>(Contacts.Num())) != TELPERION_OK)
    {
        return;
    }
    BeginLiveContacts();
    for (int32 i = 0; i < FMath::Min(Contacts.Num(), PhysicalRadiiMeters.Num()); ++i)
    {
        if (PhysicalRadiiMeters[i] > 0.0f)
        {
            AddLiveCollider(Contacts[i], PhysicalRadiiMeters[i], -1LL - i);
        }
    }
    // Hold caller-supplied contacts across the next TickComponent step so GatherActorContacts()
    // or disabled-actor clearing never overwrites them before telperion_wind_step consumes them.
    bHasPendingCustomContacts = true;
    bActorContactsCleared = (Contacts.Num() == 0);
}

namespace TelperionContactMath
{
    using float3 = FVector3f;
    float length(float3 V) { return V.Size(); }
    float dot(float3 A, float3 B) { return A | B; }
    float3 cross(float3 A, float3 B) { return A ^ B; }
    float3 normalize(float3 V) { return V.GetSafeNormal(); }
    using std::abs;
    using std::max;
    using std::min;
    using std::sqrt;
    #define TELPERION_CONTACT_CPU
    #include "../../../Shaders/Private/TelperionClearance.ush"
    #undef TELPERION_CONTACT_CPU
}

void UTelperionTreeComponent::BeginLiveContacts()
{
    PreviousColliders.Reset();
    PreviousColliders.Append(LiveColliders);
    LiveColliders.Reset();
}

void UTelperionTreeComponent::AddLiveCollider(const TelperionContact& Contact, float RadiusMeters, int64 Source)
{
    // Actor ids are stable across overlap reordering. Custom lists use their
    // caller-defined indices, independently of which contacts have radii.
    const auto* Previous = PreviousColliders.FindByPredicate(
        [Source](const auto& Item) { return Item.Source == Source; });
    const FVector3f Center(TelperionCoords::PositionToUE(Contact.center));
    const FVector3f Dir(TelperionCoords::VectorToUE(Contact.push));
    const FVector3f Push = Dir.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::UpVector);
    const FVector3f Travel = Previous
        ? (Center - Previous->Center).GetSafeNormal(1e-6f, Previous->Travel) : Push;
    LiveColliders.Add(FLiveCollider{Center, RadiusMeters * TelperionCoords::MetersToCm, Push, Travel, Source});
}

FVector UTelperionTreeComponent::ClearPivot(const FVector& Point) const
{
    if (LiveColliders.IsEmpty()) return Point;
    const float BladeReachCm = Drawn.IsValid() ? Drawn->BladeReachCm : 0.0f;
    FVector3f P(Point);
    FVector3f LastCenter = P;
    for (const FLiveCollider& Cl : LiveColliders)
    {
        const float Radius = TelperionContactMath::TelperionProjectionRadius(Cl.Radius + BladeReachCm, LiveColliders.Num());
        const FVector3f Before = P;
        P = TelperionContactMath::TelperionClearance(P, Cl.Center, Radius, Cl.Push, Cl.Travel);
        if (P != Before) LastCenter = Cl.Center;
    }
    if (LiveColliders.Num() > 1)
    {
        FVector3f Ray = FVector3f::ZeroVector;
        for (int32 Pass = 0; Pass < LiveColliders.Num(); ++Pass)
        {
            const FVector3f Before = P;
            for (const FLiveCollider& Cl : LiveColliders)
            {
                const float Radius = Cl.Radius + BladeReachCm;
                Ray = TelperionContactMath::TelperionExitRay(Ray, P, FVector3f(Point), Cl.Center, LastCenter, Radius);
                P = TelperionContactMath::TelperionExit(P, Cl.Center, Radius, Ray);
            }
            if (P == Before) break;
        }
    }
    return FVector(P);
}

FVector UTelperionTreeComponent::EvaluateDeformedPointLocal(uint32 LimbId, const float RestPosT[3]) const
{
    FVector DefPtUE = TelperionCoords::PositionToUE(RestPosT);
    if (!Solver.IsValid())
    {
        return DefPtUE;
    }
    float OutT[3] = { RestPosT[0], RestPosT[1], RestPosT[2] };
    if (telperion_wind_deform_twig_point(Solver.Get(), LimbId, RestPosT, OutT, nullptr) == TELPERION_OK)
    {
        DefPtUE = TelperionCoords::PositionToUE(OutT);
    }
    return ClearPivot(DefPtUE);
}

FVector UTelperionTreeComponent::EvaluateDeformedFoliageVertexLocal(
    uint32 LimbId,
    const float RestPivotT[3],
    const FVector& RestBladeOffsetLocalUE) const
{
    const FVector RestPivotUE = TelperionCoords::PositionToUE(RestPivotT);
    if (!Solver.IsValid())
    {
        return RestPivotUE + RestBladeOffsetLocalUE;
    }
    float OutPivotT[3] = { RestPivotT[0], RestPivotT[1], RestPivotT[2] };
    float OutQuatT[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
    FVector DefPivotUE = RestPivotUE;
    FQuat TotalRotUE = FQuat::Identity;
    if (telperion_wind_deform_twig_point(Solver.Get(), LimbId, RestPivotT, OutPivotT, OutQuatT) == TELPERION_OK)
    {
        DefPivotUE = TelperionCoords::PositionToUE(OutPivotT);
        TotalRotUE = TelperionCoords::QuatToUE(OutQuatT);
    }
    return ClearPivot(DefPivotUE) + TotalRotUE.RotateVector(RestBladeOffsetLocalUE);
}

void UTelperionTreeComponent::GetActiveWoodLocalBounds(FVector& OutCenterUE, float& OutRadiusCm) const
{
    FBox Box(ForceInit);
    if (bCpuFallbackActive && Drawn.IsValid())
    {
        Box = FBox(Drawn->ProceduralWood.Positions);
    }
    if (!Box.IsValid && Drawn.IsValid())
    {
        Box = Drawn->WoodBounds;
    }
    OutCenterUE = Box.IsValid ? Box.GetCenter() : FVector::ZeroVector;
    OutRadiusCm = Box.IsValid ? FMath::Max(static_cast<float>(Box.GetExtent().GetMin()) * 0.25f, 6.0f) : 12.0f;
}

void UTelperionTreeComponent::InitializeDetachedPiece(
    FTelperionMesh&& InMesh,
    FTelperionWindSolver&& InSolver,
    const TSet<uint32>& InIncludedLimbs,
    uint32 InCutLimbId,
    float InCutChordS,
    const FVector& CutPointTelperion,
    const FVector& CutNormalTelperion,
    const FVector& InitialImpulseWorld,
    bool bIsFelledTrunk
)
{
    AbandonGrowthBuild();
    bIsDetachedPiece = true;
    IncludedLimbs = InIncludedLimbs;
    bHasCutPartition = true;
    CutPartitionLimbId = InCutLimbId;
    CutPartitionPointT = CutPointTelperion;
    CutPartitionNormalT = CutNormalTelperion.GetSafeNormal();
    Mesh = MoveTemp(InMesh);
    Solver = MoveTemp(InSolver);

    if (Solver.IsValid() && IncludedLimbs.Num() > 0)
    {
        TArray<uint32> ActiveIds = IncludedLimbs.Array();
        telperion_wind_isolate_limbs(
            Solver.Get(),
            ActiveIds.GetData(),
            static_cast<uint32>(ActiveIds.Num()),
            CutPartitionLimbId,
            InCutChordS);
    }

    RedrawMesh();

    if (ATelperionTreeActor* TreeActor = Cast<ATelperionTreeActor>(GetOwner()))
    {
        FVector LocalCenterUE = FVector::ZeroVector;
        float AnchorRadiusCm = 12.0f;
        GetActiveWoodLocalBounds(LocalCenterUE, AnchorRadiusCm);
        const float MassKg = bIsFelledTrunk ? 350.0f : 35.0f;
        TreeActor->EnableDynamicRigidBody(InitialImpulseWorld, MassKg, LocalCenterUE, AnchorRadiusCm);
    }
}

namespace
{
    int32 QueryStaticMeshSection0MaterialIndex(const UInstancedStaticMeshComponent* Comp)
    {
        if (!Comp)
        {
            return INDEX_NONE;
        }
        const UStaticMesh* SM = Comp->GetStaticMesh();
        if (!SM)
        {
            return INDEX_NONE;
        }
        const FStaticMeshRenderData* RD = SM->GetRenderData();
        if (!RD || RD->LODResources.Num() == 0 || RD->LODResources[0].Sections.Num() == 0)
        {
            return INDEX_NONE;
        }
        return RD->LODResources[0].Sections[0].MaterialIndex;
    }
}

int32 UTelperionTreeComponent::GetLeafSectionMaterialIndex() const
{
    return QueryStaticMeshSection0MaterialIndex(LeafInstances.Get());
}

int32 UTelperionTreeComponent::GetFlowerSectionMaterialIndex() const
{
    return QueryStaticMeshSection0MaterialIndex(FlowerInstances.Get());
}

void UTelperionTreeComponent::RebuildLimbCapsules()
{
    CapsuleRefs.Reset();
    TelperionColliderView Colliders{};
    telperion_mesh_colliders(Mesh.Get(), &Colliders);

    AActor* Owner = GetOwner();
    if (!Owner)
    {
        for (UCapsuleComponent* Cap : LimbCapsules)
        {
            if (Cap)
            {
                Cap->DestroyComponent();
            }
        }
        LimbCapsules.Reset();
        return;
    }

    struct FCapsuleCandidate
    {
        float A[3];
        float B[3];
        float Radius;
        uint32 LimbId;
        uint32 Order;
        uint32 OrigIndex;
    };

    TArray<FCapsuleCandidate> AllValid;
    TArray<FCapsuleCandidate> Structural;
    AllValid.Reserve(static_cast<int32>(Colliders.count));
    Structural.Reserve(FMath::Min(static_cast<int32>(Colliders.count), MaxLimbCapsules));

    const bool bFilter = IncludedLimbs.Num() > 0;
    for (uint32 i = 0; i < Colliders.count; ++i)
    {
        const TelperionCapsule& C = Colliders.capsules[i];
        if (bFilter && !IncludedLimbs.Contains(C.limb_id))
        {
            continue;
        }
        float ClipA[3] = { C.a[0], C.a[1], C.a[2] };
        float ClipB[3] = { C.b[0], C.b[1], C.b[2] };
        if (bHasCutPartition && C.limb_id == CutPartitionLimbId)
        {
            const FVector PA(ClipA[0], ClipA[1], ClipA[2]);
            const FVector PB(ClipB[0], ClipB[1], ClipB[2]);
            const double dA = FVector::DotProduct(PA - CutPartitionPointT, CutPartitionNormalT);
            const double dB = FVector::DotProduct(PB - CutPartitionPointT, CutPartitionNormalT);
            if (dA < 0.0 && dB < 0.0)
            {
                continue;
            }
            if (dA < 0.0 && dB >= 0.0)
            {
                const double t = -dA / FMath::Max(dB - dA, 1e-6);
                const FVector Clipped = FMath::Lerp(PA, PB, t);
                ClipA[0] = static_cast<float>(Clipped.X);
                ClipA[1] = static_cast<float>(Clipped.Y);
                ClipA[2] = static_cast<float>(Clipped.Z);
            }
            else if (dB < 0.0 && dA >= 0.0)
            {
                const double t = -dB / FMath::Max(dA - dB, 1e-6);
                const FVector Clipped = FMath::Lerp(PB, PA, t);
                ClipB[0] = static_cast<float>(Clipped.X);
                ClipB[1] = static_cast<float>(Clipped.Y);
                ClipB[2] = static_cast<float>(Clipped.Z);
            }
            const FVector ClippedDelta(ClipB[0] - ClipA[0], ClipB[1] - ClipA[1], ClipB[2] - ClipA[2]);
            if (ClippedDelta.Size() < 0.01)
            {
                continue;
            }
        }
        FCapsuleCandidate Cand;
        FMemory::Memcpy(Cand.A, ClipA, sizeof(Cand.A));
        FMemory::Memcpy(Cand.B, ClipB, sizeof(Cand.B));
        Cand.Radius = C.radius;
        Cand.LimbId = C.limb_id;
        Cand.Order = C.order;
        Cand.OrigIndex = i;
        AllValid.Add(Cand);
        if (C.radius >= MinStructuralCapsuleRadiusMeters || C.order == 0u)
        {
            Structural.Add(Cand);
        }
    }

    // Fall back to unfiltered capsules on young saplings / thin detached twigs so collision is never empty.
    TArray<FCapsuleCandidate>& Chosen = Structural.Num() > 0 ? Structural : AllValid;
    if (Chosen.Num() > MaxLimbCapsules)
    {
        Chosen.Sort([](const FCapsuleCandidate& L, const FCapsuleCandidate& R)
        {
            const bool bLTrunk = L.Order == 0u;
            const bool bRTrunk = R.Order == 0u;
            if (bLTrunk != bRTrunk)
            {
                return bLTrunk;
            }
            if (!FMath::IsNearlyEqual(L.Radius, R.Radius, 1e-5f))
            {
                return L.Radius > R.Radius;
            }
            return L.OrigIndex < R.OrigIndex;
        });
        Chosen.SetNum(MaxLimbCapsules);
    }

    CapsuleRefs.Reserve(Chosen.Num());
    const int32 ExistingCount = LimbCapsules.Num();
    for (int32 idx = 0; idx < Chosen.Num(); ++idx)
    {
        const FCapsuleCandidate& Cand = Chosen[idx];
        const FVector A_UE = TelperionCoords::PositionToUE(Cand.A);
        const FVector B_UE = TelperionCoords::PositionToUE(Cand.B);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        const float RadiusCm = FMath::Max(Cand.Radius * TelperionCoords::MetersToCm, 1.5f);
        const float HalfHeight = 0.5f * SegLen + RadiusCm;
        const FQuat Rot = SegLen > KINDA_SMALL_NUMBER
            ? FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen)
            : FQuat::Identity;

        FCapsuleRef Ref;
        FMemory::Memcpy(Ref.A, Cand.A, sizeof(Ref.A));
        FMemory::Memcpy(Ref.B, Cand.B, sizeof(Ref.B));
        Ref.Radius = Cand.Radius;
        Ref.LimbId = Cand.LimbId;
        Ref.LastLocUE = Mid;
        Ref.LastRotUE = Rot;
        CapsuleRefs.Add(Ref);

        UCapsuleComponent* Cap = (idx < ExistingCount) ? LimbCapsules[idx].Get() : nullptr;
        if (!Cap)
        {
            Cap = NewObject<UCapsuleComponent>(Owner);
            Cap->SetCollisionProfileName(TEXT("BlockAllDynamic"));
            Cap->SetupAttachment(this);
            Cap->RegisterComponent();
            if (idx < ExistingCount)
            {
                LimbCapsules[idx] = Cap;
            }
            else
            {
                LimbCapsules.Add(Cap);
            }
        }
        Cap->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics);
        Cap->SetCapsuleSize(RadiusCm, HalfHeight, false);
        Cap->SetRelativeLocationAndRotation(Mid, Rot);
        Cap->ComponentTags.Reset(1);
        Cap->ComponentTags.Add(FName(*FString::Printf(TEXT("TelperionLimb_%u"), Cand.LimbId)));
    }
    for (int32 idx = Chosen.Num(); idx < LimbCapsules.Num(); ++idx)
    {
        if (UCapsuleComponent* Cap = LimbCapsules[idx].Get())
        {
            Cap->DestroyComponent();
        }
    }
    LimbCapsules.SetNum(Chosen.Num(), EAllowShrinking::No);
}

void UTelperionTreeComponent::TickComponent(
    float DeltaTime,
    ELevelTick TickType,
    FActorComponentTickFunction* ThisTickFunction
)
{
    Super::TickComponent(DeltaTime, TickType, ThisTickFunction);

    CommitGrowthBuild(false);
    if (!Solver.IsValid() || DeltaTime <= KINDA_SMALL_NUMBER)
    {
        return;
    }

    UpdateBodyMotion(DeltaTime);

    const ATelperionTreeActor* TreeActor = Cast<ATelperionTreeActor>(GetOwner());
    const bool bIsDynamic = bIsDetachedPiece || (TreeActor && TreeActor->IsDynamicRigidBody());
    const bool bHighRateContacts = bIsDynamic || ActiveContactTimer > 0.0f;
    ActiveContactTimer = FMath::Max(0.0f, ActiveContactTimer - DeltaTime);
    ++ContactTickCounter;

    if (bHasPendingCustomContacts)
    {
        // Consume caller-supplied contacts for this solver step before resuming automatic gathering.
        bHasPendingCustomContacts = false;
    }
    else if (bEnableActorContacts)
    {
        bActorContactsCleared = false;
        if (bHighRateContacts || !LiveColliders.IsEmpty() || (ContactTickCounter % 4u) == 1u)
        {
            GatherActorContacts();
        }
    }
    else if (!bActorContactsCleared)
    {
        telperion_wind_set_contacts(Solver.Get(), nullptr, 0u);
        LiveColliders.Reset();
        bActorContactsCleared = true;
    }

    if (bEnableTerrainContacts)
    {
        bTerrainPlanesCleared = false;
        if (bHighRateContacts || (ContactTickCounter % 4u) == 2u)
        {
            GatherTerrainGroundPlanes();
        }
    }
    else if (!bTerrainPlanesCleared)
    {
        telperion_wind_apply_ground_planes(Solver.Get(), nullptr, 0u);
        bTerrainPlanesCleared = true;
    }

    float WindStrength = 0.25f;
    float WindDirRad = 0.0f;
    float WindGust = 0.45f;
    if (const UWorld* World = GetWorld())
    {
        if (const UGameInstance* GI = World->GetGameInstance())
        {
            if (const UTelperionSubsystem* Sub = GI->GetSubsystem<UTelperionSubsystem>())
            {
                WindStrength = Sub->GlobalWindStrength;
                WindDirRad = FMath::DegreesToRadians(Sub->GlobalWindDirectionDegrees);
                WindGust = Sub->GlobalWindGust;
            }
        }
    }

    SimElapsedSeconds += DeltaTime;
    telperion_wind_step(Solver.Get(), SimElapsedSeconds, WindStrength, WindDirRad, WindGust);
    ApplyLimbPosesToGeometry();
    HandlePendingFractures();
}

void UTelperionTreeComponent::UpdateBodyMotion(float DeltaTime)
{
    const FTransform WorldXform = GetComponentTransform();
    const FVector WorldPos = WorldXform.GetLocation();
    const FQuat WorldQuat = WorldXform.GetRotation().GetNormalized();
    const FQuat WorldToLocal = WorldQuat.Inverse();

    FVector LinearAccelLocalUE = FVector::ZeroVector;
    FVector AngVelLocalUE = FVector::ZeroVector;
    FVector AngAccelLocalUE = FVector::ZeroVector;

    if (bHasPrevMotion && DeltaTime > KINDA_SMALL_NUMBER)
    {
        const FVector WorldVel = (WorldPos - PrevWorldPos) / DeltaTime;
        const FVector WorldAccel = (WorldVel - PrevWorldVel) / DeltaTime;
        LinearAccelLocalUE = WorldToLocal.RotateVector(WorldAccel);

        FQuat DeltaQ = (WorldQuat * PrevWorldQuat.Inverse()).GetNormalized();
        if (DeltaQ.W < 0.0f)
        {
            DeltaQ = -DeltaQ;
        }
        FVector Axis;
        float AngleRad = 0.0f;
        DeltaQ.ToAxisAndAngle(Axis, AngleRad);
        const FVector WorldAngVel = Axis * (AngleRad / DeltaTime);
        AngVelLocalUE = WorldToLocal.RotateVector(WorldAngVel);
        AngAccelLocalUE = (AngVelLocalUE - PrevLocalAngVel) / DeltaTime;

        PrevWorldVel = WorldVel;
        PrevLocalAngVel = AngVelLocalUE;
    }
    else
    {
        PrevWorldVel = FVector::ZeroVector;
        PrevLocalAngVel = FVector::ZeroVector;
        bHasPrevMotion = true;
    }
    PrevWorldPos = WorldPos;
    PrevWorldQuat = WorldQuat;

    TelperionBodyMotion Motion{};
    TelperionCoords::QuatToTelperion(WorldToLocal, Motion.world_to_local_quat);
    TelperionCoords::AccelToTelperion(LinearAccelLocalUE, Motion.linear_accel_local);
    TelperionCoords::AxialToTelperion(AngVelLocalUE, Motion.angular_vel_local);
    TelperionCoords::AxialToTelperion(AngAccelLocalUE, Motion.angular_accel_local);
    telperion_wind_set_body_motion(Solver.Get(), &Motion);
}

void UTelperionTreeComponent::GatherActorContacts()
{
    UWorld* World = GetWorld();
    AActor* Owner = GetOwner();
    UPrimitiveComponent* ActiveWood = GetActiveWoodComponent();
    if (!World || !Owner || !ActiveWood)
    {
        return;
    }

    const FBoxSphereBounds Bounds = ActiveWood->Bounds;
    if (Bounds.SphereRadius <= KINDA_SMALL_NUMBER)
    {
        return;
    }

    ActorOverlaps.Reset();
    FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(TelperionContacts), false, Owner);
    FCollisionObjectQueryParams ObjParams;
    ObjParams.AddObjectTypesToQuery(ECC_Pawn);
    ObjParams.AddObjectTypesToQuery(ECC_PhysicsBody);
    ObjParams.AddObjectTypesToQuery(ECC_WorldDynamic);
    ObjParams.AddObjectTypesToQuery(ECC_WorldStatic);

    BeginLiveContacts();
    ActorContacts.Reset();
    if (World->OverlapMultiByObjectType(
            ActorOverlaps,
            Bounds.Origin,
            FQuat::Identity,
            ObjParams,
            FCollisionShape::MakeSphere(Bounds.SphereRadius + 120.0f),
            QueryParams))
    {
        const FTransform WorldToLocal = GetComponentTransform().Inverse();
        for (const FOverlapResult& Res : ActorOverlaps)
        {
            UPrimitiveComponent* Prim = Res.GetComponent();
            if (!Prim || Prim->GetOwner() == Owner)
            {
                continue;
            }
            // Terrain heightfields are handled by GatherTerrainGroundPlanes (exact surface planes).
            if (Cast<ULandscapeHeightfieldCollisionComponent>(Prim) || Cast<ALandscapeProxy>(Prim->GetOwner()))
            {
                continue;
            }
            // Skip sibling Telperion trees so neighboring trunks/capsules do not trigger spherical brush parting.
            if (Prim->GetOwner() && Prim->GetOwner()->FindComponentByClass<UTelperionTreeComponent>() != nullptr)
            {
                continue;
            }
            // Skip ground/floor slabs at or below the tree root and oversized static environment meshes
            // (e.g., ground planes, walls, terrain meshes); those are handled by GatherTerrainGroundPlanes,
            // never as spherical canopy-brushing obstacles.
            const FBox LocalPrimBox = Prim->Bounds.GetBox().TransformBy(WorldToLocal);
            if (LocalPrimBox.Max.Z <= 15.0)
            {
                continue;
            }
            const float RawRadiusM = static_cast<float>(Prim->Bounds.SphereRadius) * TelperionCoords::CmToMeters;
            const bool bIsStaticObj = Prim->GetCollisionObjectType() == ECC_WorldStatic;
            if (RawRadiusM > (bIsStaticObj ? 2.5f : 3.5f))
            {
                continue;
            }
            if (bIsStaticObj && LocalPrimBox.GetExtent().Z < 10.0 && LocalPrimBox.GetExtent().GetMax() > 150.0)
            {
                continue;
            }
            const FVector LocalPos = WorldToLocal.TransformPosition(Prim->Bounds.Origin);
            const float PhysRadiusM = FMath::Max(RawRadiusM, 0.15f);
            // Smooth approach envelope extending beyond the physical collider so (1 - d/r)^2
            // produces progressive branch/twig parting before surface penetration.
            const float EnvelopeRadiusM = PhysRadiusM * 1.85f + 0.28f;

            float CenterT[3];
            TelperionCoords::PositionToTelperion(LocalPos, CenterT);

            // Compute radial-outward parting direction toward the nearest limb segment plus actor velocity.
            FVector RadialOutT = FVector::ZeroVector;
            if (Solver.IsValid())
            {
                uint32 NearLimb = 0u;
                float NearS = 0.5f;
                if (telperion_wind_pick_limb(Solver.Get(), CenterT, nullptr, 0u, &NearLimb, &NearS) == TELPERION_OK)
                {
                    float SamplePtT[3];
                    if (telperion_wind_limb_sample(Solver.Get(), NearLimb, NearS, SamplePtT, nullptr, nullptr) == TELPERION_OK)
                    {
                        const FVector DeltaT(SamplePtT[0] - CenterT[0], SamplePtT[1] - CenterT[1], SamplePtT[2] - CenterT[2]);
                        const float DistT = static_cast<float>(DeltaT.Size());
                        if (DistT > 1e-4f && DistT < EnvelopeRadiusM * 1.5f)
                        {
                            RadialOutT = DeltaT / DistT;
                            // Slight upward lift in Telperion +Y so overhanging twigs part cleanly over/around colliders.
                            RadialOutT = (RadialOutT + FVector(0.0, 0.25, 0.0)).GetSafeNormal();
                        }
                    }
                }
            }

            const FVector VelWorld = Prim->GetComponentVelocity();
            const float SpeedMps = static_cast<float>(VelWorld.Size()) * TelperionCoords::CmToMeters;
            FVector PushLocalUE = FVector::ZeroVector;
            if (SpeedMps > 0.05f)
            {
                const FVector VelDirLocalUE = WorldToLocal.TransformVectorNoScale(VelWorld.GetSafeNormal());
                PushLocalUE += VelDirLocalUE * FMath::Clamp(SpeedMps * 3.5f, 1.5f, 8.0f);
            }
            float PushT[3];
            TelperionCoords::VectorToTelperion(PushLocalUE, PushT);
            if (!RadialOutT.IsNearlyZero())
            {
                const float RadialStrength = 4.5f + FMath::Clamp(SpeedMps * 1.5f, 0.0f, 4.0f);
                PushT[0] += static_cast<float>(RadialOutT.X) * RadialStrength;
                PushT[1] += static_cast<float>(RadialOutT.Y) * RadialStrength;
                PushT[2] += static_cast<float>(RadialOutT.Z) * RadialStrength;
            }
            else if (SpeedMps <= 0.05f)
            {
                const FVector FallbackWorld = (Bounds.Origin - Prim->Bounds.Origin).GetSafeNormal() * 2.5f;
                TelperionCoords::VectorToTelperion(WorldToLocal.TransformVectorNoScale(FallbackWorld), PushT);
            }

            TelperionContact C{};
            C.center[0] = CenterT[0];
            C.center[1] = CenterT[1];
            C.center[2] = CenterT[2];
            C.radius = EnvelopeRadiusM;
            C.push[0] = PushT[0];
            C.push[1] = PushT[1];
            C.push[2] = PushT[2];
            ActorContacts.Add(C);
            AddLiveCollider(C, PhysRadiusM, Prim->GetUniqueID());
        }
    }
    if (!ActorContacts.IsEmpty())
    {
        ActiveContactTimer = FMath::Max(ActiveContactTimer, 0.5f);
    }
    telperion_wind_set_contacts(Solver.Get(), ActorContacts.GetData(), static_cast<uint32>(ActorContacts.Num()));
}

void UTelperionTreeComponent::GatherTerrainGroundPlanes()
{
    UWorld* World = GetWorld();
    AActor* Owner = GetOwner();
    if (!World || !Owner || CapsuleRefs.Num() == 0)
    {
        return;
    }

    const FTransform LocalToWorld = GetComponentTransform();
    const FTransform WorldToLocal = LocalToWorld.Inverse();
    FCollisionQueryParams Params(SCENE_QUERY_STAT(TelperionGround), false, Owner);

    TArray<TelperionGroundPlane> Planes;
    // Sample up to 12 representative capsules across the tree for fast Landscape traces.
    const int32 Stride = FMath::Max(1, CapsuleRefs.Num() / 12);
    for (int32 i = 0; i < CapsuleRefs.Num(); i += Stride)
    {
        const FCapsuleRef& Cap = CapsuleRefs[i];
        const FVector TipLocalUE = TelperionCoords::PositionToUE(Cap.B);
        const FVector TipWorld = LocalToWorld.TransformPosition(TipLocalUE);
        const FVector Start = TipWorld + FVector(0.0f, 0.0f, 150.0f);
        const FVector End = TipWorld - FVector(0.0f, 0.0f, 250.0f);

        FHitResult Hit;
        if (World->LineTraceSingleByChannel(Hit, Start, End, ECC_WorldStatic, Params))
        {
            const FVector LocalHitPt = WorldToLocal.TransformPosition(Hit.ImpactPoint);
            const FVector LocalHitNorm = WorldToLocal.TransformVectorNoScale(Hit.ImpactNormal).GetSafeNormal();

            // Deduplicate nearly coplanar hits so terrain forces do not stack redundantly.
            bool bDuplicate = false;
            float PtT[3], NormT[3];
            TelperionCoords::PositionToTelperion(LocalHitPt, PtT);
            TelperionCoords::VectorToTelperion(LocalHitNorm, NormT);
            for (const TelperionGroundPlane& Existing : Planes)
            {
                const float Dot = Existing.normal[0] * NormT[0] + Existing.normal[1] * NormT[1] + Existing.normal[2] * NormT[2];
                const float Dist = FMath::Abs(
                    (PtT[0] - Existing.point[0]) * Existing.normal[0] +
                    (PtT[1] - Existing.point[1]) * Existing.normal[1] +
                    (PtT[2] - Existing.point[2]) * Existing.normal[2]);
                if (Dot > 0.985f && Dist < 0.15f)
                {
                    bDuplicate = true;
                    break;
                }
            }
            if (!bDuplicate)
            {
                TelperionGroundPlane Plane{};
                FMemory::Memcpy(Plane.point, PtT, sizeof(Plane.point));
                FMemory::Memcpy(Plane.normal, NormT, sizeof(Plane.normal));
                Plane.stiffness = TerrainContactStiffness;
                Plane.friction = TerrainContactFriction;
                Planes.Add(Plane);
            }
        }
    }

    telperion_wind_apply_ground_planes(Solver.Get(), Planes.GetData(), static_cast<uint32>(Planes.Num()));
}

void UTelperionTreeComponent::RefreshMaterialInstances()
{
    bool bAnyChanged = false;
    auto EnsureMID = [&](
        UMaterialInterface* UserMat,
        UMaterialInterface* DefaultMat,
        TObjectPtr<UMaterialInstanceDynamic>& SlotMID,
        TWeakObjectPtr<UMaterialInterface>& SourceTracker,
        UPrimitiveComponent* TargetComp)
    {
        if (!TargetComp)
        {
            return;
        }
        UMaterialInterface* EffectiveSource = UserMat ? UserMat : DefaultMat;
        if (!EffectiveSource)
        {
            return;
        }
        if (!SlotMID || SourceTracker.Get() != EffectiveSource)
        {
            // Always give each component an independent MID so sibling trees and detached
            // pieces never clobber each other's LimbPoseTex bindings, while preserving all
            // caller-supplied parameter overrides on a passed-in MID.
            if (UMaterialInstanceDynamic* ExistingMID = Cast<UMaterialInstanceDynamic>(EffectiveSource))
            {
                UMaterialInterface* ParentMat = ExistingMID->Parent ? ExistingMID->Parent.Get() : DefaultMat;
                SlotMID = UMaterialInstanceDynamic::Create(ParentMat, this);
                if (SlotMID)
                {
                    SlotMID->CopyParameterOverrides(ExistingMID);
                }
            }
            else
            {
                SlotMID = UMaterialInstanceDynamic::Create(EffectiveSource, this);
            }
            SourceTracker = EffectiveSource;
            bAnyChanged = true;
        }
        if (SlotMID && TargetComp->GetMaterial(0) != SlotMID)
        {
            TargetComp->SetMaterial(0, SlotMID);
            bAnyChanged = true;
        }
    };

    UMaterialInterface* DefaultBark = BuiltInBarkMaterial
        ? BuiltInBarkMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultBarkMaterial();
    UMaterialInterface* DefaultFoliage = BuiltInFoliageMaterial
        ? BuiltInFoliageMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultFoliageMaterial();
    UMaterialInterface* DefaultFoliageRt = BuiltInFoliageRtMaterial
        ? BuiltInFoliageRtMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultFoliageRtMaterial();

    EnsureMID(
        BarkMaterial.Get(),
        DefaultBark,
        BarkMID,
        BarkMIDSource,
        GetActiveWoodComponent());
    EnsureMID(
        LeafMaterial.Get(),
        DefaultFoliage,
        LeafMID,
        LeafMIDSource,
        LeafInstances.Get());
    for (UStaticMeshComponent* Piece : ShadowPieces)
    {
        EnsureMID(nullptr, DefaultFoliageRt ? DefaultFoliageRt : DefaultFoliage, LeafRtMID, LeafRtMIDSource, Piece);
    }
    EnsureMID(
        FlowerMaterial.Get(),
        DefaultFoliage,
        FlowerMID,
        FlowerMIDSource,
        FlowerInstances.Get());
    EnsureMID(FlowerMaterial.Get(), DefaultFoliage, FlowerMID, FlowerMIDSource, RachisInstances.Get());

    if (bAnyChanged || bMaterialParamsDirty)
    {
        bSeasonUniformsBound = false;
        bFlowerUniformsBound = false;
        bLeafRtColorBound = false;
        ApplyProceduralMaterialParameters();
        ApplySeasonalMaterialState();
        bMaterialParamsDirty = false;
    }
    if (bAnyChanged)
    {
        BindLimbPoseParameters();
    }
}

void UTelperionTreeComponent::ApplySeasonalMaterialState()
{
    auto ColorsDiff = [](const FLinearColor& A, const FLinearColor& B, float Tol) -> bool
    {
        return FMath::Abs(A.R - B.R) > Tol
            || FMath::Abs(A.G - B.G) > Tol
            || FMath::Abs(A.B - B.B) > Tol
            || FMath::Abs(A.A - B.A) > Tol;
    };

    const FLinearColor PhaseVec(LeafPhase[0], LeafPhase[1], LeafPhase[2], LeafPhase[3]);
    // When CPU pose fallback owns instance transforms, ApplyLimbPosesCpuFallback already
    // applies leaf expansion/shedding and flower scaling once per instance; keep shader
    // seasonal gating dormant so OpacityMask never runs a second independent shedding draw.
    const FLinearColor LeafSeasonVec = (bHasCachedSeasonState && !bUseCpuPoseFallback)
        ? FLinearColor(CachedSeasonState.leaf_scale, CachedSeasonState.leaf_keep, GrowthFold, 0.0f)
        : FLinearColor(1.0f, 1.0f, 0.0f, 0.0f);
    const FLinearColor FlowerSeasonVec = (bHasCachedSeasonState && !bUseCpuPoseFallback)
        ? FLinearColor(
            CachedSeasonState.season_now,
            CachedSeasonState.bloom_opens,
            CachedSeasonState.bloom_lasts,
            CachedSeasonState.bloom_stagger)
        : FLinearColor(0.0f, 0.0f, 0.0f, 0.0f);

    if (BarkMID && !bSeasonUniformsBound)
    {
        BarkMID->InitializeScalarParameterAndGetIndex(TEXT("BarkGrowthFold"), GrowthFold, GrowthBarkIndex);
    }
    const bool bPhaseChanged = !bSeasonUniformsBound || ColorsDiff(PhaseVec, LastBoundLeafPhase, 1e-3f);
    const bool bLeafSeasonChanged = !bSeasonUniformsBound || ColorsDiff(LeafSeasonVec, LastBoundSeasonLeaf, 1e-3f);

    if (LeafMID)
    {
        if (bPhaseChanged)
        {
            LeafMID->SetVectorParameterValue(TEXT("LeafPhase"), PhaseVec);
        }
        if (bLeafSeasonChanged)
        {
            LeafMID->InitializeVectorParameterAndGetIndex(TEXT("SeasonLeafParams"), LeafSeasonVec, GrowthLeafIndex);
        }
        if (bPhaseChanged)
        {
            LastBoundLeafPhase = PhaseVec;
        }
        if (bLeafSeasonChanged)
        {
            LastBoundSeasonLeaf = LeafSeasonVec;
        }
        bSeasonUniformsBound = true;
    }
    if (LeafRtMID && bHasCachedUnifiedMaterial)
    {
        const TelperionUnifiedMaterialParams& U = CachedUnifiedMaterial;
        const float Sen = FMath::Clamp(LeafPhase[0], 0.0f, 1.0f);
        const FLinearColor RtCol(
            FMath::Lerp(U.leaf_front_rgb[0], U.leaf_dead_rgb[0], Sen * 0.72f),
            FMath::Lerp(U.leaf_front_rgb[1], U.leaf_dead_rgb[1], Sen * 0.72f),
            FMath::Lerp(U.leaf_front_rgb[2], U.leaf_dead_rgb[2], Sen * 0.72f),
            1.0f);
        if (!bLeafRtColorBound || ColorsDiff(RtCol, LastBoundLeafRtColor, 0.025f))
        {
            const FLinearColor RtSss(
                U.leaf_transmission_rgb[0] * U.leaf_transmission_strength * (1.0f - 0.55f * Sen),
                U.leaf_transmission_rgb[1] * U.leaf_transmission_strength * (1.0f - 0.55f * Sen),
                U.leaf_transmission_rgb[2] * U.leaf_transmission_strength * (1.0f - 0.55f * Sen),
                1.0f);
            LeafRtMID->SetVectorParameterValue(TEXT("LeafRtColor"), RtCol);
            LeafRtMID->SetVectorParameterValue(TEXT("LeafRtSubsurfaceColor"), RtSss);
            LastBoundLeafRtColor = RtCol;
            bLeafRtColorBound = true;
        }
    }
    const bool bShowLeaves = !bHasCachedSeasonState
        ? true
        : (CachedSeasonState.leaf_scale > 0.001f && CachedSeasonState.leaf_keep > 0.001f);
    if (LeafInstances && LeafInstances->IsVisible() != bShowLeaves)
    {
        LeafInstances->SetVisibility(bShowLeaves, false);
    }
    const bool bHasFlowers = FlowerInstances && FlowerInstances->GetInstanceCount() > 0;
    const bool bShowFlowers = !bHasCachedSeasonState
        ? bHasFlowers
        : (bHasFlowers && CachedSeasonState.flower_presence > 0.001f);
    for (UInstancedStaticMeshComponent* Flowers : { FlowerInstances.Get(), RachisInstances.Get() })
    {
        if (Flowers && Flowers->IsVisible() != bShowFlowers)
        {
            Flowers->SetVisibility(bShowFlowers, false);
        }
    }
    if (FlowerMID && bShowFlowers)
    {
        const bool bFlowerPhaseChanged = !bFlowerUniformsBound || bPhaseChanged;
        const bool bFlowerSeasonChanged = !bFlowerUniformsBound || ColorsDiff(FlowerSeasonVec, LastBoundFlowerSeason, 1e-3f);
        if (bFlowerPhaseChanged)
        {
            FlowerMID->SetVectorParameterValue(TEXT("LeafPhase"), PhaseVec);
        }
        if (bFlowerSeasonChanged)
        {
            FlowerMID->SetVectorParameterValue(TEXT("SeasonFlowerParams"), FlowerSeasonVec);
            LastBoundFlowerSeason = FlowerSeasonVec;
        }
        bFlowerUniformsBound = true;
    }
    ApplyShadowPieceVisibility();
    if (!bUseCpuPoseFallback)
    {
        const int32 WpoDist = FMath::Max(FMath::RoundToInt(WindWpoDisableDistanceCm), 0);
        UTelperionFoliageComponent::SetMotionDistance(LeafInstances, LeafMotionDistance());
        const int32 DesiredFlowerWpoDist = bShowFlowers ? 0 : WpoDist;
        for (UInstancedStaticMeshComponent* Flowers : { FlowerInstances.Get(), RachisInstances.Get() })
        {
            UTelperionFoliageComponent::SetMotionDistance(Flowers, DesiredFlowerWpoDist);
        }
    }
}

void UTelperionTreeComponent::ApplyProceduralMaterialParameters()
{
    if (bHasCachedUnifiedMaterial)
    {
        const TelperionUnifiedMaterialParams& U = CachedUnifiedMaterial;
        if (BarkMID && !BarkMaterial)
        {
            if (CachedBarkAtlasA)
            {
                BarkMID->SetTextureParameterValue(TEXT("BarkAtlasA"), CachedBarkAtlasA.Get());
            }
            if (CachedBarkAtlasB)
            {
                BarkMID->SetTextureParameterValue(TEXT("BarkAtlasB"), CachedBarkAtlasB.Get());
            }
            BarkMID->SetVectorParameterValue(TEXT("BarkReliefParams"),
                FLinearColor(U.ridge_scale, U.furrow_strength, U.mature_furrow_strength, U.depth_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkMaturityParams"),
                FLinearColor(U.mature_radius, U.mature_span, U.upper_bark_height, U.upper_bark_span));
            BarkMID->SetVectorParameterValue(TEXT("BarkMicroParams"),
                FLinearColor(U.bark_grain_scale, U.bark_grain_strength, U.bark_mottle_scale, U.bark_mottle_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkFinishParams"),
                FLinearColor(U.bark_roughness, U.roughness_detail, U.cavity_strength, U.bark_sky_occlusion));
            static const FName PeelNames[] = { TEXT("PeelFresh"), TEXT("PeelEarly"), TEXT("PeelLate"), TEXT("PeelZones") };
            for (int32 Row = 0; Row < 4; ++Row)
            {
                const float* V = Shedding[Row];
                BarkMID->SetVectorParameterValue(PeelNames[Row], FLinearColor(V[0], V[1], V[2], V[3]));
            }
            BarkMID->SetVectorParameterValue(TEXT("BarkSkinParams"),
                FLinearColor(U.bark_reflectance, U.lenticel_strength, U.peel_curl, U.lichen_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkLichenColor"),
                FLinearColor(U.lichen_rgb[0], U.lichen_rgb[1], U.lichen_rgb[2], U.directional_occlusion));
            BarkMID->SetVectorParameterValue(TEXT("BarkFissureTint"),
                FLinearColor(U.fissure_rgb[0], U.fissure_rgb[1], U.fissure_rgb[2], U.fissure_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkCrestTint"),
                FLinearColor(U.crest_rgb[0], U.crest_rgb[1], U.crest_rgb[2], U.crest_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkWeatheringTint"),
                FLinearColor(U.weathering_rgb[0], U.weathering_rgb[1], U.weathering_rgb[2], U.weathering_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkInnerPeriderm"),
                FLinearColor(InnerBark[0], InnerBark[1], InnerBark[2], InnerBark[3]));
            BarkMID->SetVectorParameterValue(TEXT("BarkOrientationTint"),
                FLinearColor(U.orientation_rgb[0], U.orientation_rgb[1], U.orientation_rgb[2], U.orientation_strength));
        }

        auto ApplyUnifiedFoliage = [&](UMaterialInstanceDynamic* MID, bool bIsFlower)
        {
            if (!MID)
            {
                return;
            }
            if (CachedLeafAtlasA)
            {
                MID->SetTextureParameterValue(TEXT("LeafAtlasA"), CachedLeafAtlasA.Get());
            }
            if (CachedLeafAtlasB)
            {
                MID->SetTextureParameterValue(TEXT("LeafAtlasB"), CachedLeafAtlasB.Get());
            }
            const FLinearColor FrontCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0], U.petal_rgb[1], U.petal_rgb[2], U.leaf_interior_darkening * 0.5f)
                : FLinearColor(U.leaf_front_rgb[0], U.leaf_front_rgb[1], U.leaf_front_rgb[2], U.leaf_interior_darkening);
            const FLinearColor BackCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0] * 0.92f, U.petal_rgb[1] * 0.92f, U.petal_rgb[2] * 0.92f, U.leaf_crown_shade)
                : FLinearColor(U.leaf_back_rgb[0], U.leaf_back_rgb[1], U.leaf_back_rgb[2], U.leaf_crown_shade);
            MID->SetVectorParameterValue(TEXT("LeafFrontColor"), FrontCol);
            MID->SetVectorParameterValue(TEXT("LeafBackColor"), BackCol);
            MID->SetVectorParameterValue(TEXT("LeafDeadColor"),
                FLinearColor(U.leaf_dead_rgb[0], U.leaf_dead_rgb[1], U.leaf_dead_rgb[2], 1.f));
            MID->SetVectorParameterValue(TEXT("LeafPhase"),
                FLinearColor(LeafPhase[0], LeafPhase[1], LeafPhase[2], LeafPhase[3]));
            const FLinearColor TransCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0] * 0.92f, U.petal_rgb[1] * 0.88f, U.petal_rgb[2] * 0.88f, 0.65f)
                : FLinearColor(U.leaf_transmission_rgb[0], U.leaf_transmission_rgb[1], U.leaf_transmission_rgb[2], U.leaf_transmission_strength);
            MID->SetVectorParameterValue(TEXT("LeafTransColor"), TransCol);
            MID->SetVectorParameterValue(TEXT("LeafMarginColor"),
                FLinearColor(U.leaf_margin_rgb[0], U.leaf_margin_rgb[1], U.leaf_margin_rgb[2], bIsFlower ? 0.0f : U.leaf_margin_width));
            MID->SetVectorParameterValue(TEXT("LeafOpticsParams"),
                FLinearColor(U.leaf_thickness, bIsFlower ? 0.25f : U.leaf_cuticle_gloss, U.leaf_reflectance, bIsFlower ? 0.0f : U.leaf_mottle_strength));
            MID->SetScalarParameterValue(TEXT("LeafBackPubescence"), bIsFlower ? 0.0f : LeafBackPubescence);
            MID->SetVectorParameterValue(TEXT("LeafOpticalExtra"),
                FLinearColor(U.leaf_diffuse_transmission, bIsFlower ? 0.0f : U.leaf_sheen,
                    bIsFlower ? 0.0f : BladeVariation[0], bIsFlower ? 0.0f : BladeVariation[1]));
            MID->SetVectorParameterValue(TEXT("LeafPoseParams"),
                bIsFlower
                    ? FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
                    : FLinearColor(LeafPoseParams[0], LeafPoseParams[1], LeafPoseParams[2], LeafPoseParams[3]));
            MID->SetVectorParameterValue(TEXT("LeafVariationParams"),
                FLinearColor(
                    bIsFlower ? -0.01f : U.leaf_hue_low,
                    bIsFlower ? 0.01f : U.leaf_hue_high,
                    bIsFlower ? -0.05f : U.leaf_brightness_low,
                    bIsFlower ? 0.05f : U.leaf_brightness_high));
            MID->SetScalarParameterValue(TEXT("IsFlowerOrgan"), bIsFlower ? 1.0f : 0.0f);
            if (bIsFlower)
            {
                const TelperionStalkParams& S = StalkParams;
                MID->SetVectorParameterValue(TEXT("FlowerStalkParams"),
                    FLinearColor(S.rachis_m, S.droop, S.radius_m, S.pedicel_m));
                MID->SetVectorParameterValue(TEXT("StalkColor"),
                    FLinearColor(S.stalk_rgb[0], S.stalk_rgb[1], S.stalk_rgb[2], 1.0f));
                MID->SetVectorParameterValue(TEXT("StalkCupColor"),
                    FLinearColor(S.cup_rgb[0], S.cup_rgb[1], S.cup_rgb[2], 1.0f));
            }
        };

        if (LeafMID && !LeafMaterial)
        {
            ApplyUnifiedFoliage(LeafMID.Get(), false);
        }
        if (FlowerMID && !FlowerMaterial)
        {
            ApplyUnifiedFoliage(FlowerMID.Get(), true);
        }
    }

    if (!bHasCachedPbrInfo)
    {
        return;
    }
    const TelperionProceduralPbrInfo& M = CachedPbrInfo;
    if (BarkMID && !BarkMaterial)
    {
        BarkMID->SetScalarParameterValue(TEXT("BarkFissureDepth"), M.bark_fissure_depth);
        BarkMID->SetScalarParameterValue(TEXT("BarkFurrowFreq"), M.bark_furrow_freq);
        BarkMID->SetScalarParameterValue(TEXT("BarkPlateAspect"), M.bark_plate_aspect);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelStrength"), M.bark_lenticel_strength);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelDensity"), M.bark_lenticel_density);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelTint"), M.bark_lenticel_tint);
        BarkMID->SetScalarParameterValue(TEXT("BarkRoughnessMin"), M.bark_roughness_min);
        BarkMID->SetScalarParameterValue(TEXT("BarkRoughnessMax"), M.bark_roughness_max);
        BarkMID->SetScalarParameterValue(TEXT("BarkCreviceDarken"), M.bark_crevice_darken);
        BarkMID->SetScalarParameterValue(TEXT("BarkCrestLighten"), M.bark_crest_lighten);
        BarkMID->SetScalarParameterValue(TEXT("BarkMossStrength"), M.bark_moss_strength);
        BarkMID->SetScalarParameterValue(TEXT("BarkGrainStrength"), M.bark_grain_strength);
    }

    auto ApplyFoliageParams = [&](UMaterialInstanceDynamic* MID, bool bIsFlower)
    {
        if (!MID)
        {
            return;
        }
        MID->SetScalarParameterValue(TEXT("LeafVeinScale"), bIsFlower ? 3.0f : M.leaf_vein_scale);
        MID->SetScalarParameterValue(TEXT("LeafVeinContrast"), bIsFlower ? 0.18f : M.leaf_vein_contrast);
        MID->SetScalarParameterValue(TEXT("LeafTransmissionStrength"), bIsFlower ? 0.65f : M.leaf_transmission);
        const FLinearColor TransColor = bIsFlower
            ? FLinearColor(CachedFlowerColor.R * 0.9f, CachedFlowerColor.G * 0.85f, CachedFlowerColor.B * 0.85f, 1.0f)
            : FLinearColor(M.leaf_transmission_rgb[0], M.leaf_transmission_rgb[1], M.leaf_transmission_rgb[2], 1.0f);
        MID->SetVectorParameterValue(TEXT("LeafTransmissionColor"), TransColor);
        MID->SetScalarParameterValue(TEXT("LeafBaseRoughness"), bIsFlower ? 0.44f : M.leaf_roughness);
        MID->SetScalarParameterValue(TEXT("LeafHueVariation"), bIsFlower ? 0.015f : M.leaf_hue_var);
        MID->SetScalarParameterValue(TEXT("LeafValueVariation"), bIsFlower ? 0.06f : M.leaf_value_var);
    };

    if (LeafMID && !LeafMaterial)
    {
        ApplyFoliageParams(LeafMID.Get(), false);
    }
    if (FlowerMID && !FlowerMaterial)
    {
        ApplyFoliageParams(FlowerMID.Get(), true);
    }
}

void UTelperionTreeComponent::ApplyLimbPosesCpuFallback(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    // Opt-in O(N_vertices + N_leaves) CPU deformation path for custom materials without LimbPoseTex WPO.
    if (!Drawn.IsValid())
    {
        return;
    }
    FTelperionProceduralWood& Wood = Drawn->ProceduralWood;
    const int32 VCount = FMath::Min(Drawn->RestWood.Num(), Wood.Positions.Num());
    for (int32 i = 0; i < VCount; ++i)
    {
        const FTelperionWoodVertex& Rv = Drawn->RestWood[i];
        const uint32 Lid = Rv.LimbId < PoseCount ? Rv.LimbId : 0u;
        float OutPos[3], OutQuat[4];
        telperion_wind_deform_twig_point(Solver.Get(), Lid, Rv.Pos, OutPos, OutQuat);
        Wood.Positions[i] = ClearPivot(TelperionCoords::PositionToUE(OutPos));
        const FQuat RotUE = TelperionCoords::QuatToUE(OutQuat);
        Wood.Normals[i] = RotUE.RotateVector(TelperionCoords::VectorToUE(Rv.Normal)).GetSafeNormal();
    }

    if (WoodMesh && VCount > 0)
    {
        WoodMesh->UpdateMeshSection_LinearColor(
            0,
            Wood.Positions,
            Wood.Normals,
            Wood.UV0,
            Wood.UV1,
            Wood.UV2,
            TArray<FVector2D>(),
            Wood.Colors,
            Wood.Tangents
        );
    }

    auto EvalCpuSeasonScale = [&](const FTelperionFoliageItem& Item) -> float
    {
        if (!bHasCachedSeasonState)
        {
            return 1.0f;
        }
        if (!Item.bIsFlower)
        {
            if (LeafPhase[0] >= Item.FallsAt)
            {
                return 0.0f;
            }
            const float Keep = CachedSeasonState.leaf_keep >= 0.999f
                ? 1.0f
                : FMath::SmoothStep(0.0f, 0.05f, CachedSeasonState.leaf_keep - FMath::Clamp(Item.SeasonDraw, 0.0f, 1.0f));
            return CachedSeasonState.leaf_scale * Keep;
        }
        if (CachedSeasonState.bloom_lasts <= 1e-5f || Item.SeasonDraw < -1.5f)
        {
            return 1.0f;
        }
        if (Item.SeasonDraw < -0.5f)
        {
            const float Wx = FMath::Frac(CachedSeasonState.season_now - CachedSeasonState.bloom_opens + 2.0f) / CachedSeasonState.bloom_lasts;
            return (Wx >= 1.0f) ? 0.0f : 1.0f;
        }
        const float Life = FMath::Max(CachedSeasonState.bloom_lasts * (1.0f - 0.5f * CachedSeasonState.bloom_stagger), 1e-5f);
        const float Offset = FMath::Clamp(Item.SeasonDraw, 0.0f, 1.0f) * (CachedSeasonState.bloom_lasts - Life);
        const float X = FMath::Frac(CachedSeasonState.season_now - CachedSeasonState.bloom_opens - Offset + 2.0f) / Life;
        if (X >= 1.0f)
        {
            return 0.0f;
        }
        return FMath::Min(FMath::SmoothStep(0.0f, 0.25f, X), FMath::SmoothStep(0.0f, 0.25f, 1.0f - X));
    };

    auto UpdateFoliage = [&](const TArray<FTelperionFoliageItem>& Items, TArray<FTransform>& OutTransforms, UInstancedStaticMeshComponent* Comp)
    {
        if (!Comp || Items.Num() == 0)
        {
            return;
        }
        OutTransforms.SetNumUninitialized(Items.Num());
        for (int32 i = 0; i < Items.Num(); ++i)
        {
            const FTelperionFoliageItem& Item = Items[i];
            const uint32 Lid = Item.LimbId < PoseCount ? Item.LimbId : 0u;
            float OutPos[3], OutQuat[4];
            telperion_wind_deform_twig_point(Solver.Get(), Lid, Item.Pivot, OutPos, OutQuat);
            const FQuat DeltaRotUE = TelperionCoords::QuatToUE(OutQuat);
            const float SeasonScale = EvalCpuSeasonScale(Item);
            FTransform Xf = Item.RestUETransform;
            Xf.SetLocation(ClearPivot(TelperionCoords::PositionToUE(OutPos)));
            Xf.SetRotation(DeltaRotUE * Item.RestUETransform.GetRotation());
            if (FMath::Abs(SeasonScale - 1.0f) > 0.001f)
            {
                Xf.SetScale3D(Item.RestUETransform.GetScale3D() * SeasonScale);
            }
            OutTransforms[i] = Xf;
        }
        Comp->BatchUpdateInstancesTransforms(0, OutTransforms, false, true, false);
    };

    UpdateFoliage(Drawn->RestLeaves, ScratchLeafTransforms, LeafInstances);
    UpdateFoliage(Drawn->RestFlowers, ScratchFlowerTransforms, FlowerInstances);
}

void UTelperionTreeComponent::UpdateLimbCapsules(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    const int32 CapCount = FMath::Min(CapsuleRefs.Num(), LimbCapsules.Num());
    for (int32 i = 0; i < CapCount; ++i)
    {
        UCapsuleComponent* Cap = LimbCapsules[i];
        if (!Cap)
        {
            continue;
        }
        FCapsuleRef& Ref = CapsuleRefs[i];
        const uint32 Lid = Ref.LimbId < PoseCount ? Ref.LimbId : 0u;
        float DefA[3], DefB[3];
        telperion_wind_deform_point(&Poses[Lid], Ref.A, DefA, nullptr);
        telperion_wind_deform_point(&Poses[Lid], Ref.B, DefB, nullptr);
        const FVector A_UE = TelperionCoords::PositionToUE(DefA);
        const FVector B_UE = TelperionCoords::PositionToUE(DefB);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        const FQuat Rot = SegLen > KINDA_SMALL_NUMBER
            ? FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen)
            : Ref.LastRotUE;

        if (FVector::DistSquared(Mid, Ref.LastLocUE) > CapsulePosEpsilonSqCm ||
            !Rot.Equals(Ref.LastRotUE, CapsuleRotEpsilon))
        {
            Cap->SetRelativeLocationAndRotation(Mid, Rot);
            Ref.LastLocUE = Mid;
            Ref.LastRotUE = Rot;
        }
    }
}

void UTelperionTreeComponent::ApplyLimbPosesToGeometry()
{
    const bool bWantStaticWood = bUseStaticMeshWood && !bUseCpuPoseFallback;
    if (bUseCpuPoseFallback != bCpuFallbackActive || bWantStaticWood != bStaticWoodActive)
    {
        RedrawMesh();
    }

    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0;
    if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) != TELPERION_OK || PoseCount == 0)
    {
        return;
    }

    // O(N_limbs) GPU pose table update (< 0.05 ms/frame): zero per-frame vertex or ISM uploads.
    UpdateLimbPoseTexture(Poses, PoseCount);

    UPrimitiveComponent* ActiveWood = GetActiveWoodComponent();
    UMaterialInterface* ExpectedBark = BarkMaterial
        ? BarkMaterial.Get()
        : (BuiltInBarkMaterial ? BuiltInBarkMaterial.Get() : FTelperionDefaultMaterials::GetDefaultBarkMaterial());
    UMaterialInterface* ExpectedFoliage = BuiltInFoliageMaterial
        ? BuiltInFoliageMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultFoliageMaterial();
    UMaterialInterface* ExpectedLeaf = LeafMaterial ? LeafMaterial.Get() : ExpectedFoliage;
    UMaterialInterface* ExpectedFlower = FlowerMaterial ? FlowerMaterial.Get() : ExpectedFoliage;
    const bool bNeedMaterialRefresh =
        bMaterialParamsDirty ||
        !BarkMID || !LeafMID || !FlowerMID ||
        BarkMIDSource.Get() != ExpectedBark ||
        LeafMIDSource.Get() != ExpectedLeaf ||
        FlowerMIDSource.Get() != ExpectedFlower ||
        (ActiveWood && ActiveWood->GetMaterial(0) != BarkMID.Get()) ||
        (LeafInstances && LeafInstances->GetMaterial(0) != LeafMID.Get()) ||
        (FlowerInstances && FlowerInstances->GetMaterial(0) != FlowerMID.Get()) ||
        (RachisInstances && RachisInstances->GetMaterial(0) != FlowerMID.Get());
    if (bNeedMaterialRefresh)
    {
        RefreshMaterialInstances();
    }

    if (bUseCpuPoseFallback)
    {
        ApplyLimbPosesCpuFallback(Poses, PoseCount);
    }

    UpdateLimbCapsules(Poses, PoseCount);
}

bool UTelperionTreeComponent::FindNearestLimb(
    const FVector& LocalTelperionPoint,
    uint32& OutLimbId,
    float& OutChordS
) const
{
    if (!Solver.IsValid())
    {
        return false;
    }
    const float QueryPtT[3] = {
        static_cast<float>(LocalTelperionPoint.X),
        static_cast<float>(LocalTelperionPoint.Y),
        static_cast<float>(LocalTelperionPoint.Z)
    };

    // 1. Honor exact deformed wood-vertex provenance only within floating-point
    //    coordinate-conversion tolerance (0.01 cm = 0.1 mm), using the full-profile
    //    picker for all general point queries so buried twig vertices never override.
    const int32 VCount = Drawn.IsValid() ? Drawn->RestWood.Num() : 0;
    if (VCount > 0)
    {
        const bool bHaveCpuCache = bCpuFallbackActive && Drawn->ProceduralWood.Positions.Num() == VCount;
        const TelperionLimbPose* Poses = nullptr;
        uint32 PoseCount = 0u;
        if (!bHaveCpuCache)
        {
            telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount);
        }

        const FVector QueryUE = TelperionCoords::PositionToUE(QueryPtT);
        float BestVertDistSq = 0.01f * 0.01f; // 0.01 cm (0.1 mm) exact vertex tolerance
        uint32 MatchedLimb = TELPERION_LIMB_NONE;
        for (int32 i = 0; i < VCount; ++i)
        {
            const FTelperionWoodVertex& Rv = Drawn->RestWood[i];
            const uint32 Lid = Rv.LimbId;
            if (IncludedLimbs.Num() > 0 && !IncludedLimbs.Contains(Lid))
            {
                continue;
            }
            FVector VertUE;
            if (bHaveCpuCache)
            {
                VertUE = Drawn->ProceduralWood.Positions[i];
            }
            else if (Poses && PoseCount > 0u)
            {
                const uint32 SafeLid = Lid < PoseCount ? Lid : 0u;
                float OutPos[3];
                telperion_wind_deform_point(&Poses[SafeLid], Rv.Pos, OutPos, nullptr);
                VertUE = TelperionCoords::PositionToUE(OutPos);
            }
            else
            {
                VertUE = TelperionCoords::PositionToUE(Rv.Pos);
            }
            const float DistSq = FVector::DistSquared(QueryUE, VertUE);
            if (DistSq < BestVertDistSq)
            {
                BestVertDistSq = DistSq;
                MatchedLimb = Lid;
            }
        }
        if (MatchedLimb != TELPERION_LIMB_NONE &&
            telperion_wind_pick_limb(Solver.Get(), QueryPtT, &MatchedLimb, 1u, &OutLimbId, &OutChordS) == TELPERION_OK)
        {
            return true;
        }
    }

    // 2. Otherwise project directly onto every deformed segment of the exact retained
    //    curve profiles via telperion_wind_pick_limb (no coarse N-segment approximation).
    TArray<uint32> Allowed;
    const uint32* AllowedPtr = nullptr;
    uint32 AllowedCount = 0;
    if (IncludedLimbs.Num() > 0)
    {
        Allowed = IncludedLimbs.Array();
        AllowedPtr = Allowed.GetData();
        AllowedCount = static_cast<uint32>(Allowed.Num());
    }
    return telperion_wind_pick_limb(
               Solver.Get(),
               QueryPtT,
               AllowedPtr,
               AllowedCount,
               &OutLimbId,
               &OutChordS) == TELPERION_OK;
}

FTelperionStrikeOutcome UTelperionTreeComponent::ApplyAxeStrike(
    FVector WorldPoint,
    FVector WorldDir,
    float ImpulseNs,
    float CutWidthMeters
)
{
    FTelperionStrikeOutcome Out;
    if (!Solver.IsValid())
    {
        return Out;
    }

    const FTransform WorldToLocal = GetComponentTransform().Inverse();
    const FVector LocalUEPt = WorldToLocal.TransformPosition(WorldPoint);
    const FVector LocalUEDir = WorldToLocal.TransformVectorNoScale(WorldDir).GetSafeNormal();

    float PtT[3], DirT[3];
    TelperionCoords::PositionToTelperion(LocalUEPt, PtT);
    TelperionCoords::VectorToTelperion(LocalUEDir, DirT);

    uint32 LimbId = 0;
    float ChordS = 0.5f;
    if (!FindNearestLimb(FVector(PtT[0], PtT[1], PtT[2]), LimbId, ChordS))
    {
        return Out;
    }

    TelperionStrikeResult Res{};
    if (telperion_wind_apply_strike(
            Solver.Get(), LimbId, ChordS, DirT, ImpulseNs, CutWidthMeters, &Res) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("ApplyAxeStrike failed: %s"), *FTelperionSession::LastError());
        return Out;
    }

    Out.bHit = true;
    Out.LimbId = static_cast<int32>(Res.limb_id);
    Out.CutDepth = Res.cut_depth;
    Out.StiffnessFactor = Res.stiffness_factor;
    Out.bFractured = Res.fractured != 0;
    ActiveContactTimer = FMath::Max(ActiveContactTimer, 2.5f);

    if (Out.bFractured)
    {
        TelperionLimbInfo Info{};
        if (telperion_wind_limb_info(Solver.Get(), Res.limb_id, &Info) == TELPERION_OK)
        {
            Out.bTrunkFelled = Info.is_trunk != 0;
        }
        if (!HandlePendingFractures())
        {
            Out.bFractured = false;
            Out.bTrunkFelled = false;
        }
    }
    return Out;
}

bool UTelperionTreeComponent::PruneAtPoint(FVector WorldPoint, FVector WorldDir, float RadiusMeters)
{
    const FTelperionStrikeOutcome Res = ApplyAxeStrike(WorldPoint, WorldDir, 30.0f, FMath::Max(RadiusMeters * 2.5f, 0.25f));
    return Res.bHit && Res.bFractured;
}

bool UTelperionTreeComponent::HandlePendingFractures()
{
    if (!Solver.IsValid())
    {
        return false;
    }
    uint32 EventCount = 0;
    uint32 LimbCount = 0;
    if (telperion_wind_take_fractures(
            Solver.Get(), nullptr, 0, &EventCount, nullptr, 0, &LimbCount) != TELPERION_OK ||
        EventCount == 0)
    {
        return false;
    }

    TArray<TelperionFractureEvent> Events;
    Events.SetNumZeroed(static_cast<int32>(EventCount));
    TArray<uint32> SeveredLimbs;
    SeveredLimbs.SetNumZeroed(static_cast<int32>(LimbCount));
    if (telperion_wind_take_fractures(
            Solver.Get(),
            Events.GetData(), EventCount, &EventCount,
            SeveredLimbs.GetData(), LimbCount, &LimbCount) != TELPERION_OK)
    {
        return false;
    }

    if (CommitNewestGrowthBuild())
    {
        // The cut belongs on the session's tree, which has grown a year since these limbs broke.
        BreakAgain(Events);
        return HandlePendingFractures();
    }

    UWorld* World = GetWorld();
    const FTransform ComponentWorld = GetComponentTransform();

    bool bStandingChanged = false;
    bool bHadUnappliedFracture = false;
    for (const TelperionFractureEvent& Ev : Events)
    {
        TSet<uint32> DetachedSet;
        for (uint32 k = 0; k < Ev.severed_limbs_count; ++k)
        {
            DetachedSet.Add(SeveredLimbs[Ev.severed_limbs_offset + k]);
        }

        // Snapshot pre-cut mesh & solver before applying the botanical cut, then confirm
        // the botanical cut actually severed standing wood before spawning the detached piece.
        FTelperionMesh PieceMesh;
        FTelperionWindSolver PieceSolver;
        if (World && DetachedPieceClass && Session.IsValid())
        {
            const uint32 Age = telperion_session_age(Session.Get());
            const double SeasonAge = static_cast<double>(Age - 1) + static_cast<double>(SeasonFraction);
            TelperionMesh* PieceMeshRaw = nullptr;
            if (telperion_session_build_seasonal_mesh(Session.Get(), SeasonAge, 0.0f, 1.0f, 0u, &PieceMeshRaw) == TELPERION_OK)
            {
                PieceMesh.Reset(PieceMeshRaw);
                TelperionWindSolver* PieceSolverRaw = nullptr;
                if (telperion_wind_create(PieceMesh.Get(), &PieceSolverRaw) == TELPERION_OK)
                {
                    PieceSolver.Reset(PieceSolverRaw);
                }
            }
        }

        bool bCutSucceeded = false;
        if (Session.IsValid())
        {
            TelperionCutOutcome CutOutcome{};
            if (telperion_session_add_cut(Session.Get(), &Ev.cut_region, &CutOutcome) == TELPERION_OK &&
                CutOutcome.severed > 0u)
            {
                bCutSucceeded = true;
                bStandingChanged = true;
                UE_LOG(LogTelperion, Log,
                    TEXT("Registered botanical %s cut (severed=%u, removed_segments=%u)."),
                    Ev.kind == TELPERION_FRACTURE_TRUNK_FELL ? TEXT("TrunkFell") : TEXT("BranchSever"),
                    CutOutcome.severed, CutOutcome.removed_segments);
            }
            else
            {
                bHadUnappliedFracture = true;
            }
        }

        if (bCutSucceeded && World && DetachedPieceClass && PieceMesh.IsValid() && PieceSolver.IsValid())
        {
            ATelperionTreeActor* DetachedActor = World->SpawnActorDeferred<ATelperionTreeActor>(
                DetachedPieceClass,
                ComponentWorld,
                GetOwner(),
                nullptr,
                ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
            if (DetachedActor && DetachedActor->TreeComponent)
            {
                DetachedActor->TreeComponent->bAutoGenerateOnBeginPlay = false;
                DetachedActor->TreeComponent->BarkMaterial = BarkMaterial;
                DetachedActor->TreeComponent->LeafMaterial = LeafMaterial;
                DetachedActor->TreeComponent->FlowerMaterial = FlowerMaterial;
                DetachedActor->TreeComponent->BuiltInIdentityPoseTexture = BuiltInIdentityPoseTexture;
                DetachedActor->TreeComponent->BuiltInBarkMaterial = BuiltInBarkMaterial;
                DetachedActor->TreeComponent->BuiltInFoliageMaterial = BuiltInFoliageMaterial;
                DetachedActor->TreeComponent->BuiltInFoliageRtMaterial = BuiltInFoliageRtMaterial;
                DetachedActor->TreeComponent->bUseCpuPoseFallback = bUseCpuPoseFallback;
                DetachedActor->TreeComponent->bUseStaticMeshWood = bUseStaticMeshWood;
                DetachedActor->TreeComponent->bEnableMultiLodWood = bEnableMultiLodWood;
                DetachedActor->TreeComponent->WindWpoDisableDistanceCm = WindWpoDisableDistanceCm;
                DetachedActor->TreeComponent->FoliageLodPixelError = FoliageLodPixelError;
                DetachedActor->TreeComponent->MinWoodRadiusMeters = MinWoodRadiusMeters;
                DetachedActor->TreeComponent->WoodRadialSegmentsCap = WoodRadialSegmentsCap;
                DetachedActor->TreeComponent->SeasonFraction = SeasonFraction;
                DetachedActor->TreeComponent->CachedSeasonState = CachedSeasonState;
                DetachedActor->TreeComponent->bHasCachedSeasonState = bHasCachedSeasonState;
                for (int32 PhaseIdx = 0; PhaseIdx < 4; ++PhaseIdx)
                {
                    DetachedActor->TreeComponent->LeafPhase[PhaseIdx] = LeafPhase[PhaseIdx];
                }
                UGameplayStatics::FinishSpawningActor(DetachedActor, ComponentWorld);

                const FVector ImpulseDirUE = ComponentWorld.TransformVectorNoScale(
                    TelperionCoords::VectorToUE(Ev.impulse_dir)).GetSafeNormal();
                const bool bTrunkFell = Ev.kind == TELPERION_FRACTURE_TRUNK_FELL;
                const float ThrowStrength = bTrunkFell ? 85000.0f : 12000.0f;
                const FVector CutPtT(Ev.cut_point[0], Ev.cut_point[1], Ev.cut_point[2]);
                const FVector CutNormT(Ev.cut_normal[0], Ev.cut_normal[1], Ev.cut_normal[2]);
                DetachedActor->TreeComponent->InitializeDetachedPiece(
                    MoveTemp(PieceMesh),
                    MoveTemp(PieceSolver),
                    DetachedSet,
                    Ev.limb_id,
                    Ev.chord_s,
                    CutPtT,
                    CutNormT,
                    ImpulseDirUE * ThrowStrength,
                    bTrunkFell
                );
            }
            else if (DetachedActor)
            {
                UGameplayStatics::FinishSpawningActor(DetachedActor, ComponentWorld);
            }
        }
    }

    // Rebuild standing tree after a confirmed cut, or refresh solver state if an unapplied
    // fracture occurred so unchanged standing wood is never permanently locked as severed.
    if ((bStandingChanged || bHadUnappliedFracture) && Session.IsValid())
    {
        RebuildMeshAndSolver();
    }
    return bStandingChanged;
}

void UTelperionTreeComponent::BreakAgain(const TArray<TelperionFractureEvent>& Events)
{
    for (const TelperionFractureEvent& Ev : Events)
    {
        uint32 Limb = 0u;
        float ChordS = 0.0f, RadiusM = 0.0f;
        if (telperion_wind_pick_limb(Solver.Get(), Ev.cut_point, nullptr, 0u, &Limb, &ChordS) == TELPERION_OK &&
            telperion_wind_limb_sample(Solver.Get(), Limb, ChordS, nullptr, nullptr, &RadiusM) == TELPERION_OK)
        {
            const float ThroughM = 2.5f * FMath::Max(RadiusM, Ev.cut_radius);
            telperion_wind_apply_strike(Solver.Get(), Limb, ChordS, Ev.impulse_dir, 0.0f, ThroughM, nullptr);
        }
    }
}
