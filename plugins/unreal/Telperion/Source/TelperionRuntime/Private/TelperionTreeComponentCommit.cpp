// Putting a drafted tree on screen. Everything here runs on the game thread; what a
// worker can prepare is in FTelperionTreeDraft.
#include "TelperionTreeComponent.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "HAL/IConsoleManager.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "ProceduralMeshComponent.h"
#include "RenderUtils.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionRuntimeModule.h"
#include "TelperionTreeDraft.h"
#include "TelperionYearBuild.h"
#include "TextureResource.h"

namespace
{
    void FillInstances(UInstancedStaticMeshComponent* Component, const FTelperionInstances& Instances, int32 Floats, int32 Seed)
    {
        Component->ClearInstances();
        Component->SetNumCustomDataFloats(Floats);
        // Zero asks UE for a random seed. Keep rebuilds of a tree reproducible.
        Component->InstancingRandomSeed = Seed == 0 ? 1 : Seed;
        if (Instances.Transforms.Num() > 0)
        {
            Component->AddInstances(Instances.Transforms, false, false);
            Component->SetCustomData(0, Instances.Transforms.Num() - 1, Instances.CustomData, true);
        }
    }

    void ShowMesh(UInstancedStaticMeshComponent* Component, UStaticMesh* Mesh)
    {
        if (Component && Component->GetStaticMesh() != Mesh)
        {
            Component->SetStaticMesh(Mesh);
        }
    }
}

FTelperionDraftSettings UTelperionTreeComponent::DraftSettings(bool bFastGrowthStep) const
{
    FTelperionDraftSettings Out;
    Out.Seed = Seed;
    Out.LodPixelError = FoliageLodPixelError;
    Out.SeasonNow = CachedSeasonState.season_now;
    Out.bStaticWood = bUseStaticMeshWood && !bUseCpuPoseFallback;
    Out.bCoarseWood = bEnableMultiLodWood && !bFastGrowthStep;
    Out.bCpuPose = bUseCpuPoseFallback;
    Out.bShadowPieces = IsRayTracingEnabled() && bUseMergedFoliageRayTracingProxy && !bFastGrowthStep && !bUseCpuPoseFallback;
    const IConsoleVariable* RayTracedShadows = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Shadows"));
    Out.bRayTracedShadows = RayTracedShadows && RayTracedShadows->GetInt() != 0;
    Out.OwnLeafMesh = LeafStaticMeshOverride;
    Out.OwnFlowerMesh = FlowerStaticMeshOverride;
    if (LeafStaticMeshOverride)
    {
        const FBoxSphereBounds Leaf = LeafStaticMeshOverride->GetBounds();
        Out.OwnLeafReachCm = (Leaf.Origin.GetAbs() + Leaf.BoxExtent).Size();
    }
    if (Drawn.IsValid())
    {
        Out.LeafKey = GeneratedLeafMesh ? Drawn->LeafElement.Key : 0u;
        Out.FlowerKey = GeneratedFlowerMesh ? Drawn->FlowerElement.Key : 0u;
        Out.RachisKey = GeneratedRachisMesh ? Drawn->RachisElement.Key : 0u;
        Out.LeafCard = Drawn->LeafCard;
    }
    if (Out.OwnLeafMesh && Out.bShadowPieces)
    {
        Out.LeafCard = FTelperionLeafCard::FromMesh(LeafStaticMeshOverride);
    }
    return bTwigs ? Out.ForTwigs() : Out;
}

void UTelperionTreeComponent::RedrawMesh()
{
    FTelperionTreeDraft Draft;
    if (Mesh.IsValid() && Draft.Fill(Mesh.Get(), DraftSettings(false), nullptr, 0u))
    {
        CommitDraft(MoveTemp(Draft), false, false);
    }
}

void UTelperionTreeComponent::CommitDraft(FTelperionTreeDraft&& Draft, bool bFastGrowthStep, bool bAnimated)
{
    TRACE_CPUPROFILER_EVENT_SCOPE(TelperionCommitDraft);
    for (int32 Part = 0; CommitDraftPart(Draft, Part, bFastGrowthStep, bAnimated); ++Part)
    {
    }
}

