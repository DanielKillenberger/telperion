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
#include "TelperionGrowthTransition.h"
#include "TelperionRuntimeModule.h"
#include "TelperionSubsystem.h"
#include "TelperionTreeActor.h"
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

    struct FDirectMeshLod
    {
        TArray<FStaticMeshBuildVertex> Vertices;
        TArray<uint32> Indices;
        float ScreenSize = 1.0f;
    };

    uint64 HashCombine64(uint64 Seed, uint64 Value)
    {
        Seed ^= Value + 0x9e3779b97f4a7c15ULL + (Seed << 6) + (Seed >> 2);
        return Seed;
    }

    uint64 ComputeElementCacheKey(
        const TelperionElementView& View,
        const TelperionElementLodView* LodView,
        uint64 ParamHash,
        bool bHasFrames,
        bool bHasPivots,
        float LodPixelError)
    {
        uint64 Key = HashCombine64(0x54656c706572696fULL, ParamHash);
        Key = HashCombine64(Key, View.vertex_count);
        Key = HashCombine64(Key, View.index_count);
        Key = HashCombine64(Key, LodView ? LodView->level_count : 0u);
        Key = HashCombine64(Key, LodView ? LodView->total_index_count : 0u);
        Key = HashCombine64(Key, (bHasFrames ? 1u : 0u) | (bHasPivots ? 2u : 0u));
        Key = HashCombine64(Key, static_cast<uint64>(FMath::RoundToInt(LodPixelError * 1000.0f)));
        if (View.vertex_count > 0 && View.positions)
        {
            const uint32 FirstIdx = 0u;
            const uint32 LastIdx = View.vertex_count - 1u;
            for (int32 c = 0; c < 3; ++c)
            {
                uint32 Bits0 = 0u, Bits1 = 0u;
                FMemory::Memcpy(&Bits0, &View.positions[FirstIdx * 3u + c], sizeof(uint32));
                FMemory::Memcpy(&Bits1, &View.positions[LastIdx * 3u + c], sizeof(uint32));
                Key = HashCombine64(Key, Bits0);
                Key = HashCombine64(Key, Bits1);
            }
        }
        return Key == 0u ? 1u : Key;
    }

    UStaticMesh* BuildStaticMeshDirect(
        UObject* Outer,
        const FName& MeshName,
        const TArray<FDirectMeshLod>& Lods,
        int32 NumUVChannels,
        bool bHasVertexColors,
        bool bSupportRayTracing,
        float BoundsPadFraction,
        int32 RayTracingMaxTriangles = 0,
        bool bForceOpaqueRt = false,
        const FName& SlotName = FName(TEXT("TelperionSlot0")))
    {
        if (!Outer || Lods.Num() == 0 || Lods[0].Vertices.Num() == 0 || Lods[0].Indices.Num() < 3)
        {
            return nullptr;
        }

        const int32 NumLods = FMath::Min(Lods.Num(), MAX_STATIC_MESH_LODS);
        const int32 SafeUVChannels = FMath::Clamp(NumUVChannels, 1, MAX_STATIC_TEXCOORDS);

        UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Outer, MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), MeshName), RF_Transient);
        StaticMesh->NeverStream = true;
        StaticMesh->bSupportRayTracing = bSupportRayTracing;

        FStaticMaterial StaticMat(nullptr, SlotName);
#if WITH_EDITORONLY_DATA
        StaticMat.ImportedMaterialSlotName = SlotName;
#endif
        StaticMesh->GetStaticMaterials().Add(StaticMat);

        TUniquePtr<FStaticMeshRenderData> RenderData = MakeUnique<FStaticMeshRenderData>();
        RenderData->AllocateLODResources(NumLods);

        FBox BoundsBox(ForceInit);
        for (const FStaticMeshBuildVertex& V : Lods[0].Vertices)
        {
            BoundsBox += FVector(V.Position);
        }
        if (!BoundsBox.IsValid)
        {
            BoundsBox = FBox(FVector(-1.0), FVector(1.0));
        }

        for (int32 LodIdx = 0; LodIdx < NumLods; ++LodIdx)
        {
            const FDirectMeshLod& Src = Lods[LodIdx];
            FStaticMeshLODResources& Dst = RenderData->LODResources[LodIdx];

            Dst.VertexBuffers.PositionVertexBuffer.Init(Src.Vertices);
            Dst.VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(true);
            FStaticMeshVertexBufferFlags VbFlags;
            // Allow CPU reads only on compact shared element templates (<= 4096 verts) so
            // merged HWRT canopy proxies can read coarsest LOD vertices without shadow-copying wood.
            VbFlags.bNeedsCPUAccess = (Src.Vertices.Num() <= 4096);
            VbFlags.bUseBackwardsCompatibleF16TruncUVs = false;
            Dst.VertexBuffers.StaticMeshVertexBuffer.Init(Src.Vertices, SafeUVChannels, VbFlags);

            Dst.bHasColorVertexData = bHasVertexColors;
            if (bHasVertexColors)
            {
                Dst.VertexBuffers.ColorVertexBuffer.Init(Src.Vertices);
            }
            else
            {
                Dst.VertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, Src.Vertices.Num());
            }

            uint32 MinVertIdx = TNumericLimits<uint32>::Max();
            uint32 MaxVertIdx = 0u;
            for (uint32 Idx : Src.Indices)
            {
                MinVertIdx = FMath::Min(MinVertIdx, Idx);
                MaxVertIdx = FMath::Max(MaxVertIdx, Idx);
            }
            const EIndexBufferStride::Type Stride = (MaxVertIdx > TNumericLimits<uint16>::Max())
                ? EIndexBufferStride::Force32Bit
                : EIndexBufferStride::Force16Bit;

            Dst.IndexBuffer.SetIndices(Src.Indices, Stride);
            Dst.bHasDepthOnlyIndices = true;
            Dst.DepthOnlyIndexBuffer.SetIndices(Src.Indices, Stride);
            Dst.DepthOnlyNumTriangles = Src.Indices.Num() / 3;

            FStaticMeshSection& Sec = Dst.Sections.AddDefaulted_GetRef();
            Sec.MaterialIndex = 0;
            Sec.FirstIndex = 0;
            Sec.NumTriangles = Src.Indices.Num() / 3;
            Sec.MinVertexIndex = MinVertIdx;
            Sec.MaxVertexIndex = MaxVertIdx;
            Sec.bEnableCollision = false;
            Sec.bCastShadow = true;
            Sec.bVisibleInRayTracing = bSupportRayTracing;
            Sec.bAffectDistanceFieldLighting = false;
            Sec.bForceOpaque = bForceOpaqueRt;

#if WITH_EDITORONLY_DATA
            FMeshSectionInfo SecInfo(0);
            SecInfo.bEnableCollision = false;
            SecInfo.bCastShadow = true;
            SecInfo.bVisibleInRayTracing = bSupportRayTracing;
            SecInfo.bAffectDistanceFieldLighting = false;
            SecInfo.bForceOpaque = bForceOpaqueRt;
            StaticMesh->GetSectionInfoMap().Set(LodIdx, 0, SecInfo);
#endif

            RenderData->ScreenSize[LodIdx].Default = Src.ScreenSize;
        }

        RenderData->Bounds = FBoxSphereBounds(BoundsBox);

        bool bInitRT = bSupportRayTracing;
#if !WITH_EDITOR
        if (!IsRayTracingAllowed())
        {
            bInitRT = false;
        }
#endif
        if (bInitRT)
        {
#if RHI_RAYTRACING
            if (RayTracingMaxTriangles > 0 && NumLods > 1 && (Lods[0].Indices.Num() / 3) > RayTracingMaxTriangles)
            {
                int32 RtLod = NumLods - 1;
                for (int32 l = 1; l < NumLods; ++l)
                {
                    if ((Lods[l].Indices.Num() / 3) <= RayTracingMaxTriangles)
                    {
                        RtLod = l;
                        break;
                    }
                }
                RenderData->RayTracingProxy = new FStaticMeshRayTracingProxy();
                RenderData->RayTracingProxy->bUsingRenderingLODs = false;
                RenderData->RayTracingProxy->LODVertexFactories = new FStaticMeshVertexFactoriesArray();
                RenderData->RayTracingProxy->LODVertexFactories->Emplace(GMaxRHIFeatureLevel);

                FStaticMeshLODResources& RtSrc = RenderData->LODResources[RtLod];
                FStaticMeshRayTracingProxyLOD* RtEntry = new FStaticMeshRayTracingProxyLOD();
                RtEntry->bOwnsRayTracingGeometry = true;
                RtEntry->RayTracingGeometry = new FRayTracingGeometry();
                RtEntry->Sections = &RtSrc.Sections;
                RtEntry->VertexBuffers = &RtSrc.VertexBuffers;
                RtEntry->IndexBuffer = &RtSrc.IndexBuffer;
                RtEntry->bOwnsBuffers = false;
                RenderData->RayTracingProxy->LODs.Add(RtEntry);
            }
            else
#endif
            {
                RenderData->InitializeRayTracingRepresentationFromRenderingLODs();
            }
        }

        StaticMesh->SetRenderData(MoveTemp(RenderData));
        StaticMesh->InitResources();
        if (FStaticMeshRenderData* LiveRD = StaticMesh->GetRenderData())
        {
            for (int32 LodIdx = 0; LodIdx < NumLods; ++LodIdx)
            {
                LiveRD->ScreenSize[LodIdx].Default = Lods[LodIdx].ScreenSize;
            }
        }

        if (BoundsPadFraction > 0.0f)
        {
            const float PadScalar = FMath::Max(static_cast<float>(BoundsBox.GetExtent().Size()) * BoundsPadFraction, 1.0f);
            const FVector Pad(PadScalar);
            StaticMesh->SetPositiveBoundsExtension(Pad);
            StaticMesh->SetNegativeBoundsExtension(Pad);
        }
        StaticMesh->CalculateExtendedBounds();
        StaticMesh->CreateBodySetup();
        if (UBodySetup* BS = StaticMesh->GetBodySetup())
        {
            BS->InvalidatePhysicsData();
        }
        return StaticMesh;
    }

    bool CompactIndexedLod(
        const TArray<FStaticMeshBuildVertex>& AllVerts,
        const TArray<uint32>& FilteredIndices,
        float ScreenSize,
        FDirectMeshLod& OutLod)
    {
        if (FilteredIndices.Num() < 3)
        {
            return false;
        }
        TArray<int32> Remap;
        Remap.Init(-1, AllVerts.Num());
        OutLod.Vertices.Reset();
        OutLod.Indices.Reset();
        OutLod.Indices.Reserve(FilteredIndices.Num());
        OutLod.ScreenSize = ScreenSize;

        for (uint32 OldIdx : FilteredIndices)
        {
            if (OldIdx >= static_cast<uint32>(AllVerts.Num()))
            {
                return false;
            }
            int32 NewIdx = Remap[OldIdx];
            if (NewIdx < 0)
            {
                NewIdx = OutLod.Vertices.Num();
                Remap[OldIdx] = NewIdx;
                OutLod.Vertices.Add(AllVerts[OldIdx]);
            }
            OutLod.Indices.Add(static_cast<uint32>(NewIdx));
        }
        return OutLod.Vertices.Num() > 0 && OutLod.Indices.Num() >= 3;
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

void UTelperionTreeComponent::ApplyWpoDistanceSettings()
{
    const int32 WpoDist = FMath::Max(FMath::RoundToInt(WindWpoDisableDistanceCm), 0);
    // Keep foliage WPO active at all distances during partial spring leaf expansion so
    // distant trees scale buds smoothly around each leaf pivot; bare winter and autumn
    // shedding are enforced independently by component visibility and pixel OpacityMask.
    const bool bPartialLeafScale = bHasCachedSeasonState
        && CachedSeasonState.leaf_scale > 0.001f
        && CachedSeasonState.leaf_scale < 0.995f;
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
        LeafInstances->WorldPositionOffsetDisableDistance = (bPartialLeafScale || bGrowthTransitionActive) ? 0 : WpoDist;
        const bool bMergedRtActive = FoliageRtProxyComponent && FoliageRtProxyComponent->GetStaticMesh() != nullptr;
        LeafInstances->bVisibleInRayTracing = !bMergedRtActive;
        // When HWRT ray-traced shadows are active alongside the merged opaque canopy proxy,
        // FoliageRtProxyComponent casts all canopy RT shadows, so skip redundant raster/VSM
        // shadow-depth culling and batch submission on LeafInstances.
        const IConsoleVariable* RtShadowsCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Shadows"));
        const bool bWantLeafRasterShadow = !(bMergedRtActive && RtShadowsCvar && RtShadowsCvar->GetInt() != 0);
        if (static_cast<bool>(LeafInstances->CastShadow) != bWantLeafRasterShadow)
        {
            LeafInstances->SetCastShadow(bWantLeafRasterShadow);
        }
    }
    if (FoliageRtProxyComponent && GeneratedLeafRtProxyMesh)
    {
        const bool bShowRtProxy = !bHasCachedSeasonState
            ? true
            : (CachedSeasonState.leaf_keep > 0.05f && CachedSeasonState.leaf_scale > 0.05f);
        if (FoliageRtProxyComponent->IsVisible() != bShowRtProxy)
        {
            FoliageRtProxyComponent->SetVisibility(bShowRtProxy, false);
        }
    }
    if (FlowerInstances)
    {
        FlowerInstances->bEvaluateWorldPositionOffset = !bUseCpuPoseFallback;
        FlowerInstances->bEvaluateWorldPositionOffsetInRayTracing = bEvaluateWpoInRayTracing && !bUseCpuPoseFallback;
        FlowerInstances->WorldPositionOffsetDisableDistance = bActiveFlowerBloom ? 0 : WpoDist;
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
        LeafInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionLeafInstances"));
        LeafInstances->SetupAttachment(this);
        LeafInstances->RegisterComponent();
        LeafInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        LeafInstances->BoundsScale = 1.35f;
        LeafInstances->CastShadow = true;
        LeafInstances->bCastDynamicShadow = true;
        LeafInstances->bCastStaticShadow = true;
        LeafInstances->bAffectDistanceFieldLighting = false;
        LeafInstances->SetCastShadow(true);
        LeafInstances->MarkRenderStateDirty();
    }
    if (!FlowerInstances)
    {
        FlowerInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionFlowerInstances"));
        FlowerInstances->SetupAttachment(this);
        FlowerInstances->RegisterComponent();
        FlowerInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        FlowerInstances->BoundsScale = 1.35f;
        FlowerInstances->CastShadow = true;
        FlowerInstances->bCastDynamicShadow = true;
        FlowerInstances->bCastStaticShadow = true;
        FlowerInstances->bAffectDistanceFieldLighting = false;
        FlowerInstances->SetCastShadow(true);
        FlowerInstances->MarkRenderStateDirty();
    }
    ApplyWpoDistanceSettings();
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
    if (bAutoGenerateOnBeginPlay && !bIsDetachedPiece && !Session.IsValid())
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
    Solver.Reset();
    Mesh.Reset();
    Session.Reset();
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

bool UTelperionTreeComponent::StepYears(int32 Years)
{
    if (!Session.IsValid() || Years < 0)
    {
        return false;
    }
    uint32 CommittedAge = 0;
    if (telperion_session_step_year(Session.Get(), static_cast<uint32>(Years), &CommittedAge) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("StepYears(%d) failed: %s"), Years, *FTelperionSession::LastError());
        return false;
    }
    return RebuildMeshAndSolver();
}

