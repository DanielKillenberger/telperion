#include "TelperionMeshDraft.h"

#include "Engine/StaticMesh.h"
#include "PhysicsEngine/BodySetup.h"
#include "RenderUtils.h"

namespace
{
    void FillLevel(FStaticMeshLODResources& Dst, const FTelperionMeshLod& Src, const FTelperionMeshOptions& Options)
    {
        Dst.VertexBuffers.PositionVertexBuffer.Init(Src.Vertices);
        Dst.VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(true);
        FStaticMeshVertexBufferFlags Flags;
        // Only compact shared elements keep a CPU copy, so wood is never held twice.
        Flags.bNeedsCPUAccess = (Src.Vertices.Num() <= 4096);
        Flags.bUseBackwardsCompatibleF16TruncUVs = false;
        Dst.VertexBuffers.StaticMeshVertexBuffer.Init(
            Src.Vertices, FMath::Clamp(Options.NumUVChannels, 1, MAX_STATIC_TEXCOORDS), Flags);

        Dst.bHasColorVertexData = Options.bVertexColors;
        if (Options.bVertexColors)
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
        Dst.DepthOnlyNumTriangles = Src.Triangles();

        FStaticMeshSection& Section = Dst.Sections.AddDefaulted_GetRef();
        Section.MaterialIndex = 0;
        Section.FirstIndex = 0;
        Section.NumTriangles = Src.Triangles();
        Section.MinVertexIndex = MinVertIdx;
        Section.MaxVertexIndex = MaxVertIdx;
        Section.bEnableCollision = false;
        Section.bCastShadow = true;
        Section.bVisibleInRayTracing = true;
        Section.bAffectDistanceFieldLighting = false;
        Section.bForceOpaque = Options.bForceOpaqueRt;
    }
}

FTelperionMeshDraft::FTelperionMeshDraft(const TArray<FTelperionMeshLod>& Lods, const FTelperionMeshOptions& InOptions)
    : Options(InOptions)
{
    if (Lods.Num() == 0 || Lods[0].Vertices.Num() == 0 || Lods[0].Indices.Num() < 3)
    {
        return;
    }
    const int32 NumLods = FMath::Min(Lods.Num(), MAX_STATIC_MESH_LODS);
    RenderData = MakeUnique<FStaticMeshRenderData>();
    RenderData->AllocateLODResources(NumLods);
    for (int32 LodIdx = 0; LodIdx < NumLods; ++LodIdx)
    {
        FillLevel(RenderData->LODResources[LodIdx], Lods[LodIdx], Options);
        ScreenSizes.Add(Lods[LodIdx].ScreenSize * Options.PadScale);
        RenderData->ScreenSize[LodIdx].Default = ScreenSizes.Last();
    }

    if (Options.UnfoldedRadiusCm > 0.0f)
    {
        RenderData->Bounds = FBoxSphereBounds(
            FVector::ZeroVector, FVector(Options.UnfoldedRadiusCm), Options.UnfoldedRadiusCm);
        return;
    }
    FBox Box(ForceInit);
    for (const FStaticMeshBuildVertex& V : Lods[0].Vertices)
    {
        Box += FVector(V.Position);
    }
    RenderData->Bounds = FBoxSphereBounds(Box);
}