bool UTelperionTreeComponent::CommitDraftPart(FTelperionTreeDraft& Draft, int32 Part, bool bFastGrowthStep, bool bAnimated)
{
    // The wood, the foliage and each shadow piece are sent to the renderer apart. So are the capsules built.
    const int32 Shadows = ShadowPieceHidesAt.Num();
    if (Part == 0)
    {
        return CommitFrame(Draft, bAnimated);
    }
    if (Part == 1)
    {
        CommitFoliage(Draft);
        return true;
    }
    if (Part < 2 + Shadows)
    {
        FTelperionShadowPiece& Shadow = Draft.ShadowPieces[Part - 2];
        ShadowPieces[Part - 2]->SetStaticMesh(Shadow.Mesh.Commit(this, TEXT("TelperionLeafRtProxy")));
        return true;
    }
    if (Part == 2 + Shadows)
    {
        if (!bFastGrowthStep)
        {
            RebuildLimbCapsules();
        }
        return true;
    }
    if (Part == 3 + Shadows)
    {
        CommitPoses(Draft);
        return true;
    }
    return false;
}

bool UTelperionTreeComponent::CommitFrame(FTelperionTreeDraft& Draft, bool bAnimated)
{
    EnsureRenderSubcomponents();
    bGrowthTransitionActive = bAnimated;
    GrowthFold = bAnimated ? 1.0f : 0.0f;
    bSeasonUniformsBound = false;
    if (!GetActiveWoodComponent() || !ReadMeshMaterials(Draft))
    {
        return false;
    }
    CommitWood(Draft);
    CommitCutWood(Draft);
    CommitElements(Draft);
    CommitFruit(Draft.Fruit);
    ShowFlowerMesh();
    MakeShadowPieces(Draft);
    // Set before the parts that follow reach the renderer, which would else take each of them twice.
    bMaterialParamsDirty = true;
    ApplyWpoDistanceSettings();
    RefreshMaterialInstances();
    return true;
}

void UTelperionTreeComponent::CommitPoses(FTelperionTreeDraft& Draft)
{
    Draft.ShadowPieces.Empty();
    FreeLater(MoveTemp(Drawn));
    Drawn = MakeShared<FTelperionTreeDraft>(MoveTemp(Draft));

    bCpuFallbackActive = bUseCpuPoseFallback;
    ScratchLeafTransforms.Reset();
    ScratchFlowerTransforms.Reset();
    ContactTickCounter = 0u;
    bActorContactsCleared = false;
    bTerrainPlanesCleared = false;

    // These are other limbs than last frame's, so they have not moved from anywhere.
    ForgetPoses();
    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0u;
    if (Solver.IsValid() && telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
    {
        UpdateLimbPoseTexture(Poses, PoseCount);
        if (bUseCpuPoseFallback)
        {
            ApplyLimbPosesCpuFallback(Poses, PoseCount);
        }
    }
    ApplyWpoDistanceSettings();
    BindLimbPoseParameters();
    ApplySeasonalMaterialState();
}

bool UTelperionTreeComponent::ReadMeshMaterials(FTelperionTreeDraft& Draft)
{
    const TelperionMesh* From = Mesh.Get();
    TelperionMaterialInfo MatInfo{};
    TelperionUnifiedMaterialParams Unified{};
    if (telperion_mesh_material(From, &MatInfo) != TELPERION_OK ||
        telperion_mesh_material_params(From, &Unified) != TELPERION_OK ||
        telperion_mesh_leaf_phase(From, LeafPhase) != TELPERION_OK ||
        telperion_mesh_blade_variation(From, BladeVariation) != TELPERION_OK ||
        telperion_mesh_leaf_pose_params(From, LeafPoseParams) != TELPERION_OK ||
        telperion_mesh_leaf_back_pubescence(From, &LeafBackPubescence) != TELPERION_OK ||
        telperion_mesh_stalk_params(From, &StalkParams) != TELPERION_OK ||
        telperion_mesh_exfoliation(From, Shedding) != TELPERION_OK ||
        telperion_mesh_bark_rows(From, BarkRows) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("Could not read the tree's materials: %s"), *FTelperionSession::LastError());
        return false;
    }
    CachedFlowerColor = FLinearColor(MatInfo.petal_rgb[0], MatInfo.petal_rgb[1], MatInfo.petal_rgb[2], 1.0f);
    bHasCachedPbrInfo = telperion_mesh_procedural_pbr(From, &CachedPbrInfo) == TELPERION_OK;
    if (bHasCachedSeasonState)
    {
        FMemory::Memcpy(LeafPhase, CachedSeasonState.leaf_phase, sizeof(LeafPhase));
    }
    CachedUnifiedMaterial = Unified;
    bHasCachedUnifiedMaterial = true;
    const FTelperionAtlasTexturePair Bark = FTelperionDefaultMaterials::BarkAtlasesFrom(
        MoveTemp(Draft.BarkMaps), From, Unified.bark_param_hash);
    const FTelperionAtlasTexturePair Leaf = FTelperionDefaultMaterials::LeafAtlasesFrom(
        MoveTemp(Draft.LeafMaps), From, Unified.leaf_param_hash);
    CachedBarkAtlasA = Bark.AtlasA;
    CachedBarkAtlasB = Bark.AtlasB;
    CachedLeafAtlasA = Leaf.AtlasA;
    CachedLeafAtlasB = Leaf.AtlasB;
    return true;
}