bool UTelperionTreeComponent::SetSeason(float NewSeasonFraction)
{
    if (!FMath::IsFinite(NewSeasonFraction))
    {
        return false;
    }
    SeasonFraction = FMath::Clamp(NewSeasonFraction, 0.001f, 1.0f);
    if (!Session.IsValid())
    {
        return false;
    }
    if (!Mesh.IsValid())
    {
        return RebuildMeshAndSolver();
    }
    const uint32 CommittedAge = telperion_session_age(Session.Get());
    if (CommittedAge == 0u)
    {
        return false;
    }
    const double SeasonAge = static_cast<double>(CommittedAge - 1u) + static_cast<double>(SeasonFraction);
    TelperionSeasonState State{};
    if (telperion_session_season_state(Session.Get(), SeasonAge, &State) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("telperion_session_season_state failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    CachedSeasonState = State;
    bHasCachedSeasonState = true;
    for (int32 i = 0; i < 4; ++i)
    {
        LeafPhase[i] = State.leaf_phase[i];
    }
    ApplySeasonalMaterialState();
    if (bUseCpuPoseFallback && Solver.IsValid())
    {
        const TelperionLimbPose* Poses = nullptr;
        uint32 PoseCount = 0u;
        if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
        {
            ApplyLimbPosesCpuFallback(Poses, PoseCount);
        }
    }
    return true;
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

bool UTelperionTreeComponent::InitializeEmptySessionFromParams(const TArray<float>& Params, int32 InSeed, int32 InMaxAgeYears)
{
    if (!ValidateParameters(Params))
    {
        return false;
    }
    const int32 SafeMaxAge = FMath::Max(InMaxAgeYears, 1);
    TelperionSession* RawSession = nullptr;
    if (telperion_session_create(
            Params.GetData(),
            static_cast<uint32>(Params.Num()),
            static_cast<uint32>(InSeed),
            static_cast<uint32>(SafeMaxAge),
            &RawSession) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_session_create failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    Session.Reset(RawSession);
    MeshAge = 0;
    CurrentParams = Params;
    Seed = InSeed;
    MaxAgeYears = SafeMaxAge;
    Mesh.Reset();
    Solver.Reset();
    IncludedLimbs.Empty();
    bIsDetachedPiece = false;
    bHasCutPartition = false;
    CachedLeafElementKey = 0u;
    CachedFlowerElementKey = 0u;
    GeneratedLeafMesh = nullptr;
    GeneratedFlowerMesh = nullptr;
    GeneratedLeafRtProxyMesh = nullptr;
    return true;
}

bool UTelperionTreeComponent::SetGrowthObstacles(const TArray<TelperionObstacle>& Obstacles)
{
    if (!Session.IsValid())
    {
        return false;
    }
    return telperion_session_set_obstacles(
        Session.Get(),
        Obstacles.Num() > 0 ? Obstacles.GetData() : nullptr,
        static_cast<uint32>(Obstacles.Num())) == TELPERION_OK;
}

bool UTelperionTreeComponent::StepGrowthYearOnly(int32 Years, int32* OutCommittedAge)
{
    if (!Session.IsValid() || Years < 0)
    {
        return false;
    }
    uint32 CommittedAge = 0u;
    if (telperion_session_step_year(Session.Get(), static_cast<uint32>(Years), &CommittedAge) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("StepGrowthYearOnly(%d) failed: %s"), Years, *FTelperionSession::LastError());
        return false;
    }
    if (OutCommittedAge)
    {
        *OutCommittedAge = static_cast<int32>(CommittedAge);
    }
    return true;
}

bool UTelperionTreeComponent::GetCrownSummary(TelperionCrownSummary& OutSummary) const
{
    if (!Session.IsValid())
    {
        return false;
    }
    return telperion_session_crown_summary(Session.Get(), &OutSummary) == TELPERION_OK;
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

bool UTelperionTreeComponent::FinalizeGrowthMesh(bool bFastGrowthStep)
{
    return RebuildMeshAndSolver(true, bFastGrowthStep);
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

bool UTelperionTreeComponent::RebuildSessionFromParams(const TArray<float>& Params, int32 TargetAge)
{
    const uint32 SafeMaxAge = static_cast<uint32>(FMath::Max(MaxAgeYears, TargetAge));
    TelperionSession* RawSession = nullptr;
    if (telperion_session_create(
            Params.GetData(),
            static_cast<uint32>(Params.Num()),
            static_cast<uint32>(Seed),
            SafeMaxAge,
            &RawSession) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_session_create failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    FTelperionSession NewSession(RawSession);
    uint32 CommittedAge = 0;
    if (telperion_session_step_year(NewSession.Get(), static_cast<uint32>(FMath::Max(TargetAge, 1)), &CommittedAge) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("Initial step_year failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    // The new tree replaces the current one only once its mesh is built.
    Swap(Session, NewSession);
    if (!RebuildMeshAndSolver(false, false))
    {
        Swap(Session, NewSession);
        return false;
    }
    CurrentParams = Params;
    return true;
}

bool UTelperionTreeComponent::RebuildMeshAndSolver(bool bPreserveDamage, bool bFastGrowthStep)
{
    if (!Session.IsValid())
    {
        return false;
    }
    const uint32 CommittedAge = telperion_session_age(Session.Get());
    if (CommittedAge == 0)
    {
        return false;
    }
    const TArray<FSavedLimbDamage> SavedDamage = bPreserveDamage ? SnapshotIntactDamage() : TArray<FSavedLimbDamage>();
    const double SeasonAge = static_cast<double>(CommittedAge - 1) + static_cast<double>(FMath::Clamp(SeasonFraction, 0.001f, 1.0f));

    TelperionMesh* RawMesh = nullptr;
    const float SafeMinWoodR = FMath::Max(MinWoodRadiusMeters, 0.0f);
    const uint32 SafeRadialCap = static_cast<uint32>(FMath::Max(WoodRadialSegmentsCap, 0));
    if (telperion_session_build_seasonal_mesh(Session.Get(), SeasonAge, SafeMinWoodR, 1.0f, SafeRadialCap, &RawMesh) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_session_build_seasonal_mesh failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    FTelperionGrowthTransition Transition;
    const bool bAnimate = bEnableIntraYearGrowthTransition && bPreserveDamage && Mesh.IsValid()
        && MeshAge > 0 && CommittedAge == MeshAge + 1 && bUseStaticMeshWood && !bUseCpuPoseFallback
        && !bIsDetachedPiece && !bHasCutPartition && IncludedLimbs.IsEmpty()
        && Transition.Prepare(Mesh.Get(), RawMesh);
    Mesh.Reset(RawMesh);
    MeshAge = CommittedAge;

    TelperionSeasonState SeasonState{};
    if (telperion_session_season_state(Session.Get(), SeasonAge, &SeasonState) == TELPERION_OK)
    {
        CachedSeasonState = SeasonState;
        bHasCachedSeasonState = true;
    }
    else
    {
        bHasCachedSeasonState = false;
    }

    TelperionWindSolver* RawSolver = nullptr;
    if (telperion_wind_create(Mesh.Get(), &RawSolver) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_wind_create failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    Solver.Reset(RawSolver);
    RestoreSavedDamage(SavedDamage);
    if (!bPreserveDamage)
    {
        CachedLeafElementKey = 0u;
        CachedFlowerElementKey = 0u;
        GeneratedLeafMesh = nullptr;
        GeneratedFlowerMesh = nullptr;
        GeneratedLeafRtProxyMesh = nullptr;
        IncludedLimbs.Empty();
        bIsDetachedPiece = false;
        bHasCutPartition = false;
    }

    EnsureRenderSubcomponents();
    PopulateVisualComponentsFromMesh(bFastGrowthStep, bAnimate ? &Transition : nullptr);
    return true;
}

TArray<UTelperionTreeComponent::FSavedLimbDamage> UTelperionTreeComponent::SnapshotIntactDamage() const
{
    TArray<FSavedLimbDamage> Out;
    if (!Solver.IsValid())
    {
        return Out;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (uint32 i = 0; i < Count; ++i)
    {
        TelperionLimbDamage Dmg{};
        TelperionLimbInfo Info{};
        if (telperion_wind_limb_damage(Solver.Get(), i, &Dmg) == TELPERION_OK &&
            Dmg.cut_depth > 0.0f && Dmg.severed == 0u &&
            telperion_wind_limb_info(Solver.Get(), i, &Info) == TELPERION_OK)
        {
            FSavedLimbDamage Entry;
            Entry.PivotT = FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]);
            Entry.ChordS = Dmg.cut_chord_s;
            Entry.CutDepthRatio = Dmg.cut_depth;
            const FVector StoredDir(Dmg.notch_dir[0], Dmg.notch_dir[1], Dmg.notch_dir[2]);
            Entry.NotchDirT = StoredDir.IsNearlyZero() ? FVector(0.0, -1.0, 0.0) : StoredDir.GetSafeNormal();
            Out.Add(Entry);
        }
    }
    return Out;
}

void UTelperionTreeComponent::RestoreSavedDamage(const TArray<FSavedLimbDamage>& Saved)
{
    if (!Solver.IsValid() || Saved.Num() == 0)
    {
        return;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (const FSavedLimbDamage& Entry : Saved)
    {
        uint32 BestLimb = TELPERION_LIMB_NONE;
        float BestDistSq = 0.15f * 0.15f; // match surviving limb within 15 cm of original pivot
        for (uint32 i = 0; i < Count; ++i)
        {
            TelperionLimbInfo Info{};
            if (telperion_wind_limb_info(Solver.Get(), i, &Info) != TELPERION_OK)
            {
                continue;
            }
            const float DistSq = FVector::DistSquared(Entry.PivotT, FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]));
            if (DistSq < BestDistSq)
            {
                BestDistSq = DistSq;
                BestLimb = i;
            }
        }
        if (BestLimb != TELPERION_LIMB_NONE)
        {
            float RealRadius = 0.0f;
            if (telperion_wind_limb_sample(Solver.Get(), BestLimb, Entry.ChordS, nullptr, nullptr, &RealRadius) == TELPERION_OK &&
                RealRadius > 0.0f)
            {
                const float DirT[3] = {
                    static_cast<float>(Entry.NotchDirT.X),
                    static_cast<float>(Entry.NotchDirT.Y),
                    static_cast<float>(Entry.NotchDirT.Z)
                };
                // Re-apply structural notch depth without injecting a spurious impulse.
                const float RestoredCutMeters = FMath::Min(Entry.CutDepthRatio, 0.99f) * 2.0f * RealRadius;
                telperion_wind_apply_strike(Solver.Get(), BestLimb, Entry.ChordS, DirT, 0.0f, RestoredCutMeters, nullptr);
            }
        }
    }
}

bool UTelperionTreeComponent::PassesCutPartition(uint32 LimbId, const float PosT[3]) const
{
    if (!bHasCutPartition || LimbId != CutPartitionLimbId)
    {
        return true;
    }
    const FVector P(PosT[0], PosT[1], PosT[2]);
    return FVector::DotProduct(P - CutPartitionPointT, CutPartitionNormalT) >= -0.02;
}

void UTelperionTreeComponent::GetActiveWoodLocalBounds(FVector& OutCenterUE, float& OutRadiusCm) const
{
    if (bCpuFallbackActive && DeformedWoodPositions.Num() > 0)
    {
        FBox Box(ForceInit);
        for (const FVector& P : DeformedWoodPositions)
        {
            Box += P;
        }
        OutCenterUE = Box.GetCenter();
        OutRadiusCm = FMath::Max(static_cast<float>(Box.GetExtent().GetMin()) * 0.25f, 6.0f);
        return;
    }
    if (!RestWoodBounds.IsValid)
    {
        OutCenterUE = FVector::ZeroVector;
        OutRadiusCm = 12.0f;
        return;
    }
    OutCenterUE = RestWoodBounds.GetCenter();
    OutRadiusCm = FMath::Max(static_cast<float>(RestWoodBounds.GetExtent().GetMin()) * 0.25f, 6.0f);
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

    EnsureRenderSubcomponents();
    PopulateVisualComponentsFromMesh();

    if (ATelperionTreeActor* TreeActor = Cast<ATelperionTreeActor>(GetOwner()))
    {
        FVector LocalCenterUE = FVector::ZeroVector;
        float AnchorRadiusCm = 12.0f;
        GetActiveWoodLocalBounds(LocalCenterUE, AnchorRadiusCm);
        const float MassKg = bIsFelledTrunk ? 350.0f : 35.0f;
        TreeActor->EnableDynamicRigidBody(InitialImpulseWorld, MassKg, LocalCenterUE, AnchorRadiusCm);
    }
}

void UTelperionTreeComponent::PopulateVisualComponentsFromMesh(bool bFastGrowthStep,
    FTelperionGrowthTransition* Transition)
{
    bGrowthTransitionActive = Transition != nullptr;
    GrowthFold = Transition ? 1.f : 0.f;
    bSeasonUniformsBound = false;
    const bool bWantStaticWood = bUseStaticMeshWood && !bUseCpuPoseFallback;
    if (!Mesh.IsValid() || (bWantStaticWood ? !WoodStaticMeshComponent : !WoodMesh))
    {
        return;
    }

    TelperionWoodView Wood{};
    TelperionElementView LeafElem{};
    TelperionElementView OrganElem{};
    TelperionFoliageView Foliage{};
    TelperionColliderView Colliders{};
    if (telperion_mesh_wood(Mesh.Get(), &Wood) != TELPERION_OK ||
        telperion_mesh_leaf_element(Mesh.Get(), &LeafElem) != TELPERION_OK ||
        telperion_mesh_organ_element(Mesh.Get(), &OrganElem) != TELPERION_OK ||
        telperion_mesh_foliage(Mesh.Get(), &Foliage) != TELPERION_OK ||
        telperion_mesh_colliders(Mesh.Get(), &Colliders) != TELPERION_OK)
    {
        return;
    }

    TelperionWoodGrowthView WoodGrowth{}, CoarseGrowth{};
    if (Transition)
    {
        telperion_mesh_wood_growth(Mesh.Get(), &WoodGrowth);
        telperion_mesh_wood_coarse_growth(Mesh.Get(), &CoarseGrowth);
    }
    auto PackGrowth = [](FStaticMeshBuildVertex& V, const TelperionWoodGrowthView& View, uint32 Index)
    {
        const FVector Shift = Index < View.vertex_count
            ? TelperionCoords::PositionToUE(View.collapse_deltas + 3 * Index) : FVector::ZeroVector;
        V.UVs[5].Y = float(Shift.X);
        V.UVs[6] = FVector2f(float(Shift.Y), float(Shift.Z));
    };

    TelperionMaterialInfo MatInfo{};
    if (telperion_mesh_material(Mesh.Get(), &MatInfo) == TELPERION_OK)
    {
        const float Ap = FMath::Clamp(MatInfo.autumn_progress, 0.0f, 1.0f);
        CachedLeafColor = FLinearColor(
            FMath::Lerp(MatInfo.leaf_rgb[0], MatInfo.autumn_rgb[0], Ap),
            FMath::Lerp(MatInfo.leaf_rgb[1], MatInfo.autumn_rgb[1], Ap),
            FMath::Lerp(MatInfo.leaf_rgb[2], MatInfo.autumn_rgb[2], Ap),
            1.0f);
        CachedFlowerColor = FLinearColor(
            MatInfo.petal_rgb[0],
            MatInfo.petal_rgb[1],
            MatInfo.petal_rgb[2],
            1.0f);
    }
    TelperionProceduralPbrInfo PbrInfo{};
    if (telperion_mesh_procedural_pbr(Mesh.Get(), &PbrInfo) == TELPERION_OK)
    {
        CachedPbrInfo = PbrInfo;
        bHasCachedPbrInfo = true;
    }

    TelperionWoodAttributesView WoodAttrs{};
    const bool bHasWoodAttrs = (telperion_mesh_wood_attributes(Mesh.Get(), &WoodAttrs) == TELPERION_OK) &&
        WoodAttrs.vertex_count == Wood.vertex_count &&
        WoodAttrs.radii != nullptr &&
        WoodAttrs.sky_visibility != nullptr;

    const float* WoodContactsPtr = nullptr;
    uint32 WoodContactsCount = 0u;
    const bool bHasWoodContacts =
        (telperion_mesh_wood_contacts(Mesh.Get(), &WoodContactsPtr, &WoodContactsCount) == TELPERION_OK) &&
        WoodContactsPtr != nullptr &&
        WoodContactsCount == Wood.vertex_count;

    TelperionFoliageAttributesView FoliageAttrs{};
    const bool bHasFoliageAttrs = (telperion_mesh_foliage_attributes(Mesh.Get(), &FoliageAttrs) == TELPERION_OK) &&
        FoliageAttrs.total_count == Foliage.total_count &&
        FoliageAttrs.sky_visibility != nullptr;

    TelperionUnifiedMaterialParams UnifiedMat{};
    if (telperion_mesh_material_params_v2(Mesh.Get(), &UnifiedMat) == TELPERION_OK)
    {
        if (telperion_mesh_leaf_phase(Mesh.Get(), LeafPhase) != TELPERION_OK ||
            telperion_mesh_blade_variation(Mesh.Get(), BladeVariation) != TELPERION_OK ||
            telperion_mesh_leaf_pose_params(Mesh.Get(), LeafPoseParams) != TELPERION_OK ||
            telperion_mesh_leaf_back_pubescence(Mesh.Get(), &LeafBackPubescence) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Could not read leaf variation"));
            return;
        }
        if (bHasCachedSeasonState)
        {
            for (int32 PhaseIdx = 0; PhaseIdx < 4; ++PhaseIdx)
            {
                LeafPhase[PhaseIdx] = CachedSeasonState.leaf_phase[PhaseIdx];
            }
        }
        if (telperion_mesh_exfoliation(Mesh.Get(), Shedding) != TELPERION_OK ||
            telperion_mesh_inner_bark(Mesh.Get(), InnerBark) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Could not read bark exfoliation or inner periderm"));
            return;
        }
        CachedUnifiedMaterial = UnifiedMat;
        bHasCachedUnifiedMaterial = true;
        const FTelperionAtlasTexturePair BarkAtlases = FTelperionDefaultMaterials::GetOrBakeBarkAtlases(
            Mesh.Get(), CachedUnifiedMaterial.bark_param_hash);
        const FTelperionAtlasTexturePair LeafAtlases = FTelperionDefaultMaterials::GetOrBakeLeafAtlases(
            Mesh.Get(), CachedUnifiedMaterial.leaf_param_hash);
        CachedBarkAtlasA = BarkAtlases.AtlasA;
        CachedBarkAtlasB = BarkAtlases.AtlasB;
        CachedLeafAtlasA = LeafAtlases.AtlasA;
        CachedLeafAtlasB = LeafAtlases.AtlasB;
        CachedLeafAlphaCoverage = LeafAtlases.AlphaCoverage;
    }

    const bool bFilter = IncludedLimbs.Num() > 0;
    TArray<int32> OldToNew;
    OldToNew.Init(-1, static_cast<int32>(Wood.vertex_count));

    RestWoodVertices.Reset();
    RestWoodBounds = FBox(ForceInit);
    DeformedWoodPositions.Reset();
    DeformedWoodNormals.Reset();
    WoodUV0.Reset();
    WoodUV1.Reset();
    WoodUV2.Reset();
    WoodColors.Reset();
    WoodTangents.Reset();
    WoodIndices.Reset();

    TArray<FVector> StaticWoodPositions;
    TArray<FVector> StaticWoodNormals;
    TArray<FVector2D> StaticWoodUV0;
    TArray<FVector2D> StaticWoodUV1;
    TArray<FVector2D> StaticWoodUV2;
    TArray<FLinearColor> StaticWoodColors;
    TArray<FProcMeshTangent> StaticWoodTangents;
    TArray<int32> StaticWoodIndices;

    TArray<FStaticMeshBuildVertex> DirectWoodVerts;
    TArray<float> DirectWoodRadiiM;
    TArray<uint32> DirectWoodIndices;

    const int32 ReserveVerts = static_cast<int32>(Wood.vertex_count);
    RestWoodVertices.Reserve(ReserveVerts);
    if (bWantStaticWood)
    {
        DirectWoodVerts.Reserve(ReserveVerts);
        DirectWoodRadiiM.Reserve(ReserveVerts);
    }
    else
    {
        StaticWoodPositions.Reserve(ReserveVerts);
        StaticWoodNormals.Reserve(ReserveVerts);
        StaticWoodUV0.Reserve(ReserveVerts);
        StaticWoodUV1.Reserve(ReserveVerts);
        StaticWoodUV2.Reserve(ReserveVerts);
        StaticWoodColors.Reserve(ReserveVerts);
        StaticWoodTangents.Reserve(ReserveVerts);
    }

    for (uint32 i = 0; i < Wood.vertex_count; ++i)
    {
        const uint32 Lid = Wood.limb_ids[i];
        if (bFilter && !IncludedLimbs.Contains(Lid))
        {
            continue;
        }
        const float PosT[3] = {
            Wood.positions[i * 3 + 0],
            Wood.positions[i * 3 + 1],
            Wood.positions[i * 3 + 2]
        };
        if (!PassesCutPartition(Lid, PosT))
        {
            continue;
        }
        const int32 NewIdx = RestWoodVertices.Num();
        OldToNew[i] = NewIdx;

        FRestWoodVertex Rv;
        Rv.Pos[0] = PosT[0];
        Rv.Pos[1] = PosT[1];
        Rv.Pos[2] = PosT[2];
        Rv.Normal[0] = Wood.normals[i * 3 + 0];
        Rv.Normal[1] = Wood.normals[i * 3 + 1];
        Rv.Normal[2] = Wood.normals[i * 3 + 2];
        Rv.LimbId = Lid;
        RestWoodVertices.Add(Rv);

        const FVector PosUE = TelperionCoords::PositionToUE(Rv.Pos);
        RestWoodBounds += PosUE;
        const FVector NormUE = TelperionCoords::VectorToUE(Rv.Normal).GetSafeNormal();
        const double RadiusM = bHasWoodAttrs ? static_cast<double>(WoodAttrs.radii[i]) : 0.05;
        const double SkyVis = bHasWoodAttrs ? static_cast<double>(WoodAttrs.sky_visibility[i]) : 1.0;
        const FLinearColor LinearCol(
            Wood.colors[i * 4 + 0],
            Wood.colors[i * 4 + 1],
            Wood.colors[i * 4 + 2],
            Wood.colors[i * 4 + 3]);

        const float TanT[3] = {
            Wood.tangents[i * 4 + 0],
            Wood.tangents[i * 4 + 1],
            Wood.tangents[i * 4 + 2]
        };
        const FVector TanUE = TelperionCoords::VectorToUE(TanT).GetSafeNormal();
        // Reflection det(M) = -1 negates cross(N_ue, T_ue) relative to Telperion space,
        // so TangentY = cross(N_ue, T_ue) * (bFlipBitangent ? -1 : +1) needs > 0.0f.
        const bool bFlipBitangent = Wood.tangents[i * 4 + 3] > 0.0f;

        if (bWantStaticWood)
        {
            FStaticMeshBuildVertex V{};
            V.Position = FVector3f(PosUE);
            V.TangentX = FVector3f(TanUE);
            V.TangentZ = FVector3f(NormUE);
            V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX).GetSafeNormal() * (bFlipBitangent ? -1.0f : 1.0f);
            V.Color = LinearCol.ToFColor(false);
            V.UVs[0] = FVector2f(Wood.uvs[i * 2 + 0], Wood.uvs[i * 2 + 1]);
            V.UVs[1] = FVector2f(Wood.bark_maturation[i], static_cast<float>(Lid));
            V.UVs[2] = FVector2f(static_cast<float>(RadiusM), static_cast<float>(SkyVis));
            if (bHasWoodContacts)
            {
                const float* C = WoodContactsPtr + i * 4;
                const float PShare = FMath::Clamp(C[3], 0.0f, 1.0f);
                float SinA = 0.0f;
                float CosA = 1.0f;
                FMath::SinCos(&SinA, &CosA, C[1]);
                // Share-weighted periodic parent chart: eliminates 0/2pi wrap seams and
                // prevents fade-out boundary triangles from pulling parent coords toward zero.
                V.UVs[3] = FVector2f(C[0] * PShare, C[2] * PShare);
                V.UVs[4] = FVector2f(CosA * PShare, SinA * PShare);
                V.UVs[5] = FVector2f(PShare, 0.0f);
            }
            else
            {
                V.UVs[3] = FVector2f(0.0f, 0.0f);
                V.UVs[4] = FVector2f(0.0f, 0.0f);
                V.UVs[5] = FVector2f(0.0f, 0.0f);
            }
            PackGrowth(V, WoodGrowth, i);
            DirectWoodVerts.Add(V);
            DirectWoodRadiiM.Add(static_cast<float>(RadiusM));
        }
        else
        {
            StaticWoodPositions.Add(PosUE);
            StaticWoodNormals.Add(NormUE);
            StaticWoodUV0.Add(FVector2D(Wood.uvs[i * 2 + 0], Wood.uvs[i * 2 + 1]));
            StaticWoodUV1.Add(FVector2D(Wood.bark_maturation[i], static_cast<double>(Lid)));
            StaticWoodUV2.Add(FVector2D(RadiusM, SkyVis));
            StaticWoodColors.Add(LinearCol);
            StaticWoodTangents.Add(FProcMeshTangent(TanUE, bFlipBitangent));
        }
    }

    // TelperionCoords::PositionToUE has det(M) = -1, which already converts right-handed
    // CCW outward faces into Unreal's left-handed CW front faces (dot((B-A)x(C-A), N) < 0).
    // Preserve (A, B, C) directly without reversing winding.
    if (bWantStaticWood)
    {
        DirectWoodIndices.Reserve(static_cast<int32>(Wood.index_count));
        for (uint32 t = 0; t + 2 < Wood.index_count; t += 3)
        {
            const int32 A = OldToNew[Wood.indices[t + 0]];
            const int32 B = OldToNew[Wood.indices[t + 1]];
            const int32 C = OldToNew[Wood.indices[t + 2]];
            if (A >= 0 && B >= 0 && C >= 0)
            {
                DirectWoodIndices.Add(static_cast<uint32>(A));
                DirectWoodIndices.Add(static_cast<uint32>(B));
                DirectWoodIndices.Add(static_cast<uint32>(C));
            }
        }

        TArray<FDirectMeshLod> WoodLods;
        if (DirectWoodVerts.Num() > 0 && DirectWoodIndices.Num() >= 3)
        {
            FDirectMeshLod Lod0;
            Lod0.Vertices = DirectWoodVerts;
            Lod0.Indices = DirectWoodIndices;
            Lod0.ScreenSize = 100.0f;
            WoodLods.Add(MoveTemp(Lod0));

            if (bEnableMultiLodWood && !bFastGrowthStep && bHasWoodAttrs)
            {
                // When LOD0 carries rest-pose baked macro bark relief, build LOD1/LOD2 from the
                // un-subdivided coarse wood so mid/far LODs pay zero extra vertices.
                TArray<FStaticMeshBuildVertex> CoarseBaseVerts;
                TArray<float> CoarseBaseRadiiM;
                TArray<uint32> CoarseBaseIndices;
                const TArray<FStaticMeshBuildVertex>* LodSourceVerts = &DirectWoodVerts;
                const TArray<float>* LodSourceRadii = &DirectWoodRadiiM;
                const TArray<uint32>* LodSourceIndices = &DirectWoodIndices;

                TelperionWoodView CoarseWood{};
                TelperionWoodAttributesView CoarseAttrs{};
                if (telperion_mesh_wood_coarse(Mesh.Get(), &CoarseWood) == TELPERION_OK
                    && CoarseWood.vertex_count > 0u
                    && CoarseWood.index_count >= 3u
                    && telperion_mesh_wood_coarse_attributes(Mesh.Get(), &CoarseAttrs) == TELPERION_OK
                    && CoarseAttrs.vertex_count == CoarseWood.vertex_count
                    && CoarseAttrs.radii != nullptr
                    && CoarseAttrs.sky_visibility != nullptr)
                {
                    TArray<int32> CoarseOldToNew;
                    CoarseOldToNew.Init(-1, static_cast<int32>(CoarseWood.vertex_count));
                    CoarseBaseVerts.Reserve(static_cast<int32>(CoarseWood.vertex_count));
                    CoarseBaseRadiiM.Reserve(static_cast<int32>(CoarseWood.vertex_count));
                    for (uint32 i = 0; i < CoarseWood.vertex_count; ++i)
                    {
                        const uint32 Lid = CoarseWood.limb_ids[i];
                        if (bFilter && !IncludedLimbs.Contains(Lid))
                        {
                            continue;
                        }
                        const float PosT[3] = {
                            CoarseWood.positions[i * 3 + 0],
                            CoarseWood.positions[i * 3 + 1],
                            CoarseWood.positions[i * 3 + 2]
                        };
                        if (!PassesCutPartition(Lid, PosT))
                        {
                            continue;
                        }
                        CoarseOldToNew[i] = CoarseBaseVerts.Num();
                        const float NormT[3] = {
                            CoarseWood.normals[i * 3 + 0],
                            CoarseWood.normals[i * 3 + 1],
                            CoarseWood.normals[i * 3 + 2]
                        };
                        const float TanT[3] = {
                            CoarseWood.tangents[i * 4 + 0],
                            CoarseWood.tangents[i * 4 + 1],
                            CoarseWood.tangents[i * 4 + 2]
                        };
                        const FVector PosUE = TelperionCoords::PositionToUE(PosT);
                        const FVector NormUE = TelperionCoords::VectorToUE(NormT).GetSafeNormal();
                        const FVector TanUE = TelperionCoords::VectorToUE(TanT).GetSafeNormal();
                        const bool bFlipBitangent = CoarseWood.tangents[i * 4 + 3] > 0.0f;
                        const FLinearColor LinearCol(
                            CoarseWood.colors[i * 4 + 0],
                            CoarseWood.colors[i * 4 + 1],
                            CoarseWood.colors[i * 4 + 2],
                            CoarseWood.colors[i * 4 + 3]);
                        FStaticMeshBuildVertex V{};
                        V.Position = FVector3f(PosUE);
                        V.TangentX = FVector3f(TanUE);
                        V.TangentZ = FVector3f(NormUE);
                        V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX).GetSafeNormal() * (bFlipBitangent ? -1.0f : 1.0f);
                        V.Color = LinearCol.ToFColor(false);
                        V.UVs[0] = FVector2f(CoarseWood.uvs[i * 2 + 0], CoarseWood.uvs[i * 2 + 1]);
                        V.UVs[1] = FVector2f(CoarseWood.bark_maturation[i], static_cast<float>(Lid));
                        V.UVs[2] = FVector2f(CoarseAttrs.radii[i], CoarseAttrs.sky_visibility[i]);
                        V.UVs[3] = FVector2f(0.0f, 0.0f);
                        V.UVs[4] = FVector2f(0.0f, 0.0f);
                        V.UVs[5] = FVector2f(0.0f, 0.0f);
                        PackGrowth(V, CoarseGrowth, i);
                        CoarseBaseVerts.Add(V);
                        CoarseBaseRadiiM.Add(CoarseAttrs.radii[i]);
                    }
                    CoarseBaseIndices.Reserve(static_cast<int32>(CoarseWood.index_count));
                    for (uint32 t = 0; t + 2 < CoarseWood.index_count; t += 3)
                    {
                        const int32 A = CoarseOldToNew[CoarseWood.indices[t + 0]];
                        const int32 B = CoarseOldToNew[CoarseWood.indices[t + 1]];
                        const int32 C = CoarseOldToNew[CoarseWood.indices[t + 2]];
                        if (A >= 0 && B >= 0 && C >= 0)
                        {
                            CoarseBaseIndices.Add(static_cast<uint32>(A));
                            CoarseBaseIndices.Add(static_cast<uint32>(B));
                            CoarseBaseIndices.Add(static_cast<uint32>(C));
                        }
                    }
                    if (CoarseBaseVerts.Num() > 0 && CoarseBaseIndices.Num() >= 3)
                    {
                        LodSourceVerts = &CoarseBaseVerts;
                        LodSourceRadii = &CoarseBaseRadiiM;
                        LodSourceIndices = &CoarseBaseIndices;
                    }
                }

                const float LodRadiiM[2] = { 0.010f, 0.026f };
                const float LodScreens[2] = { 2.6f, 1.3f };
                int32 PrevTriIndices = DirectWoodIndices.Num();
                for (int32 LodStep = 0; LodStep < 2; ++LodStep)
                {
                    const float MinR = LodRadiiM[LodStep];
                    TArray<uint32> Filtered;
                    Filtered.Reserve(LodSourceIndices->Num());
                    for (int32 t = 0; t + 2 < LodSourceIndices->Num(); t += 3)
                    {
                        const uint32 I0 = (*LodSourceIndices)[t + 0];
                        const uint32 I1 = (*LodSourceIndices)[t + 1];
                        const uint32 I2 = (*LodSourceIndices)[t + 2];
                        const float MaxR = FMath::Max3((*LodSourceRadii)[I0], (*LodSourceRadii)[I1], (*LodSourceRadii)[I2]);
                        if (MaxR >= MinR)
                        {
                            Filtered.Add(I0);
                            Filtered.Add(I1);
                            Filtered.Add(I2);
                        }
                    }
                    if (Filtered.Num() >= 36 && Filtered.Num() < (PrevTriIndices * 85) / 100)
                    {
                        FDirectMeshLod CoarseLod;
                        if (CompactIndexedLod(*LodSourceVerts, Filtered, LodScreens[LodStep], CoarseLod))
                        {
                            PrevTriIndices = CoarseLod.Indices.Num();
                            WoodLods.Add(MoveTemp(CoarseLod));
                        }
                    }
                }
            }
        }

        GeneratedWoodMesh = BuildStaticMeshDirect(
            this,
            TEXT("TelperionWoodStaticMesh"),
            WoodLods,
            7,
            true,
            true,
            0.0f);
        WoodStaticMeshComponent->SetStaticMesh(GeneratedWoodMesh);
        WoodStaticMeshComponent->SetVisibility(true, false);
        if (WoodMesh)
        {
            WoodMesh->ClearAllMeshSections();
            WoodMesh->SetVisibility(false, false);
        }
        bStaticWoodActive = true;
    }
    else
    {
        StaticWoodIndices.Reserve(static_cast<int32>(Wood.index_count));
        for (uint32 t = 0; t + 2 < Wood.index_count; t += 3)
        {
            const int32 A = OldToNew[Wood.indices[t + 0]];
            const int32 B = OldToNew[Wood.indices[t + 1]];
            const int32 C = OldToNew[Wood.indices[t + 2]];
            if (A >= 0 && B >= 0 && C >= 0)
            {
                StaticWoodIndices.Add(A);
                StaticWoodIndices.Add(B);
                StaticWoodIndices.Add(C);
            }
        }

        WoodMesh->ClearAllMeshSections();
        WoodMesh->CreateMeshSection_LinearColor(
            0,
            StaticWoodPositions,
            StaticWoodIndices,
            StaticWoodNormals,
            StaticWoodUV0,
            StaticWoodUV1,
            StaticWoodUV2,
            TArray<FVector2D>(),
            StaticWoodColors,
            StaticWoodTangents,
            false /* collision handled by TreeColliders capsules */
        );
        WoodMesh->SetVisibility(true, false);
        if (WoodStaticMeshComponent)
        {
            WoodStaticMeshComponent->SetStaticMesh(nullptr);
            WoodStaticMeshComponent->SetVisibility(false, false);
        }
        GeneratedWoodMesh = nullptr;
        bStaticWoodActive = false;

        if (bUseCpuPoseFallback)
        {
            DeformedWoodPositions = MoveTemp(StaticWoodPositions);
            DeformedWoodNormals = MoveTemp(StaticWoodNormals);
            WoodUV0 = MoveTemp(StaticWoodUV0);
            WoodUV1 = MoveTemp(StaticWoodUV1);
            WoodUV2 = MoveTemp(StaticWoodUV2);
            WoodColors = MoveTemp(StaticWoodColors);
            WoodTangents = MoveTemp(StaticWoodTangents);
            WoodIndices = MoveTemp(StaticWoodIndices);
        }
    }

    BuildElementStaticMeshes(LeafElem, OrganElem);

    // Reserve the same reach at wood and foliage pivots so the two cannot
    // separate. A rigid rotation preserves this bound for every blade tip.
    auto Reach = [](const TelperionElementView& Element)
    {
        double MaxSq = 0;
        for (uint32 V = 0; V < Element.vertex_count; ++V)
        {
            MaxSq = FMath::Max(MaxSq, TelperionCoords::PositionToUE(Element.positions + 3 * V).SizeSquared());
        }
        return FMath::Sqrt(MaxSq);
    };
    const double LeafReach = Reach(LeafElem);
    const double FlowerReach = Reach(OrganElem);
    BladeReachCm = 0;

    RestLeaves.Reset();
    RestFlowers.Reset();
    ScratchLeafTransforms.Reset();
    ScratchFlowerTransforms.Reset();

    TArray<FTransform> LeafTransforms;
    TArray<FTransform> FlowerTransforms;
    TArray<float> LeafCustomData;
    TArray<float> FlowerCustomData;
    LeafTransforms.Reserve(static_cast<int32>(Foliage.leaf_count));
    LeafCustomData.Reserve(static_cast<int32>(Foliage.leaf_count) * 10);
    FlowerTransforms.Reserve(static_cast<int32>(Foliage.organ_count));
    FlowerCustomData.Reserve(static_cast<int32>(Foliage.organ_count) * 6);

    const float* OrganOpeningDraws = nullptr;
    uint32 OrganOpeningCount = 0u;
    telperion_mesh_organ_opening_draws(Mesh.Get(), &OrganOpeningDraws, &OrganOpeningCount);
    uint32 OrganIdx = 0u;

    for (uint32 i = 0; i < Foliage.total_count; ++i)
    {
        const TelperionFoliageInstance& Inst = Foliage.instances[i];
        const bool bIsFlower = (Inst.organ_flag & TELPERION_ORGAN_FLOWER) != 0;
        const float FlowerOpeningDraw = (bIsFlower && OrganOpeningDraws && OrganIdx < OrganOpeningCount)
            ? OrganOpeningDraws[OrganIdx]
            : -2.0f;
        if (bIsFlower)
        {
            ++OrganIdx;
        }
        if (bFilter && !IncludedLimbs.Contains(Inst.limb_id))
        {
            continue;
        }
        const float PivotT[3] = { Inst.transform[12], Inst.transform[13], Inst.transform[14] };
        if (!PassesCutPartition(Inst.limb_id, PivotT))
        {
            continue;
        }
        const FTransform RestUETransform = TelperionCoords::MatrixToUETransform(Inst.transform);
        const FVector RestPivotUE = RestUETransform.GetLocation();
        BladeReachCm = FMath::Max(BladeReachCm, static_cast<float>(
            (bIsFlower ? FlowerReach : LeafReach) * RestUETransform.GetMaximumAxisScale()));
        const float InstSkyVis = bHasFoliageAttrs ? FoliageAttrs.sky_visibility[i] : 1.0f;


        if (bIsFlower)
        {
            FlowerTransforms.Add(RestUETransform);
            FlowerCustomData.Add(static_cast<float>(Inst.limb_id));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.X));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.Y));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.Z));
            FlowerCustomData.Add(InstSkyVis);
            // Canonical floret opening draw in [0, 1) (or -1.0 rachis, -2.0 legacy pre-scaled).
            FlowerCustomData.Add(FlowerOpeningDraw);
            if (bUseCpuPoseFallback)
            {
                FRestFoliageItem Item;
                Item.Pivot[0] = PivotT[0];
                Item.Pivot[1] = PivotT[1];
                Item.Pivot[2] = PivotT[2];
                Item.RestUETransform = RestUETransform;
                Item.LimbId = Inst.limb_id;
                Item.SeasonRandomOrOpening = FlowerOpeningDraw;
                Item.bIsFlower = true;
                RestFlowers.Add(Item);
            }
        }
        else
        {
            LeafTransforms.Add(RestUETransform);
            const FTelperionGrowthTransition::FLeaf Leaf{RestUETransform, Inst.limb_id,
                InstSkyVis, FTelperionGrowthTransition::AxisOf(Inst)};
            if (Transition) Transition->Match(LeafCustomData, i, Leaf);
            else FTelperionGrowthTransition::Pack(LeafCustomData, Leaf, 0.f, FVector::ZeroVector);
            if (bUseCpuPoseFallback)
            {
                FRestFoliageItem Item;
                Item.Pivot[0] = PivotT[0];
                Item.Pivot[1] = PivotT[1];
                Item.Pivot[2] = PivotT[2];
                Item.RestUETransform = RestUETransform;
                Item.LimbId = Inst.limb_id;
                const uint32 LeafIdx = static_cast<uint32>(RestLeaves.Num());
                const uint32 Hash = (LeafIdx ^ static_cast<uint32>(Seed * 747796405u + 2891336453u)) * 277803737u;
                Item.SeasonRandomOrOpening = static_cast<float>((Hash >> 8) & 0x00FFFFFFu) / 16777215.0f;
                Item.bIsFlower = false;
                RestLeaves.Add(Item);
            }
        }
    }

    const int32 CurrentLeafCount = LeafTransforms.Num();
    if (Transition)
    {
        Transition->Shed(LeafTransforms, LeafCustomData, telperion_wind_limb_count(Solver.Get()));
    }

    if (LeafInstances)
    {
        LeafInstances->ClearInstances();
        LeafInstances->SetNumCustomDataFloats(10);
        // Zero asks UE for a random seed. Keep rebuilds of a tree reproducible.
        LeafInstances->InstancingRandomSeed = Seed == 0 ? 1 : Seed;
        if (LeafTransforms.Num() > 0)
        {
            LeafInstances->AddInstances(LeafTransforms, false, false);
            LeafInstances->SetCustomData(0, LeafTransforms.Num() - 1, LeafCustomData, true);
        }

        // Under Hardware Ray Tracing, merge the coarsest foliage LOD across all leaf instances into
        // one static BLAS per tree (1 TLAS instance per tree instead of 10k-30k per-leaf TLAS instances).
        // The proxy is hidden from main/capture raster passes (LeafInstances renders live WPO in raster)
        // and retained in HWRT via bCastHiddenShadow + bAffectIndirectLightingWhileHidden.
        const bool bBuildMergedRt =
            IsRayTracingEnabled()
            && bUseMergedFoliageRayTracingProxy
            && !bFastGrowthStep
            && !bUseCpuPoseFallback
            && CurrentLeafCount > 64
            && LeafInstances->GetStaticMesh() != nullptr;
        if (bBuildMergedRt)
        {
            const FStaticMeshRenderData* LeafRD = LeafInstances->GetStaticMesh()->GetRenderData();
            if (LeafRD && LeafRD->LODResources.Num() > 0)
            {
                const int32 CoarseLodIdx = LeafRD->LODResources.Num() - 1;
                const FStaticMeshLODResources& CoarseRes = LeafRD->LODResources[CoarseLodIdx];
                const uint32 ElemVCount = CoarseRes.GetNumVertices();
                const FIndexArrayView ElemIdx = CoarseRes.IndexBuffer.GetArrayView();
                const int32 ElemICount = ElemIdx.Num();
                const int32 InstCount = CurrentLeafCount;
                if (ElemVCount > 0u && ElemICount >= 3)
                {
                    TArray<FVector3f> ElemPos;
                    TArray<FVector3f> ElemTanZ;
                    TArray<FVector2f> ElemUV0;
                    ElemPos.SetNumUninitialized(static_cast<int32>(ElemVCount));
                    ElemTanZ.SetNumUninitialized(static_cast<int32>(ElemVCount));
                    ElemUV0.SetNumUninitialized(static_cast<int32>(ElemVCount));
                    FVector3f ElemCenter = FVector3f::ZeroVector;
                    bool bHasLeafUv = false;
                    for (uint32 v = 0u; v < ElemVCount; ++v)
                    {
                        ElemPos[v] = CoarseRes.VertexBuffers.PositionVertexBuffer.VertexPosition(v);
                        ElemCenter += ElemPos[v];
                        ElemTanZ[v] = CoarseRes.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(v);
                        ElemUV0[v] = CoarseRes.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(v, 0);
                        if (FMath::Abs(ElemUV0[v].X) > 1e-4f || FMath::Abs(ElemUV0[v].Y) > 1e-4f)
                        {
                            bHasLeafUv = true;
                        }
                    }
                    ElemCenter /= static_cast<float>(ElemVCount);

                    // Size opaque HWRT proxy cards by sqrt(LeafAlphaCoverage * InstStride) around the
                    // element centroid so RT shadows and Lumen GI conserve exact canopy opacity while
                    // running 100% in fixed-function RT-core silicon (VK_GEOMETRY_OPAQUE_BIT_KHR, zero AnyHit).
                    const int32 RawTris = InstCount * (ElemICount / 3);
                    const int32 InstStride = (RawTris > 10000)
                        ? FMath::Clamp((RawTris + 8000 - 1) / 8000, 1, 8)
                        : 1;
                    const float EffectiveCoverage = bHasLeafUv
                        ? FMath::Clamp(CachedLeafAlphaCoverage, 0.25f, 1.0f)
                        : 1.0f;
                    const float AreaScale = FMath::Sqrt(EffectiveCoverage * static_cast<float>(InstStride));
                    if (!FMath::IsNearlyEqual(AreaScale, 1.0f, 1e-3f))
                    {
                        for (uint32 v = 0u; v < ElemVCount; ++v)
                        {
                            ElemPos[v] = ElemCenter + (ElemPos[v] - ElemCenter) * AreaScale;
                        }
                    }
                    const int32 KeptCount = (InstCount + InstStride - 1) / InstStride;

                    FDirectMeshLod MergedLod;
                    MergedLod.ScreenSize = 1.0f;
                    MergedLod.Vertices.SetNumUninitialized(KeptCount * static_cast<int32>(ElemVCount));
                    MergedLod.Indices.SetNumUninitialized(KeptCount * ElemICount);
                    int32 OutInst = 0;
                    for (int32 inst = 0; inst < InstCount; inst += InstStride, ++OutInst)
                    {
                        const FMatrix44f M(LeafTransforms[inst].ToMatrixWithScale());
                        const uint32 VBase = static_cast<uint32>(OutInst) * ElemVCount;
                        for (uint32 v = 0u; v < ElemVCount; ++v)
                        {
                            FStaticMeshBuildVertex& Dst = MergedLod.Vertices[static_cast<int32>(VBase + v)];
                            Dst.Position = M.TransformPosition(ElemPos[v]);
                            const FVector3f N = M.TransformVector(ElemTanZ[v]).GetSafeNormal();
                            Dst.TangentZ = N.IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : N;
                            const FVector3f RefAxis = FMath::Abs(Dst.TangentZ.Z) < 0.9f ? FVector3f(0.0f, 0.0f, 1.0f) : FVector3f(1.0f, 0.0f, 0.0f);
                            Dst.TangentX = FVector3f::CrossProduct(RefAxis, Dst.TangentZ).GetSafeNormal();
                            Dst.TangentY = FVector3f::CrossProduct(Dst.TangentZ, Dst.TangentX).GetSafeNormal();
                            Dst.Color = FColor::White;
                            Dst.UVs[0] = ElemUV0[v];
                        }
                        const int32 IBase = OutInst * ElemICount;
                        for (int32 idx = 0; idx < ElemICount; ++idx)
                        {
                            MergedLod.Indices[IBase + idx] = VBase + ElemIdx[idx];
                        }
                    }

                    TArray<FDirectMeshLod> ProxyLods;
                    ProxyLods.Add(MoveTemp(MergedLod));
                    GeneratedLeafRtProxyMesh = BuildStaticMeshDirect(
                        this,
                        TEXT("TelperionLeafRtProxy"),
                        ProxyLods,
                        1,
                        false,
                        true,
                        0.0f,
                        0,
                        true);
                    if (GeneratedLeafRtProxyMesh)
                    {
                        if (!FoliageRtProxyComponent && GetOwner())
                        {
                            FoliageRtProxyComponent = NewObject<UStaticMeshComponent>(GetOwner(), TEXT("TelperionLeafRtProxyComp"));
                            FoliageRtProxyComponent->SetupAttachment(this);
                            FoliageRtProxyComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision);
                            FoliageRtProxyComponent->SetHiddenInGame(true);
                            FoliageRtProxyComponent->bHiddenInSceneCapture = true;
                            FoliageRtProxyComponent->bCastHiddenShadow = true;
                            FoliageRtProxyComponent->bAffectIndirectLightingWhileHidden = true;
                            FoliageRtProxyComponent->bAffectDistanceFieldLighting = false;
                            FoliageRtProxyComponent->bVisibleInRayTracing = true;
                            FoliageRtProxyComponent->CastShadow = true;
                            FoliageRtProxyComponent->bCastDynamicShadow = true;
                            FoliageRtProxyComponent->bCastStaticShadow = false;
                            FoliageRtProxyComponent->bEvaluateWorldPositionOffset = false;
                            FoliageRtProxyComponent->bEvaluateWorldPositionOffsetInRayTracing = false;
                            FoliageRtProxyComponent->RegisterComponent();
                        }
                        if (FoliageRtProxyComponent)
                        {
                            FoliageRtProxyComponent->SetStaticMesh(GeneratedLeafRtProxyMesh);
                            FoliageRtProxyComponent->SetVisibility(true, false);
                            FoliageRtProxyComponent->MarkRenderStateDirty();
                        }
                    }
                }
            }
        }
        else if (FoliageRtProxyComponent)
        {
            FoliageRtProxyComponent->SetStaticMesh(nullptr);
            FoliageRtProxyComponent->SetVisibility(false, false);
            GeneratedLeafRtProxyMesh = nullptr;
        }
    }
    if (FoliageRtProxyComponent && GeneratedLeafRtProxyMesh)
    {
        const bool bShowRtProxy = !bHasCachedSeasonState
            ? true
            : (CachedSeasonState.leaf_keep > 0.05f && CachedSeasonState.leaf_scale > 0.05f);
        if (FoliageRtProxyComponent->IsVisible() != bShowRtProxy)
        {
            FoliageRtProxyComponent->SetVisibility(bShowRtProxy, false);
        }
    }
    if (FlowerInstances)
    {
        FlowerInstances->ClearInstances();
        FlowerInstances->SetNumCustomDataFloats(6);
        FlowerInstances->InstancingRandomSeed = Seed == 0 ? 1 : Seed;
        if (FlowerTransforms.Num() > 0)
        {
            FlowerInstances->AddInstances(FlowerTransforms, false, false);
            FlowerInstances->SetCustomData(0, FlowerTransforms.Num() - 1, FlowerCustomData, true);
        }
    }

    bCpuFallbackActive = bUseCpuPoseFallback;
    ContactTickCounter = 0u;
    bActorContactsCleared = false;
    bTerrainPlanesCleared = false;
    bMaterialParamsDirty = true;
    LastUploadedTwigSlotCount = -1;
    LastLiveCount = -1;
    bStaticTwigRowsUploaded = false;

    if (!bFastGrowthStep)
    {
        RebuildLimbCapsules(Colliders);
    }

    if (Solver.IsValid())
    {
        const TelperionLimbPose* Poses = nullptr;
        uint32 PoseCount = 0u;
        if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
        {
            UpdateLimbPoseTexture(Poses, PoseCount);
            if (bUseCpuPoseFallback)
            {
                ApplyLimbPosesCpuFallback(Poses, PoseCount);
            }
        }
    }
    ApplyWpoDistanceSettings();
    RefreshMaterialInstances();
    BindLimbPoseParameters();
    ApplySeasonalMaterialState();
}