void FTelperionMeshDraft::AddRayTracing()
{
#if !WITH_EDITOR
    if (!IsRayTracingAllowed())
    {
        return;
    }
#endif
#if RHI_RAYTRACING
    const int32 NumLods = RenderData->LODResources.Num();
    auto Triangles = [this](int32 Lod) { return RenderData->LODResources[Lod].GetNumTriangles(); };
    if (Options.RayTracingMaxTriangles > 0 && NumLods > 1 && Triangles(0) > Options.RayTracingMaxTriangles)
    {
        int32 RtLod = NumLods - 1;
        for (int32 l = 1; l < NumLods; ++l)
        {
            if (Triangles(l) <= Options.RayTracingMaxTriangles)
            {
                RtLod = l;
                break;
            }
        }
        RenderData->RayTracingProxy = new FStaticMeshRayTracingProxy();
        RenderData->RayTracingProxy->bUsingRenderingLODs = false;
        RenderData->RayTracingProxy->LODVertexFactories = new FStaticMeshVertexFactoriesArray();
        RenderData->RayTracingProxy->LODVertexFactories->Emplace(GMaxRHIFeatureLevel);

        FStaticMeshLODResources& Src = RenderData->LODResources[RtLod];
        FStaticMeshRayTracingProxyLOD* Entry = new FStaticMeshRayTracingProxyLOD();
        Entry->bOwnsRayTracingGeometry = true;
        Entry->RayTracingGeometry = new FRayTracingGeometry();
        Entry->Sections = &Src.Sections;
        Entry->VertexBuffers = &Src.VertexBuffers;
        Entry->IndexBuffer = &Src.IndexBuffer;
        Entry->bOwnsBuffers = false;
        RenderData->RayTracingProxy->LODs.Add(Entry);
        return;
    }
#endif
    RenderData->InitializeRayTracingRepresentationFromRenderingLODs();
}

UStaticMesh* FTelperionMeshDraft::Commit(UObject* Outer, const TCHAR* Name)
{
    check(IsInGameThread());
    if (!Outer || !IsValid())
    {
        return nullptr;
    }
    UStaticMesh* Mesh = NewObject<UStaticMesh>(
        Outer, MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), Name), RF_Transient);
    Mesh->NeverStream = true;
    Mesh->bSupportRayTracing = true;

    FStaticMaterial Slot(nullptr, Options.SlotName);
    // Cooked games never fill this in, and texture streaming reports an unset one as an error.
    Slot.UVChannelData.bInitialized = true;
#if WITH_EDITORONLY_DATA
    Slot.ImportedMaterialSlotName = Options.SlotName;
    for (int32 LodIdx = 0; LodIdx < ScreenSizes.Num(); ++LodIdx)
    {
        FMeshSectionInfo Info(0);
        Info.bEnableCollision = false;
        Info.bCastShadow = true;
        Info.bVisibleInRayTracing = true;
        Info.bAffectDistanceFieldLighting = false;
        Info.bForceOpaque = Options.bForceOpaqueRt;
        Mesh->GetSectionInfoMap().Set(LodIdx, 0, Info);
    }
#endif
    Mesh->GetStaticMaterials().Add(Slot);

    AddRayTracing();
    Mesh->SetRenderData(MoveTemp(RenderData));
    Mesh->InitResources();
    // InitResources may reset the levels' screen sizes.
    if (FStaticMeshRenderData* Live = Mesh->GetRenderData())
    {
        for (int32 LodIdx = 0; LodIdx < ScreenSizes.Num(); ++LodIdx)
        {
            Live->ScreenSize[LodIdx].Default = ScreenSizes[LodIdx];
        }
    }
    if (Options.BoundsPadCm > 0.0f)
    {
        Mesh->SetPositiveBoundsExtension(FVector(Options.BoundsPadCm));
        Mesh->SetNegativeBoundsExtension(FVector(Options.BoundsPadCm));
    }
    Mesh->CalculateExtendedBounds();
    Mesh->CreateBodySetup();
    if (UBodySetup* BodySetup = Mesh->GetBodySetup())
    {
        BodySetup->InvalidatePhysicsData();
    }
    return Mesh;
}

bool CompactLod(
    const TArray<FStaticMeshBuildVertex>& Vertices,
    const TArray<uint32>& Indices,
    float ScreenSize,
    FTelperionMeshLod& OutLod)
{
    TArray<int32> Remap;
    Remap.Init(INDEX_NONE, Vertices.Num());
    OutLod.Vertices.Reset();
    OutLod.Indices.Reset(Indices.Num());
    OutLod.ScreenSize = ScreenSize;
    for (uint32 Old : Indices)
    {
        if (Old >= static_cast<uint32>(Vertices.Num()))
        {
            return false;
        }
        int32& New = Remap[Old];
        if (New == INDEX_NONE)
        {
            New = OutLod.Vertices.Add(Vertices[Old]);
        }
        OutLod.Indices.Add(static_cast<uint32>(New));
    }
    return OutLod.Indices.Num() >= 3;
}