void UTelperionTreeComponent::CommitWood(FTelperionTreeDraft& Draft)
{
    bStaticWoodActive = bUseStaticMeshWood && !bUseCpuPoseFallback;
    if (WoodMesh)
    {
        WoodMesh->ClearAllMeshSections();
        WoodMesh->SetVisibility(!bStaticWoodActive, false);
    }
    if (bStaticWoodActive)
    {
        GeneratedWoodMesh = Draft.Wood.Commit(this, TEXT("TelperionWoodStaticMesh"));
        WoodStaticMeshComponent->SetStaticMesh(GeneratedWoodMesh);
        WoodStaticMeshComponent->SetVisibility(true, false);
        return;
    }
    const FTelperionProceduralWood& Wood = Draft.ProceduralWood;
    // This component has no pad to its bounds, only a scale: twigs that fall need room below them.
    const float ThinCm = static_cast<float>(Draft.WoodBounds.GetExtent().GetMin());
    WoodMesh->BoundsScale = 1.35f + Draft.FallRoomCm / FMath::Max(ThinCm, UE_KINDA_SMALL_NUMBER);
    WoodMesh->CreateMeshSection_LinearColor(0, Wood.Positions, Wood.Indices, Wood.Normals, Wood.UV0, Wood.UV1, Wood.UV2,
        TArray<FVector2D>(), Wood.Colors, Wood.Tangents, false /* the limb capsules collide */);
    if (WoodStaticMeshComponent)
    {
        WoodStaticMeshComponent->SetStaticMesh(nullptr);
        WoodStaticMeshComponent->SetVisibility(false, false);
    }
    GeneratedWoodMesh = nullptr;
    if (!bUseCpuPoseFallback)
    {
        Draft.ProceduralWood = FTelperionProceduralWood();
    }
}

void UTelperionTreeComponent::CommitCutWood(const FTelperionTreeDraft& Draft)
{
    CutRowsTexture = nullptr;
    if (Draft.CutRows.IsEmpty())
    {
        CutWoodMID = nullptr;
        return;
    }
    const FTelperionProceduralWood& Cuts = Draft.ProceduralCuts;
    if (WoodMesh && Cuts.Indices.Num() > 0)
    {
        WoodMesh->CreateMeshSection_LinearColor(1, Cuts.Positions, Cuts.Indices, Cuts.Normals, Cuts.UV0, Cuts.UV1, Cuts.UV2,
            Cuts.UV3, Cuts.Colors, Cuts.Tangents, false);
    }
    // CUT_WIDE of TelperionCutWood.ush.
    constexpr int32 Wide = 256;
    const int32 High = FMath::DivideAndRoundUp(Draft.CutRows.Num(), Wide);
    UTexture2D* Rows = UTexture2D::CreateTransient(Wide, High, PF_A32B32G32R32F);
    if (!Rows)
    {
        return;
    }
    Rows->SRGB = false;
    Rows->CompressionSettings = TC_HDR_F32;
    Rows->Filter = TF_Nearest;
    Rows->AddressX = TA_Clamp;
    Rows->AddressY = TA_Clamp;
    Rows->LODGroup = TEXTUREGROUP_Pixels2D;
    Rows->NeverStream = true;
#if WITH_EDITORONLY_DATA
    Rows->MipGenSettings = TMGS_NoMipmaps;
#endif
    FTexture2DMipMap& Mip = Rows->GetPlatformData()->Mips[0];
    if (FLinearColor* Texels = static_cast<FLinearColor*>(Mip.BulkData.Lock(LOCK_READ_WRITE)))
    {
        FMemory::Memzero(Texels, static_cast<size_t>(Wide) * High * sizeof(FLinearColor));
        FMemory::Memcpy(Texels, Draft.CutRows.GetData(), Draft.CutRows.Num() * sizeof(FLinearColor));
    }
    Mip.BulkData.Unlock();
    Rows->UpdateResource();
    CutRowsTexture = Rows;
}