void UTelperionTreeComponent::BuildElementStaticMeshes(
    const TelperionElementView& LeafView,
    const TelperionElementView& OrganView
)
{
    if (LeafInstances)
    {
        UStaticMesh* LeafMesh = LeafStaticMeshOverride.Get();
        if (!LeafMesh)
        {
            TelperionElementLodView LeafLods{};
            const TelperionElementLodView* LeafLodsPtr =
                (telperion_mesh_leaf_element_lods(Mesh.Get(), &LeafLods) == TELPERION_OK && LeafLods.level_count > 0u)
                ? &LeafLods
                : nullptr;
            const float* LeafFrames = telperion_mesh_leaf_frames(Mesh.Get());
            const float* LeafPivots = telperion_mesh_leaf_pivots(Mesh.Get());
            const uint64 Key = ComputeElementCacheKey(
                LeafView, LeafLodsPtr, CachedUnifiedMaterial.leaf_param_hash,
                LeafFrames != nullptr, LeafPivots != nullptr, FoliageLodPixelError);
            if (GeneratedLeafMesh && CachedLeafElementKey == Key)
            {
                LeafMesh = GeneratedLeafMesh.Get();
            }
            else
            {
                LeafMesh = CreateRuntimeStaticMesh(
                    LeafView,
                    TEXT("TelperionLeafElement"),
                    LeafFrames,
                    LeafPivots,
                    LeafLodsPtr);
                GeneratedLeafMesh = LeafMesh;
                CachedLeafElementKey = LeafMesh ? Key : 0u;
            }
        }
        else
        {
            GeneratedLeafMesh = LeafMesh;
        }
        if (LeafInstances->GetStaticMesh() != LeafMesh)
        {
            LeafInstances->SetStaticMesh(LeafMesh);
        }
        LeafInstances->CastShadow = true;
        LeafInstances->bCastDynamicShadow = true;
        LeafInstances->bCastStaticShadow = true;
        LeafInstances->bAffectDistanceFieldLighting = false;
        LeafInstances->SetCastShadow(true);
        LeafInstances->MarkRenderStateDirty();
    }
    if (FlowerInstances && OrganView.vertex_count > 0)
    {
        UStaticMesh* OrganMesh = FlowerStaticMeshOverride.Get();
        if (!OrganMesh)
        {
            TelperionElementLodView OrganLods{};
            const TelperionElementLodView* OrganLodsPtr =
                (telperion_mesh_organ_element_lods(Mesh.Get(), &OrganLods) == TELPERION_OK && OrganLods.level_count > 0u)
                ? &OrganLods
                : nullptr;
            const uint64 Key = ComputeElementCacheKey(
                OrganView, OrganLodsPtr, CachedUnifiedMaterial.leaf_param_hash ^ 0x466c6f77ULL,
                false, false, FoliageLodPixelError);
            if (GeneratedFlowerMesh && CachedFlowerElementKey == Key)
            {
                OrganMesh = GeneratedFlowerMesh.Get();
            }
            else
            {
                OrganMesh = CreateRuntimeStaticMesh(
                    OrganView,
                    TEXT("TelperionFlowerElement"),
                    nullptr,
                    nullptr,
                    OrganLodsPtr);
                GeneratedFlowerMesh = OrganMesh;
                CachedFlowerElementKey = OrganMesh ? Key : 0u;
            }
        }
        else
        {
            GeneratedFlowerMesh = OrganMesh;
        }
        if (FlowerInstances->GetStaticMesh() != OrganMesh)
        {
            FlowerInstances->SetStaticMesh(OrganMesh);
        }
        FlowerInstances->CastShadow = true;
        FlowerInstances->bCastDynamicShadow = true;
        FlowerInstances->bCastStaticShadow = true;
        FlowerInstances->bAffectDistanceFieldLighting = false;
        FlowerInstances->SetCastShadow(true);
        FlowerInstances->MarkRenderStateDirty();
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

UStaticMesh* UTelperionTreeComponent::CreateRuntimeStaticMesh(
    const TelperionElementView& View,
    const FName& MeshName,
    const float* Frames,
    const float* Pivots,
    const TelperionElementLodView* LodView
)
{
    if (View.vertex_count == 0 || View.index_count < 3)
    {
        return nullptr;
    }

    const int32 VCount = static_cast<int32>(View.vertex_count);
    TArray<FVector3f> PosUE;
    TArray<FVector3f> NormUE;
    TArray<FVector2f> UVUE;
    PosUE.SetNumUninitialized(VCount);
    NormUE.SetNumUninitialized(VCount);
    UVUE.SetNumUninitialized(VCount);

    FBox ElementBounds(ForceInit);
    for (int32 i = 0; i < VCount; ++i)
    {
        PosUE[i] = FVector3f(TelperionCoords::PositionToUE(&View.positions[i * 3]));
        ElementBounds += FVector(PosUE[i]);
        const FVector N = TelperionCoords::VectorToUE(&View.normals[i * 3]).GetSafeNormal();
        NormUE[i] = N.IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : FVector3f(N);
        UVUE[i] = FVector2f(View.uvs[i * 2 + 0], View.uvs[i * 2 + 1]);
        // A rigid shoot sheath has axial UVs but no sheet frame.
        if (Frames && BladeVariation[0] > 0 && UVUE[i].X > 0 &&
            Frames[4 * i] == 0 && Frames[4 * i + 1] == 0 && Frames[4 * i + 2] == 0 && Frames[4 * i + 3] == 1)
        {
            UVUE[i] = FVector2f::ZeroVector;
        }
    }

    const float ElementRadiusM = FMath::Max(
        static_cast<float>(ElementBounds.GetExtent().Size()) * TelperionCoords::CmToMeters,
        0.02f);
    const int32 NumUVChannels = Frames ? (Pivots ? 5 : 3) : 1;

    auto BuildLodFromIndices = [&](const uint32* SrcIndices, uint32 SrcIndexCount, float ScreenSize, FDirectMeshLod& OutLod) -> bool
    {
        if (!SrcIndices || SrcIndexCount < 3u)
        {
            return false;
        }
        TArray<int32> Remap;
        Remap.Init(-1, VCount);
        TArray<int32> CompactOrigIdx;
        OutLod.Indices.Reset();
        OutLod.Indices.Reserve(static_cast<int32>(SrcIndexCount));

        for (uint32 t = 0u; t + 2u < SrcIndexCount; t += 3u)
        {
            const uint32 Tri[3] = { SrcIndices[t + 0u], SrcIndices[t + 1u], SrcIndices[t + 2u] };
            if (Tri[0] >= View.vertex_count || Tri[1] >= View.vertex_count || Tri[2] >= View.vertex_count)
            {
                continue;
            }
            for (int32 c = 0; c < 3; ++c)
            {
                const int32 Orig = static_cast<int32>(Tri[c]);
                int32 NewIdx = Remap[Orig];
                if (NewIdx < 0)
                {
                    NewIdx = CompactOrigIdx.Num();
                    Remap[Orig] = NewIdx;
                    CompactOrigIdx.Add(Orig);
                }
                OutLod.Indices.Add(static_cast<uint32>(NewIdx));
            }
        }
        const int32 CompactCount = CompactOrigIdx.Num();
        if (CompactCount == 0 || OutLod.Indices.Num() < 3)
        {
            return false;
        }

        TArray<FVector3f> Tan1;
        TArray<FVector3f> Tan2;
        Tan1.Init(FVector3f::ZeroVector, CompactCount);
        Tan2.Init(FVector3f::ZeroVector, CompactCount);

        for (int32 t = 0; t + 2 < OutLod.Indices.Num(); t += 3)
        {
            const uint32 I0 = OutLod.Indices[t + 0];
            const uint32 I1 = OutLod.Indices[t + 1];
            const uint32 I2 = OutLod.Indices[t + 2];
            const int32 O0 = CompactOrigIdx[I0];
            const int32 O1 = CompactOrigIdx[I1];
            const int32 O2 = CompactOrigIdx[I2];
            const FVector3f E1 = PosUE[O1] - PosUE[O0];
            const FVector3f E2 = PosUE[O2] - PosUE[O0];
            const float Du1 = UVUE[O1].X - UVUE[O0].X;
            const float Dv1 = UVUE[O1].Y - UVUE[O0].Y;
            const float Du2 = UVUE[O2].X - UVUE[O0].X;
            const float Dv2 = UVUE[O2].Y - UVUE[O0].Y;
            const float Denom = Du1 * Dv2 - Du2 * Dv1;
            if (FMath::Abs(Denom) < 1e-8f)
            {
                continue;
            }
            const float InvDet = 1.0f / Denom;
            const FVector3f SDir = (E1 * Dv2 - E2 * Dv1) * InvDet;
            const FVector3f TDir = (E2 * Du1 - E1 * Du2) * InvDet;
            Tan1[I0] += SDir;
            Tan1[I1] += SDir;
            Tan1[I2] += SDir;
            Tan2[I0] += TDir;
            Tan2[I1] += TDir;
            Tan2[I2] += TDir;
        }

        OutLod.Vertices.SetNumZeroed(CompactCount);
        for (int32 ci = 0; ci < CompactCount; ++ci)
        {
            const int32 Orig = CompactOrigIdx[ci];
            const FVector3f N = NormUE[Orig];
            FVector3f T = Tan1[ci] - N * FVector3f::DotProduct(N, Tan1[ci]);
            if (!T.Normalize(1e-6f))
            {
                const FVector3f FallbackAxis = FMath::Abs(N.Z) < 0.9f
                    ? FVector3f(0.0f, 0.0f, 1.0f)
                    : FVector3f(1.0f, 0.0f, 0.0f);
                T = FVector3f::CrossProduct(FallbackAxis, N).GetSafeNormal();
            }
            const FVector3f CrossNT = FVector3f::CrossProduct(N, T);
            const float Sign = FVector3f::DotProduct(CrossNT, Tan2[ci]) < 0.0f ? -1.0f : 1.0f;

            FStaticMeshBuildVertex& V = OutLod.Vertices[ci];
            V.Position = PosUE[Orig];
            V.TangentX = T;
            V.TangentY = CrossNT.GetSafeNormal() * Sign;
            V.TangentZ = N;
            V.Color = FColor::White;
            V.UVs[0] = UVUE[Orig];
            if (Frames)
            {
                const float* F = Frames + 4 * Orig;
                V.UVs[1] = FVector2f(F[0], F[1]);
                V.UVs[2] = FVector2f(F[2], F[3]);
                if (Pivots)
                {
                    const float* P = Pivots + 4 * Orig;
                    V.UVs[3] = FVector2f(P[0], P[1]);
                    V.UVs[4] = FVector2f(P[2], P[3]);
                }
            }
        }
        OutLod.ScreenSize = ScreenSize;
        return true;
    };

    TArray<FDirectMeshLod> Lods;
    float LastCoreDevM = 0.008f;
    // InstancedStaticMeshSceneProxy computes per-instance LOD cut distances using the element mesh's
    // own RenderData->Bounds.SphereRadius (ElementRadiusM, InstancedStaticMesh.cpp:972).
    // ScreenSize = 2 * ElementRadiusM * PixelBudget / (540 * DevM) maps DevM directly to PixelBudget
    // pixels at 1080p so close hero leaves, conifer needles, and 5-petal flowers render at LOD0/LOD1
    // while mid/distant grove trees step down smoothly.
    const float PixelBudget = Frames
        ? FMath::Clamp(FoliageLodPixelError, 0.25f, 8.0f)
        : FMath::Min(FMath::Clamp(FoliageLodPixelError, 0.25f, 8.0f), 1.25f);
    if (LodView && LodView->level_count > 0u && LodView->levels && LodView->indices)
    {
        const int32 MaxLevels = FMath::Min<int32>(static_cast<int32>(LodView->level_count), MAX_STATIC_MESH_LODS);
        float PrevScreenSize = 100.0f;
        for (int32 l = 0; l < MaxLevels; ++l)
        {
            const TelperionElementLod& Lvl = LodView->levels[l];
            if (Lvl.index_count < 3u || Lvl.index_offset + Lvl.index_count > LodView->total_index_count)
            {
                continue;
            }
            // Skip degenerate far-placeholder levels whose deviation exceeds the element's own diameter.
            if (Lods.Num() > 0 && (!FMath::IsFinite(Lvl.deviation_m) || Lvl.deviation_m > ElementRadiusM * 2.5f))
            {
                continue;
            }
            float ScreenSize = 100.0f;
            if (Lods.Num() > 0)
            {
                const float DevM = FMath::Max(Lvl.deviation_m, 1e-4f);
                LastCoreDevM = DevM;
                const float RawSS = (2.0f * PixelBudget / 540.0f) * (ElementRadiusM / DevM);
                ScreenSize = FMath::Clamp(RawSS, 0.005f, FMath::Min(PrevScreenSize * 0.85f, 2.0f));
            }
            FDirectMeshLod BuiltLod;
            if (BuildLodFromIndices(LodView->indices + Lvl.index_offset, Lvl.index_count, ScreenSize, BuiltLod))
            {
                if (Lods.Num() > 0)
                {
                    PrevScreenSize = BuiltLod.ScreenSize;
                }
                Lods.Add(MoveTemp(BuiltLod));
            }
        }
    }
    if (Lods.Num() == 0)
    {
        FDirectMeshLod Lod0;
        if (BuildLodFromIndices(View.indices, View.index_count, 100.0f, Lod0))
        {
            Lods.Add(MoveTemp(Lod0));
        }
    }

    // Append an automatic species-independent per-blade 2-tri quad far LOD ONLY for SDF-masked
    // broadleaf sprigs (LeafAtlasB alpha coverage < 0.92) whose coarsest core LOD still exceeds 8 triangles.
    // Geometric-outline leaves (coverage >= 0.92, e.g. unmasked pointed blades) carry their silhouette in
    // mesh vertices rather than LeafAtlasB SDF, so they use core Element::levels directly without quads.
    if (Frames && CachedLeafAlphaCoverage < 0.92f && Lods.Num() > 0 && Lods.Num() < MAX_STATIC_MESH_LODS && (Lods.Last().Indices.Num() / 3) > 8)
    {
        const FDirectMeshLod& BaseLod = Lods.Last();
        const int32 BaseVCount = BaseLod.Vertices.Num();
        const int32 BaseTriCount = BaseLod.Indices.Num() / 3;
        TArray<int32> Parent;
        Parent.SetNumUninitialized(BaseVCount);
        for (int32 i = 0; i < BaseVCount; ++i)
        {
            Parent[i] = i;
        }
        auto FindRoot = [&Parent](int32 X) -> int32
        {
            while (Parent[X] != X)
            {
                Parent[X] = Parent[Parent[X]];
                X = Parent[X];
            }
            return X;
        };
        auto UnionVerts = [&Parent, &FindRoot](int32 A, int32 B)
        {
            const int32 RA = FindRoot(A);
            const int32 RB = FindRoot(B);
            if (RA != RB)
            {
                Parent[RB] = RA;
            }
        };
        for (int32 t = 0; t < BaseTriCount; ++t)
        {
            const int32 I0 = static_cast<int32>(BaseLod.Indices[t * 3 + 0]);
            const int32 I1 = static_cast<int32>(BaseLod.Indices[t * 3 + 1]);
            const int32 I2 = static_cast<int32>(BaseLod.Indices[t * 3 + 2]);
            UnionVerts(I0, I1);
            UnionVerts(I1, I2);
        }

        struct FBladeComp
        {
            TArray<int32> Verts;
            int32 TriCount = 0;
        };
        TMap<int32, FBladeComp> Comps;
        for (int32 i = 0; i < BaseVCount; ++i)
        {
            Comps.FindOrAdd(FindRoot(i)).Verts.Add(i);
        }
        for (int32 t = 0; t < BaseTriCount; ++t)
        {
            const int32 Root = FindRoot(static_cast<int32>(BaseLod.Indices[t * 3 + 0]));
            if (FBladeComp* C = Comps.Find(Root))
            {
                C->TriCount += 1;
            }
        }

        FDirectMeshLod QuadLod;
        const float QuadDevM = FMath::Max(LastCoreDevM * 1.75f, 0.015f);
        const float QuadRawSS = (2.0f * PixelBudget / 540.0f) * (ElementRadiusM / QuadDevM);
        QuadLod.ScreenSize = FMath::Clamp(QuadRawSS, 0.005f, FMath::Min(BaseLod.ScreenSize * 0.80f, 0.20f));
        for (const TPair<int32, FBladeComp>& Pair : Comps)
        {
            const FBladeComp& C = Pair.Value;
            if (C.TriCount < 3 || C.Verts.Num() < 4)
            {
                continue;
            }
            double MinU = 1e9, MaxU = -1e9, MinV = 1e9, MaxV = -1e9;
            FVector AvgN = FVector::ZeroVector;
            int32 RepIdx = -1;
            double S00 = 0.0, S01 = 0.0, S02 = 0.0, S11 = 0.0, S12 = 0.0, S22 = 0.0;
            FVector B0 = FVector::ZeroVector, B1 = FVector::ZeroVector, B2 = FVector::ZeroVector;
            for (int32 vi : C.Verts)
            {
                const FStaticMeshBuildVertex& V = BaseLod.Vertices[vi];
                const double u = static_cast<double>(V.UVs[0].X);
                const double v = static_cast<double>(V.UVs[0].Y);
                MinU = FMath::Min(MinU, u);
                MaxU = FMath::Max(MaxU, u);
                MinV = FMath::Min(MinV, v);
                MaxV = FMath::Max(MaxV, v);
                AvgN += FVector(V.TangentZ);
                if (RepIdx < 0 || (V.UVs[0].X > 0.0f && BaseLod.Vertices[RepIdx].UVs[0].X <= 0.0f))
                {
                    RepIdx = vi;
                }
                const FVector P(V.Position);
                S00 += 1.0;
                S01 += u;
                S02 += v;
                S11 += u * u;
                S12 += u * v;
                S22 += v * v;
                B0 += P;
                B1 += P * u;
                B2 += P * v;
            }
            if ((MaxU - MinU) <= 0.3 || (MaxV - MinV) <= 0.3 || RepIdx < 0)
            {
                continue;
            }
            const double C00 = S11 * S22 - S12 * S12;
            const double C01 = S02 * S12 - S01 * S22;
            const double C02 = S01 * S12 - S02 * S11;
            const double C11 = S00 * S22 - S02 * S02;
            const double C12 = S01 * S02 - S00 * S12;
            const double C22 = S00 * S11 - S01 * S01;
            const double Det = S00 * C00 + S01 * C01 + S02 * C02;
            if (FMath::Abs(Det) < 1e-9)
            {
                continue;
            }
            const double InvDet = 1.0 / Det;
            const FVector P0 = (B0 * C00 + B1 * C01 + B2 * C02) * InvDet;
            const FVector Au = (B0 * C01 + B1 * C11 + B2 * C12) * InvDet;
            const FVector Av = (B0 * C02 + B1 * C12 + B2 * C22) * InvDet;
            if (Au.SquaredLength() < 1e-6 || Av.SquaredLength() < 1e-6)
            {
                continue;
            }

            FVector QuadN = FVector::CrossProduct(Au, Av).GetSafeNormal();
            const bool bFlip = FVector::DotProduct(QuadN, AvgN) < 0.0;
            if (bFlip)
            {
                QuadN = -QuadN;
            }
            const FVector3f N3 = QuadN.IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : FVector3f(QuadN);
            FVector3f T3 = FVector3f(Au).GetSafeNormal();
            if (T3.IsNearlyZero())
            {
                T3 = FVector3f(1.0f, 0.0f, 0.0f);
            }
            const FVector3f B3 = FVector3f::CrossProduct(N3, T3).GetSafeNormal();
            const FStaticMeshBuildVertex& RepV = BaseLod.Vertices[RepIdx];

            const double CornerUV[4][2] = {
                { MinU, MinV },
                { MaxU, MinV },
                { MaxU, MaxV },
                { MinU, MaxV },
            };
            const uint32 BaseOut = static_cast<uint32>(QuadLod.Vertices.Num());
            for (int32 c = 0; c < 4; ++c)
            {
                FStaticMeshBuildVertex QV{};
                QV.Position = FVector3f(P0 + Au * CornerUV[c][0] + Av * CornerUV[c][1]);
                QV.TangentX = T3;
                QV.TangentY = B3;
                QV.TangentZ = N3;
                QV.Color = FColor::White;
                QV.UVs[0] = FVector2f(static_cast<float>(CornerUV[c][0]), static_cast<float>(CornerUV[c][1]));
                for (int32 ch = 1; ch < NumUVChannels; ++ch)
                {
                    QV.UVs[ch] = RepV.UVs[ch];
                }
                QuadLod.Vertices.Add(QV);
            }
            if (!bFlip)
            {
                QuadLod.Indices.Add(BaseOut + 0u);
                QuadLod.Indices.Add(BaseOut + 1u);
                QuadLod.Indices.Add(BaseOut + 2u);
                QuadLod.Indices.Add(BaseOut + 0u);
                QuadLod.Indices.Add(BaseOut + 2u);
                QuadLod.Indices.Add(BaseOut + 3u);
            }
            else
            {
                QuadLod.Indices.Add(BaseOut + 0u);
                QuadLod.Indices.Add(BaseOut + 2u);
                QuadLod.Indices.Add(BaseOut + 1u);
                QuadLod.Indices.Add(BaseOut + 0u);
                QuadLod.Indices.Add(BaseOut + 3u);
                QuadLod.Indices.Add(BaseOut + 2u);
            }
        }
        if (QuadLod.Indices.Num() >= 6 && QuadLod.Indices.Num() * 2 <= BaseLod.Indices.Num())
        {
            const int32 QuadCount = QuadLod.Vertices.Num() / 4;
            Lods.Add(MoveTemp(QuadLod));

            // For multi-blade broadleaf sprigs (> 4 blade quads, e.g. 8-blade sprigs),
            // add an automatic area-preserving far LOD keeping half the blade quads scaled
            // by sqrt(2) around each blade center so canopy density stays conserved at 2x
            // lower vertex/RT cost beyond ~16 m.
            if (QuadCount > 4 && Lods.Num() < MAX_STATIC_MESH_LODS)
            {
                const FDirectMeshLod& SrcQuad = Lods.Last();
                FDirectMeshLod FarLod;
                FarLod.ScreenSize = FMath::Clamp(SrcQuad.ScreenSize * 0.55f, 0.004f, SrcQuad.ScreenSize * 0.75f);
                constexpr float AreaScale = 1.41421356f;
                for (int32 q = 0; q < QuadCount; q += 2)
                {
                    const uint32 SrcBase = static_cast<uint32>(q * 4);
                    const FVector3f Center = 0.25f * (
                        SrcQuad.Vertices[SrcBase + 0].Position +
                        SrcQuad.Vertices[SrcBase + 1].Position +
                        SrcQuad.Vertices[SrcBase + 2].Position +
                        SrcQuad.Vertices[SrcBase + 3].Position);
                    const uint32 DstBase = static_cast<uint32>(FarLod.Vertices.Num());
                    for (int32 c = 0; c < 4; ++c)
                    {
                        FStaticMeshBuildVertex V = SrcQuad.Vertices[SrcBase + c];
                        V.Position = Center + (V.Position - Center) * AreaScale;
                        FarLod.Vertices.Add(V);
                    }
                    const int32 SrcIdxBase = q * 6;
                    for (int32 i = 0; i < 6; ++i)
                    {
                        FarLod.Indices.Add(DstBase + (SrcQuad.Indices[SrcIdxBase + i] - SrcBase));
                    }
                }
                if (FarLod.Indices.Num() >= 6)
                {
                    Lods.Add(MoveTemp(FarLod));
                }
            }
        }
    }

    // Keep at most 3 well-spaced LODs (Hero LOD0, Mid LOD1, Far LOD2) so UE 5.9 GPUScene
    // per-instance LOD selection submits <= 3 FMeshBatches per ISM instead of 6-7, cutting
    // RenderThread draw-submission cost while preserving close-up hero fidelity.
    if (Lods.Num() > 3)
    {
        const double Tri0 = static_cast<double>(FMath::Max(1, Lods[0].Indices.Num() / 3));
        const double TriLast = static_cast<double>(FMath::Max(1, Lods.Last().Indices.Num() / 3));
        const double TargetMid = FMath::Sqrt(Tri0 * TriLast);
        int32 BestMidIdx = 1;
        double BestErr = 1e18;
        for (int32 i = 1; i + 1 < Lods.Num(); ++i)
        {
            const double Tri = static_cast<double>(FMath::Max(1, Lods[i].Indices.Num() / 3));
            const double Err = FMath::Abs(FMath::Loge(Tri) - FMath::Loge(TargetMid));
            if (Err < BestErr)
            {
                BestErr = Err;
                BestMidIdx = i;
            }
        }
        TArray<FDirectMeshLod> Pruned;
        Pruned.Reserve(3);
        Pruned.Add(MoveTemp(Lods[0]));
        Pruned.Add(MoveTemp(Lods[BestMidIdx]));
        Pruned.Add(MoveTemp(Lods.Last()));
        Lods = MoveTemp(Pruned);
    }
    // Cap coarsest LOD ScreenSize so nearby hero foliage & conifer needles stay at LOD0/LOD1
    // before stepping to far spray envelopes or SDF blade quads, and keep strict monotonicity.
    if (Lods.Num() == 2)
    {
        Lods[1].ScreenSize = FMath::Clamp(Lods[1].ScreenSize, 0.005f, 0.16f);
    }
    else if (Lods.Num() >= 3)
    {
        Lods[1].ScreenSize = FMath::Clamp(Lods[1].ScreenSize, 0.02f, 0.38f);
        Lods[2].ScreenSize = FMath::Clamp(Lods[2].ScreenSize, 0.005f, FMath::Min(Lods[1].ScreenSize * 0.65f, 0.16f));
    }

    UStaticMesh* StaticMesh = BuildStaticMeshDirect(
        this,
        MeshName,
        Lods,
        NumUVChannels,
        false,
        true,
        Frames ? 0.35f : 0.0f,
        12,
        false,
        FName(TEXT("TelperionOrganSlot0")));
    if (!StaticMesh)
    {
        return nullptr;
    }

    const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
    const int32 SectionMatIdx = (RenderData && RenderData->LODResources.Num() > 0 && RenderData->LODResources[0].Sections.Num() > 0)
        ? RenderData->LODResources[0].Sections[0].MaterialIndex
        : INDEX_NONE;
    if (SectionMatIdx != 0)
    {
        UE_LOG(LogTelperion, Error,
            TEXT("CreateRuntimeStaticMesh('%s') expected LOD0 Section 0 MaterialIndex == 0, got %d (shadows will break)"),
            *MeshName.ToString(), SectionMatIdx);
    }
    return StaticMesh;
}

void UTelperionTreeComponent::RebuildLimbCapsules(const TelperionColliderView& Colliders)
{
    CapsuleRefs.Reset();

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

bool UTelperionTreeComponent::EnsureLimbPoseTexture(uint32 PoseCount)
{
    constexpr int32 Rows = FTelperionDefaultMaterials::PoseTextureRows;
    // Keep capacity across contact churn, including on tiny saplings.
    const int32 Required = FTelperionDefaultMaterials::TwigImpulseSlots + FMath::Max(8, LiveColliders.Num());
    const int32 DesiredWidth = FMath::Max(LimbPoseTextureWidth, static_cast<int32>(
        FMath::RoundUpToPowerOfTwo(FMath::Max(PoseCount, static_cast<uint32>(Required)))));
    if (LimbPoseTexture && LimbPoseTextureWidth == DesiredWidth)
    {
        return true;
    }

    UTexture2D* Tex = UTexture2D::CreateTransient(DesiredWidth, Rows, PF_A32B32G32R32F);
    if (!Tex)
    {
        UE_LOG(LogTelperion, Error, TEXT("Could not allocate %d x %d limb and contact texture"), DesiredWidth, Rows);
        return false;
    }
    Tex->SRGB = false;
    Tex->CompressionSettings = TC_HDR_F32;
    Tex->Filter = TF_Nearest;
    Tex->AddressX = TA_Clamp;
    Tex->AddressY = TA_Clamp;
    Tex->LODGroup = TEXTUREGROUP_Pixels2D;
    Tex->NeverStream = true;
#if WITH_EDITORONLY_DATA
    Tex->MipGenSettings = TMGS_NoMipmaps;
#endif
    if (FTexturePlatformData* PlatformData = Tex->GetPlatformData())
    {
        if (PlatformData->Mips.Num() > 0)
        {
            FTexture2DMipMap& Mip = PlatformData->Mips[0];
            if (float* Pixels = static_cast<float*>(Mip.BulkData.Lock(LOCK_READ_WRITE)))
            {
                const int32 TotalFloats = DesiredWidth * Rows * 4;
                FMemory::Memzero(Pixels, static_cast<size_t>(TotalFloats) * sizeof(float));
                float* Row2 = Pixels + DesiredWidth * 8;
                float* Row3 = Pixels + DesiredWidth * 12;
                for (int32 i = 0; i < DesiredWidth; ++i)
                {
                    Row2[i * 4 + 3] = 1.0f; // Identity BaseQuat W
                    Row3[i * 4 + 2] = 1.0f; // Default DirUE +Z
                }
                Mip.BulkData.Unlock();
            }
        }
    }
    Tex->UpdateResource();

    LimbPoseTexture = Tex;
    LimbPoseTextureWidth = DesiredWidth;
    LastUploadedTwigSlotCount = -1;
    LastLiveCount = -1;
    bStaticTwigRowsUploaded = false;
    BindLimbPoseParameters();
    return true;
}

struct UTelperionTreeComponent::FPoseUpload
{
    TArray<float> Pixels;
    FUpdateTextureRegion2D Region;
};

void UTelperionTreeComponent::UpdateLimbPoseTexture(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    if (!EnsureLimbPoseTexture(PoseCount) || !LimbPoseTexture->GetResource())
    {
        return;
    }

    constexpr uint32 Rows = static_cast<uint32>(FTelperionDefaultMaterials::PoseTextureRows);
    const uint32 Width = static_cast<uint32>(LimbPoseTextureWidth);
    const uint32 RowBytes = Width * 4u * static_cast<uint32>(sizeof(float));
    const uint32 TotalBytes = RowBytes * Rows;
    // The render thread retains a reference until its copy completes.
    // Reuse only buffers owned exclusively by this component.
    auto* Free = PoseUploads.FindByPredicate([](const auto& Item) { return Item.IsUnique(); });
    if (!Free)
    {
        Free = &PoseUploads.Add_GetRef(MakeShared<FPoseUpload, ESPMode::ThreadSafe>());
    }
    auto Upload = *Free;
    Upload->Pixels.SetNumUninitialized(TotalBytes / sizeof(float), EAllowShrinking::No);
    float* PixelData = Upload->Pixels.GetData();
    FMemory::Memzero(PixelData, TotalBytes);

    float* Row0 = PixelData + Width * 0u;
    float* Row1 = PixelData + Width * 4u;
    float* Row2 = PixelData + Width * 8u;
    float* Row3 = PixelData + Width * 12u;
    float* Row4 = PixelData + Width * 16u;
    float* Row5 = PixelData + Width * 20u;
    float* Row6 = PixelData + Width * 24u;
    float* Row7 = PixelData + Width * 28u;
    float* Row8 = PixelData + Width * 32u;
    float* Row9 = PixelData + Width * 36u;
    const uint32 ActiveCount = FMath::Min(PoseCount, Width);

    for (uint32 i = 0u; i < ActiveCount; ++i)
    {
        const TelperionLimbPose& Pose = Poses[i];
        const FVector RestUE = TelperionCoords::PositionToUE(Pose.base_rest);
        const FVector DefUE = TelperionCoords::PositionToUE(Pose.base_world);
        const FQuat BaseQ = TelperionCoords::QuatToUE(Pose.base_quat);
        const FVector DirUE = TelperionCoords::VectorToUE(Pose.dir);
        const FVector BendUE = TelperionCoords::AxialToUE(Pose.bend);

        Row0[i * 4u + 0u] = static_cast<float>(RestUE.X);
        Row0[i * 4u + 1u] = static_cast<float>(RestUE.Y);
        Row0[i * 4u + 2u] = static_cast<float>(RestUE.Z);
        Row0[i * 4u + 3u] = Pose.base_rest[3] * TelperionCoords::CmToMeters; // 1 / length_cm

        Row1[i * 4u + 0u] = static_cast<float>(DefUE.X);
        Row1[i * 4u + 1u] = static_cast<float>(DefUE.Y);
        Row1[i * 4u + 2u] = static_cast<float>(DefUE.Z);
        Row1[i * 4u + 3u] = Pose.base_world[3];

        Row2[i * 4u + 0u] = static_cast<float>(BaseQ.X);
        Row2[i * 4u + 1u] = static_cast<float>(BaseQ.Y);
        Row2[i * 4u + 2u] = static_cast<float>(BaseQ.Z);
        Row2[i * 4u + 3u] = static_cast<float>(BaseQ.W);

        Row3[i * 4u + 0u] = static_cast<float>(DirUE.X);
        Row3[i * 4u + 1u] = static_cast<float>(DirUE.Y);
        Row3[i * 4u + 2u] = static_cast<float>(DirUE.Z);
        Row3[i * 4u + 3u] = Pose.dir[3];

        Row4[i * 4u + 0u] = static_cast<float>(BendUE.X);
        Row4[i * 4u + 1u] = static_cast<float>(BendUE.Y);
        Row4[i * 4u + 2u] = static_cast<float>(BendUE.Z);
        Row4[i * 4u + 3u] = Pose.bend[3] * TelperionCoords::MetersToCm; // ground pin height in cm
    }

    for (uint32 i = ActiveCount; i < Width; ++i)
    {
        Row2[i * 4u + 3u] = 1.0f;
        Row3[i * 4u + 2u] = 1.0f;
    }

    int32 ActiveSlotCount = 0;
    if (Solver.IsValid())
    {
        const TelperionTwigPose* Twigs = nullptr;
        uint32 TwigCount = 0u;
        if (telperion_wind_twig_poses(Solver.Get(), &Twigs, &TwigCount) == TELPERION_OK && Twigs)
        {
            const uint32 ActiveTwigs = FMath::Min(TwigCount, Width);
            for (uint32 i = 0u; i < ActiveTwigs; ++i)
            {
                const TelperionTwigPose& Twig = Twigs[i];
                const FVector WhipUE = TelperionCoords::AxialToUE(Twig.whip);
                Row5[i * 4u + 0u] = static_cast<float>(WhipUE.X);
                Row5[i * 4u + 1u] = static_cast<float>(WhipUE.Y);
                Row5[i * 4u + 2u] = static_cast<float>(WhipUE.Z);
                Row5[i * 4u + 3u] = Twig.core * TelperionCoords::MetersToCm; // core radius cm

                Row6[i * 4u + 0u] = Twig.reach * TelperionCoords::MetersToCm;
                Row6[i * 4u + 1u] = Twig.root * TelperionCoords::MetersToCm;
            }
        }

        const TelperionTwigImpulseSlot* Slots = nullptr;
        uint32 SlotCount = 0u;
        if (telperion_wind_twig_slots(Solver.Get(), &Slots, &SlotCount) == TELPERION_OK && Slots)
        {
            const uint32 MaxSlots = FMath::Min<uint32>(
                FMath::Min<uint32>(SlotCount, static_cast<uint32>(FTelperionDefaultMaterials::TwigImpulseSlots)),
                Width);
            constexpr float CmToMetersSq = TelperionCoords::CmToMeters * TelperionCoords::CmToMeters;
            for (uint32 s = 0u; s < MaxSlots; ++s)
            {
                const TelperionTwigImpulseSlot& Sl = Slots[s];
                if (Sl.start[3] <= 0.0f)
                {
                    continue;
                }
                const FVector StartUE = TelperionCoords::PositionToUE(Sl.start);
                const FVector SpanUE = TelperionCoords::VectorToUE(Sl.span) * TelperionCoords::MetersToCm;
                const FVector FlexUE = TelperionCoords::VectorToUE(Sl.flex);

                const uint32 OutSlot = static_cast<uint32>(ActiveSlotCount);
                Row7[OutSlot * 4u + 0u] = static_cast<float>(StartUE.X);
                Row7[OutSlot * 4u + 1u] = static_cast<float>(StartUE.Y);
                Row7[OutSlot * 4u + 2u] = static_cast<float>(StartUE.Z);
                Row7[OutSlot * 4u + 3u] = Sl.start[3] * TelperionCoords::MetersToCm; // radius cm

                Row8[OutSlot * 4u + 0u] = static_cast<float>(SpanUE.X);
                Row8[OutSlot * 4u + 1u] = static_cast<float>(SpanUE.Y);
                Row8[OutSlot * 4u + 2u] = static_cast<float>(SpanUE.Z);
                Row8[OutSlot * 4u + 3u] = Sl.span[3] * CmToMetersSq; // 1 / len_cm^2

                Row9[OutSlot * 4u + 0u] = static_cast<float>(FlexUE.X);
                Row9[OutSlot * 4u + 1u] = static_cast<float>(FlexUE.Y);
                Row9[OutSlot * 4u + 2u] = static_cast<float>(FlexUE.Z);
                ++ActiveSlotCount;
            }
        }
    }

    const int32 LiveCount = bUseCpuPoseFallback ? 0 : LiveColliders.Num();
    for (int32 I = 0; I < LiveCount; ++I)
    {
        const FLiveCollider& Cl = LiveColliders[I];
        const int32 Offset = (FTelperionDefaultMaterials::TwigImpulseSlots + I) * 4;
        const FVector4f Sphere(Cl.Center, Cl.Radius);
        const FVector4f Direction(Cl.Push, BladeReachCm);
        const FVector4f Travel(Cl.Travel, 0);
        FMemory::Memcpy(Row9 + Offset, &Travel, sizeof(Travel));
        FMemory::Memcpy(Row7 + Offset, &Sphere, sizeof(Sphere));
        FMemory::Memcpy(Row8 + Offset, &Direction, sizeof(Direction));
    }
    const bool bStaticRows = bStaticTwigRowsUploaded && ActiveSlotCount == 0 && LastUploadedTwigSlotCount == 0;
    const uint32 UploadRows = bStaticRows && LiveCount == 0 ? 6u : Rows;
    bStaticTwigRowsUploaded = true;
    Upload->Region = FUpdateTextureRegion2D(0, 0, 0, 0, Width, UploadRows);
    LimbPoseTexture->UpdateTextureRegions(
        0, 1u, &Upload->Region, RowBytes, 4u * sizeof(float), reinterpret_cast<uint8*>(PixelData),
        [Upload](uint8*, const FUpdateTextureRegion2D*) {});

    if (LiveCount != LastLiveCount)
    {
        LastLiveCount = LiveCount;
        for (auto* MID : {BarkMID.Get(), LeafMID.Get(), FlowerMID.Get()})
        {
            if (MID) MID->SetScalarParameterValue(TEXT("LiveCount"), static_cast<float>(LiveCount));
        }
    }
    const int32 EffectiveSlotCount = bUseCpuPoseFallback ? 0 : ActiveSlotCount;
    if (EffectiveSlotCount != LastUploadedTwigSlotCount)
    {
        LastUploadedTwigSlotCount = EffectiveSlotCount;
        const float SlotFloat = static_cast<float>(EffectiveSlotCount);
        if (BarkMID)
        {
            BarkMID->SetScalarParameterValue(TEXT("TwigSlotCount"), SlotFloat);
        }
        if (LeafMID)
        {
            LeafMID->SetScalarParameterValue(TEXT("TwigSlotCount"), SlotFloat);
        }
        if (FlowerMID)
        {
            FlowerMID->SetScalarParameterValue(TEXT("TwigSlotCount"), SlotFloat);
        }
    }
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
    if (FoliageRtProxyComponent)
    {
        EnsureMID(
            nullptr,
            DefaultFoliageRt ? DefaultFoliageRt : DefaultFoliage,
            LeafRtMID,
            LeafRtMIDSource,
            FoliageRtProxyComponent.Get());
    }
    EnsureMID(
        FlowerMaterial.Get(),
        DefaultFoliage,
        FlowerMID,
        FlowerMIDSource,
        FlowerInstances.Get());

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
    if (FlowerInstances && FlowerInstances->IsVisible() != bShowFlowers)
    {
        FlowerInstances->SetVisibility(bShowFlowers, false);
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
    if (FoliageRtProxyComponent && GeneratedLeafRtProxyMesh)
    {
        const bool bShowRtProxy = !bHasCachedSeasonState
            ? true
            : (CachedSeasonState.leaf_keep > 0.05f && CachedSeasonState.leaf_scale > 0.05f);
        if (FoliageRtProxyComponent->IsVisible() != bShowRtProxy)
        {
            FoliageRtProxyComponent->SetVisibility(bShowRtProxy, false);
        }
    }
    if (!bUseCpuPoseFallback)
    {
        const int32 WpoDist = FMath::Max(FMath::RoundToInt(WindWpoDisableDistanceCm), 0);
        const bool bPartialLeafScale = bHasCachedSeasonState
            && CachedSeasonState.leaf_scale > 0.001f
            && CachedSeasonState.leaf_scale < 0.995f;
        const int32 DesiredLeafWpoDist = (bPartialLeafScale || bGrowthTransitionActive) ? 0 : WpoDist;
        if (LeafInstances && LeafInstances->WorldPositionOffsetDisableDistance != DesiredLeafWpoDist)
        {
            LeafInstances->WorldPositionOffsetDisableDistance = DesiredLeafWpoDist;
            LeafInstances->MarkRenderStateDirty();
        }
        const int32 DesiredFlowerWpoDist = bShowFlowers ? 0 : WpoDist;
        if (FlowerInstances && FlowerInstances->WorldPositionOffsetDisableDistance != DesiredFlowerWpoDist)
        {
            FlowerInstances->WorldPositionOffsetDisableDistance = DesiredFlowerWpoDist;
            FlowerInstances->MarkRenderStateDirty();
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

void UTelperionTreeComponent::BindLimbPoseParameters()
{
    // When CPU pose fallback owns deformation, bind the 1x10 identity pose texture so
    // any WPO material (including default foliage alongside custom bark) produces exact
    // zero GPU displacement instead of double-deforming geometry.
    UTexture2D* IdentityTex = BuiltInIdentityPoseTexture
        ? BuiltInIdentityPoseTexture.Get()
        : FTelperionDefaultMaterials::GetIdentityPoseTexture();
    const bool bUseLiveGpuPose = !bUseCpuPoseFallback && LimbPoseTexture != nullptr && LimbPoseTextureWidth > 0;
    UTexture2D* Tex = bUseLiveGpuPose
        ? LimbPoseTexture.Get()
        : IdentityTex;
    const float WidthFloat = bUseLiveGpuPose
        ? static_cast<float>(LimbPoseTextureWidth)
        : 1.0f;
    const float SlotFloat = bUseLiveGpuPose && LastUploadedTwigSlotCount >= 0
        ? static_cast<float>(LastUploadedTwigSlotCount)
        : 0.0f;
    auto BindOne = [&](UMaterialInstanceDynamic* MID)
    {
        if (MID && Tex)
        {
            MID->SetTextureParameterValue(TEXT("LimbPoseTex"), Tex);
            MID->SetScalarParameterValue(TEXT("LimbPoseTexWidth"), WidthFloat);
            MID->SetScalarParameterValue(TEXT("TwigSlotCount"), SlotFloat);
            MID->SetScalarParameterValue(TEXT("LiveCount"), bUseLiveGpuPose ? FMath::Max(0, LastLiveCount) : 0);
        }
    };
    BindOne(BarkMID.Get());
    BindOne(LeafMID.Get());
    BindOne(FlowerMID.Get());
}

void UTelperionTreeComponent::ApplyLimbPosesCpuFallback(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    // Opt-in O(N_vertices + N_leaves) CPU deformation path for custom materials without LimbPoseTex WPO.
    const int32 VCount = FMath::Min(RestWoodVertices.Num(), DeformedWoodPositions.Num());
    for (int32 i = 0; i < VCount; ++i)
    {
        const FRestWoodVertex& Rv = RestWoodVertices[i];
        const uint32 Lid = Rv.LimbId < PoseCount ? Rv.LimbId : 0u;
        float OutPos[3], OutQuat[4];
        telperion_wind_deform_twig_point(Solver.Get(), Lid, Rv.Pos, OutPos, OutQuat);
        DeformedWoodPositions[i] = ClearPivot(TelperionCoords::PositionToUE(OutPos));
        const FQuat RotUE = TelperionCoords::QuatToUE(OutQuat);
        DeformedWoodNormals[i] = RotUE.RotateVector(TelperionCoords::VectorToUE(Rv.Normal)).GetSafeNormal();
    }

    if (WoodMesh && VCount > 0)
    {
        WoodMesh->UpdateMeshSection_LinearColor(
            0,
            DeformedWoodPositions,
            DeformedWoodNormals,
            WoodUV0,
            WoodUV1,
            WoodUV2,
            TArray<FVector2D>(),
            WoodColors,
            WoodTangents
        );
    }

    auto EvalCpuSeasonScale = [&](const FRestFoliageItem& Item) -> float
    {
        if (!bHasCachedSeasonState)
        {
            return 1.0f;
        }
        if (!Item.bIsFlower)
        {
            const float Keep = CachedSeasonState.leaf_keep >= 0.999f
                ? 1.0f
                : FMath::SmoothStep(0.0f, 0.05f, CachedSeasonState.leaf_keep - FMath::Clamp(Item.SeasonRandomOrOpening, 0.0f, 1.0f));
            return CachedSeasonState.leaf_scale * Keep;
        }
        if (CachedSeasonState.bloom_lasts <= 1e-5f || Item.SeasonRandomOrOpening < -1.5f)
        {
            return 1.0f;
        }
        if (Item.SeasonRandomOrOpening < -0.5f)
        {
            const float Wx = FMath::Frac(CachedSeasonState.season_now - CachedSeasonState.bloom_opens + 2.0f) / CachedSeasonState.bloom_lasts;
            return (Wx >= 1.0f) ? 0.0f : 1.0f;
        }
        const float Life = FMath::Max(CachedSeasonState.bloom_lasts * (1.0f - 0.5f * CachedSeasonState.bloom_stagger), 1e-5f);
        const float Offset = FMath::Clamp(Item.SeasonRandomOrOpening, 0.0f, 1.0f) * (CachedSeasonState.bloom_lasts - Life);
        const float X = FMath::Frac(CachedSeasonState.season_now - CachedSeasonState.bloom_opens - Offset + 2.0f) / Life;
        if (X >= 1.0f)
        {
            return 0.0f;
        }
        return FMath::Min(FMath::SmoothStep(0.0f, 0.25f, X), FMath::SmoothStep(0.0f, 0.25f, 1.0f - X));
    };

    auto UpdateFoliage = [&](const TArray<FRestFoliageItem>& Items, TArray<FTransform>& OutTransforms, UInstancedStaticMeshComponent* Comp)
    {
        if (!Comp || Items.Num() == 0)
        {
            return;
        }
        OutTransforms.SetNumUninitialized(Items.Num());
        for (int32 i = 0; i < Items.Num(); ++i)
        {
            const FRestFoliageItem& Item = Items[i];
            const uint32 Lid = Item.LimbId < PoseCount ? Item.LimbId : 0u;
            float OutPos[3], OutQuat[4];
            telperion_wind_deform_twig_point(Solver.Get(), Lid, Item.Pivot, OutPos, OutQuat);
            const FQuat DeltaRotUE = TelperionCoords::QuatToUE(OutQuat);
            const float SeasonScale = EvalCpuSeasonScale(Item);
            FTransform Xf = Item.RestUETransform;
            Xf.SetLocation(ClearPivot(TelperionCoords::PositionToUE(OutPos)));
            Xf.SetRotation(DeltaRotUE * Item.RestUETransform.GetRotation());
            if (SeasonScale < 0.999f)
            {
                Xf.SetScale3D(Item.RestUETransform.GetScale3D() * SeasonScale);
            }
            OutTransforms[i] = Xf;
        }
        Comp->BatchUpdateInstancesTransforms(0, OutTransforms, false, true, false);
    };

    UpdateFoliage(RestLeaves, ScratchLeafTransforms, LeafInstances);
    UpdateFoliage(RestFlowers, ScratchFlowerTransforms, FlowerInstances);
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
        EnsureRenderSubcomponents();
        PopulateVisualComponentsFromMesh();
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
        (FlowerInstances && FlowerInstances->GetMaterial(0) != FlowerMID.Get());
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
    const int32 VCount = RestWoodVertices.Num();
    if (VCount > 0)
    {
        const bool bHaveCpuCache = bCpuFallbackActive && DeformedWoodPositions.Num() == VCount;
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
            const FRestWoodVertex& Rv = RestWoodVertices[i];
            const uint32 Lid = Rv.LimbId;
            if (IncludedLimbs.Num() > 0 && !IncludedLimbs.Contains(Lid))
            {
                continue;
            }
            FVector VertUE;
            if (bHaveCpuCache)
            {
                VertUE = DeformedWoodPositions[i];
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
        RebuildMeshAndSolver(true);
    }
    return bStandingChanged;
}