void UTelperionTreeComponent::CommitElements(FTelperionTreeDraft& Draft)
{
    auto Take = [this](FTelperionElementDraft& Element, UStaticMesh* Own, TObjectPtr<UStaticMesh>& Shown, const TCHAR* Name)
    {
        if (Own || Element.Key == 0u)
        {
            Shown = Own;
        }
        else if (Element.Mesh.IsValid())
        {
            Shown = Element.Mesh.Commit(this, Name);
        }
    };
    Take(Draft.LeafElement, LeafStaticMeshOverride, GeneratedLeafMesh, TEXT("TelperionLeafElement"));
    // Asked before the flower's own mesh is taken, which leaves its draft empty.
    if (Draft.FlowerElement.Mesh.IsValid() || FlowerStaticMeshOverride || Draft.FlowerElement.Key == 0u)
    {
        GeneratedFruitMesh = Draft.FruitMesh.IsValid() ? Draft.FruitMesh.Commit(this, TEXT("TelperionFruitElement")) : nullptr;
    }
    Take(Draft.FlowerElement, FlowerStaticMeshOverride, GeneratedFlowerMesh, TEXT("TelperionFlowerElement"));
    Take(Draft.RachisElement, nullptr, GeneratedRachisMesh, TEXT("TelperionRachisElement"));
    if (!RachisInstances && Draft.Rachises.Transforms.Num() > 0)
    {
        RachisInstances = MakeFoliageInstances(TEXT("TelperionRachisInstances"));
        // Folded on its seat until the material unfolds it, and too thin for a ray to miss.
        RachisInstances->SetVisibleInRayTracing(false);
    }
    ShowMesh(LeafInstances, GeneratedLeafMesh);
    ShowMesh(RachisInstances, GeneratedRachisMesh);
}

void UTelperionTreeComponent::CommitFoliage(FTelperionTreeDraft& Draft)
{
    auto Take = [this](UInstancedStaticMeshComponent* Component, FTelperionInstances& Instances, int32 Floats)
    {
        if (Component)
        {
            FillInstances(Component, Instances, Floats, Seed);
        }
        Instances = FTelperionInstances();
    };
    Take(LeafInstances, Draft.Leaves, TelperionLeafFloats);
    Take(FlowerInstances, Draft.Flowers, TelperionFlowerFloats);
    Take(RachisInstances, Draft.Rachises, TelperionFlowerFloats);
}

void UTelperionTreeComponent::CommitFruit(FTelperionFruitDraft& Draft)
{
    Fruit = Draft.Fruit;
    FruitTexture = Draft.Texels ? MakeTelperionFruitTexture(MoveTemp(Draft.Texels)) : nullptr;
    FruitGlide = FruitTexture ? MakeShared<FTelperionFruitGlide>(Draft, FruitGlide.Get()) : TSharedPtr<FTelperionFruitGlide>();
}

void UTelperionTreeComponent::BindFruit()
{
    if (!FlowerMID)
    {
        return;
    }
    if (!FruitTexture)
    {
        // The material outlives the tree it was made for, and would hold that one's texture.
        UTexture* None = nullptr;
        if (FlowerMID->Parent && FlowerMID->Parent->GetTextureParameterValue(TEXT("FruitTex"), None))
        {
            FlowerMID->SetTextureParameterValue(TEXT("FruitTex"), None);
            FlowerMID->SetVectorParameterValue(TEXT("FruitPlaces"), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f));
        }
        return;
    }
    FlowerMID->SetTextureParameterValue(TEXT("FruitTex"), FruitTexture);
    FlowerMID->SetVectorParameterValue(TEXT("FruitPlaces"), FruitGlide->Places());
    if (Fruit->Bears() && !FlowerMaterial)
    {
        FlowerMID->SetVectorParameterValue(TEXT("LeafDeadColor"), Fruit->Skin());
    }
}

void UTelperionTreeComponent::ShowFlowerMesh()
{
    // The renderer takes a component's every flower anew with another mesh, some 20 ms for 120,000 of them. So one tree
    // changes a frame, and has its petals a fortnight before and after they show: a season that runs, forwards or back,
    // waits for them only where it takes fewer frames for that fortnight than there are trees.
    constexpr float Room = 14.0f / 365.0f;
    static uint64 ChangedFrame = 0u;
    if (!FlowerInstances)
    {
        return;
    }
    const UStaticMesh* Shown = FlowerInstances->GetStaticMesh();
    const bool bYear = GeneratedFruitMesh && FruitTexture && bHasCachedSeasonState;
    UStaticMesh* Due = !bYear || Fruit->PetalsWithin(CachedSeasonState.season_now, Room) ? GeneratedFlowerMesh : GeneratedFruitMesh;
    // The mesh of a tree as it was before a build waits for nothing.
    const bool bOwn = Shown && (Shown == GeneratedFlowerMesh || Shown == GeneratedFruitMesh);
    if (Shown == Due || (bOwn && ChangedFrame == GFrameCounter))
    {
        return;
    }
    ChangedFrame = GFrameCounter;
    ShowMesh(FlowerInstances, Due);
}

FVector2D UTelperionTreeComponent::GetFruitDays() const
{
    return FruitGlide.IsValid() && Fruit->Bears() && bHasCachedSeasonState ? FruitGlide->DaysOff(CachedSeasonState.season_now) : FVector2D(365.0);
}

void UTelperionTreeComponent::MoveFruit(float DeltaTime)
{
    ShowFlowerMesh();
    if (FruitGlide.IsValid() && bHasCachedSeasonState && FruitGlide->Tick(CachedSeasonState.season_now, DeltaTime, FruitTexture) && FlowerMID)
    {
        FlowerMID->SetVectorParameterValue(TEXT("FruitPlaces"), FruitGlide->Places());
    }
}

void UTelperionTreeComponent::MakeShadowPieces(const FTelperionTreeDraft& Draft)
{
    ShadowPieceHidesAt.Reset();
    for (const FTelperionShadowPiece& Piece : Draft.ShadowPieces)
    {
        const int32 i = ShadowPieceHidesAt.Add(Piece.HidesAt);
        if (!ShadowPieces.IsValidIndex(i))
        {
            ShadowPieces.Add(MakeShadowPiece());
        }
    }
    for (int32 i = ShadowPieceHidesAt.Num(); i < ShadowPieces.Num(); ++i)
    {
        ShadowPieces[i]->SetStaticMesh(nullptr);
    }
}

UStaticMeshComponent* UTelperionTreeComponent::MakeShadowPiece()
{
    // Hidden from every raster pass, where the leaves themselves stand; rays meet it instead of them.
    UStaticMeshComponent* Piece = NewObject<UStaticMeshComponent>(
        GetOwner(), MakeUniqueObjectName(GetOwner(), UStaticMeshComponent::StaticClass(), TEXT("TelperionLeafRtProxyComp")));
    Piece->SetupAttachment(this);
    Piece->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    Piece->SetHiddenInGame(true);
    Piece->bHiddenInSceneCapture = true;
    Piece->bCastHiddenShadow = true;
    Piece->bAffectIndirectLightingWhileHidden = true;
    Piece->bAffectDistanceFieldLighting = false;
    Piece->bVisibleInRayTracing = true;
    Piece->CastShadow = true;
    Piece->bCastDynamicShadow = true;
    Piece->bCastStaticShadow = false;
    Piece->bEvaluateWorldPositionOffset = false;
    Piece->bEvaluateWorldPositionOffsetInRayTracing = false;
    if (LeafRtMID)
    {
        Piece->SetMaterial(0, LeafRtMID);
    }
    Piece->RegisterComponent();
    return Piece;
}

void UTelperionTreeComponent::ApplyShadowPieceVisibility()
{
    const bool bLeaves = !bHasCachedSeasonState ||
        (CachedSeasonState.leaf_keep > 0.05f && CachedSeasonState.leaf_scale > 0.05f);
    for (int32 i = 0; i < ShadowPieces.Num(); ++i)
    {
        const bool bShow = bLeaves && ShadowPieceHidesAt.IsValidIndex(i) && ShadowPieceHidesAt[i] > LeafPhase[0];
        // A piece is never drawn: these two hold it in the scene, whatever its visible flag says.
        ShadowPieces[i]->SetCastHiddenShadow(bShow);
        ShadowPieces[i]->SetAffectIndirectLightingWhileHidden(bShow);
    }
}

TArray<UStaticMeshComponent*> UTelperionTreeComponent::GetLeafShadowPieces() const
{
    TArray<UStaticMeshComponent*> Out;
    for (int32 i = 0; i < ShadowPieceHidesAt.Num(); ++i)
    {
        Out.Add(ShadowPieces[i]);
    }
    return Out;
}

UStaticMeshComponent* UTelperionTreeComponent::GetLeafRtProxyComponent() const
{
    return ShadowPieces.Num() > 0 ? ShadowPieces[0].Get() : nullptr;
}

UStaticMesh* UTelperionTreeComponent::GetLeafRtProxyMesh() const
{
    return ShadowPieces.Num() > 0 ? ShadowPieces[0]->GetStaticMesh() : nullptr;
}
