#include "TelperionMeshDraft.h"

#include "Engine/StaticMesh.h"
#include "Misc/App.h"
#include "PhysicsEngine/BodySetup.h"
#include "RenderingThread.h"
#include "RenderUtils.h"
#include "RHICommandList.h"

namespace
{
    void AddSection(
        FStaticMeshLODResources& Dst, const FTelperionMeshLod& Src, int32 Material, int32 From, int32 To, bool bForceOpaque)
    {
        FStaticMeshSection& Section = Dst.Sections.AddDefaulted_GetRef();
        Section.MaterialIndex = Material;
        Section.FirstIndex = static_cast<uint32>(From);
        Section.NumTriangles = static_cast<uint32>(To - From) / 3u;
        Section.MinVertexIndex = TNumericLimits<uint32>::Max();
        Section.MaxVertexIndex = 0u;
        for (int32 i = From; i < To; ++i)
        {
            Section.MinVertexIndex = FMath::Min(Section.MinVertexIndex, Src.Indices[i]);
            Section.MaxVertexIndex = FMath::Max(Section.MaxVertexIndex, Src.Indices[i]);
        }
        Section.bEnableCollision = false;
        Section.bCastShadow = true;
        Section.bVisibleInRayTracing = true;
        Section.bAffectDistanceFieldLighting = false;
        Section.bForceOpaque = bForceOpaque;
    }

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

        const int32 First = FMath::Min(Src.SecondFrom, Src.Indices.Num());
        AddSection(Dst, Src, 0, 0, First, Options.bForceOpaqueRt);
        if (First < Src.Indices.Num())
        {
            AddSection(Dst, Src, 1, First, Src.Indices.Num(), Options.bForceOpaqueRt);
        }

        const EIndexBufferStride::Type Stride = Dst.Sections.Last().MaxVertexIndex > TNumericLimits<uint16>::Max()
            ? EIndexBufferStride::Force32Bit
            : EIndexBufferStride::Force16Bit;
        Dst.IndexBuffer.SetIndices(Src.Indices, Stride);
        // Unreal reads a list of its own for depth only where no material moves the vertices, as the wind here does.
        Dst.bHasDepthOnlyIndices = false;
        Dst.DepthOnlyNumTriangles = 0;
    }

    /** The buffers FStaticMeshLODResources::InitResources would make. */
    template <typename TDo>
    void ForEachBuffer(FStaticMeshLODResources& Level, TDo&& Do)
    {
        Do(Level.IndexBuffer);
        Do(Level.VertexBuffers.StaticMeshVertexBuffer);
        Do(Level.VertexBuffers.PositionVertexBuffer);
        if (Level.bHasColorVertexData)
        {
            Do(Level.VertexBuffers.ColorVertexBuffer);
        }
    }
}

FTelperionMeshBuffers::FTelperionMeshBuffers() = default;

FTelperionMeshBuffers::~FTelperionMeshBuffers()
{
    if (!Upload)
    {
        return;
    }
    // A recorded list must run, and its buffers go where the renderer keeps them.
    ENQUEUE_RENDER_COMMAND(TelperionDropMesh)([List = Upload, Gone = Data.Release()](FRHICommandListImmediate& Now)
    {
        Now.QueueAsyncCommandListSubmit(List);
        for (FStaticMeshLODResources& Level : Gone->LODResources)
        {
            ForEachBuffer(Level, [](FRenderResource& Buffer) { Buffer.ReleaseResource(); });
        }
        delete Gone;
    });
}

FTelperionMeshDraft::FTelperionMeshDraft(const TArray<FTelperionMeshLod>& Lods, const FTelperionMeshOptions& InOptions)
    : Options(InOptions)
{
    if (Lods.Num() == 0 || Lods[0].Vertices.Num() == 0 || Lods[0].Indices.Num() < 3)
    {
        return;
    }
    const int32 NumLods = FMath::Min(Lods.Num(), MAX_STATIC_MESH_LODS);
    Buffers = MakeUnique<FTelperionMeshBuffers>();
    Buffers->Data = MakeUnique<FStaticMeshRenderData>();
    FStaticMeshRenderData* RenderData = Buffers->Data.Get();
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

void FTelperionMeshDraft::Upload()
{
    if (!Buffers || Buffers->Upload || IsInGameThread() || !FApp::CanEverRender() || !GRHISupportsMultithreadedResources)
    {
        return;
    }
    TRACE_CPUPROFILER_EVENT_SCOPE(TelperionUpload);
    // As Unreal streams a mesh's levels (StaticMeshUpdate.cpp). InitResources skips the buffers made here.
    FRHICommandList* List = new FRHICommandList();
    List->SwitchPipeline(ERHIPipeline::Graphics);
    for (FStaticMeshLODResources& Level : Buffers->Data->LODResources)
    {
        ForEachBuffer(Level, [List](FRenderResource& Buffer)
        {
            Buffer.SetOwnerName(FName(TEXT("TelperionTree")));
            Buffer.InitResource(*List);
        });
    }
    List->FinishRecording();
    Buffers->Upload = List;
}

void FTelperionMeshDraft::AddRayTracing(FStaticMeshRenderData& Data)
{
#if !WITH_EDITOR
    if (!IsRayTracingAllowed())
    {
        return;
    }
#endif
#if RHI_RAYTRACING
    const int32 NumLods = Data.LODResources.Num();
    auto Triangles = [&Data](int32 Lod) { return Data.LODResources[Lod].GetNumTriangles(); };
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
        Data.RayTracingProxy = new FStaticMeshRayTracingProxy();
        Data.RayTracingProxy->bUsingRenderingLODs = false;
        Data.RayTracingProxy->LODVertexFactories = new FStaticMeshVertexFactoriesArray();
        Data.RayTracingProxy->LODVertexFactories->Emplace(GMaxRHIFeatureLevel);

        FStaticMeshLODResources& Src = Data.LODResources[RtLod];
        FStaticMeshRayTracingProxyLOD* Entry = new FStaticMeshRayTracingProxyLOD();
        Entry->bOwnsRayTracingGeometry = true;
        Entry->RayTracingGeometry = new FRayTracingGeometry();
        Entry->Sections = &Src.Sections;
        Entry->VertexBuffers = &Src.VertexBuffers;
        Entry->IndexBuffer = &Src.IndexBuffer;
        Entry->bOwnsBuffers = false;
        // The level's own buffers are always there, so wood that bends in the wind can bend here too.
        Entry->bBuffersInlined = true;
        Data.RayTracingProxy->LODs.Add(Entry);
        return;
    }
#endif
    Data.InitializeRayTracingRepresentationFromRenderingLODs();
}

UStaticMesh* FTelperionMeshDraft::Commit(UObject* Outer, const TCHAR* Name)
{
    check(IsInGameThread());
    if (!Outer || !IsValid())
    {
        return nullptr;
    }
    const TUniquePtr<FTelperionMeshBuffers> Taken = MoveTemp(Buffers);
    if (FRHICommandList* List = Taken->Upload)
    {
        Taken->Upload = nullptr;
        ENQUEUE_RENDER_COMMAND(TelperionUploadMesh)([List](FRHICommandListImmediate& Now)
        {
            Now.QueueAsyncCommandListSubmit(List);
        });
    }
    UStaticMesh* Mesh = NewObject<UStaticMesh>(
        Outer, MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), Name), RF_Transient);
    Mesh->NeverStream = true;
    Mesh->bSupportRayTracing = true;

    for (const FName& SlotName : { Options.SlotName, Options.SecondSlotName })
    {
        if (SlotName.IsNone())
        {
            continue;
        }
        FStaticMaterial Slot(nullptr, SlotName);
        // Cooked games never fill this in, and texture streaming reports an unset one as an error.
        Slot.UVChannelData.bInitialized = true;
#if WITH_EDITORONLY_DATA
        Slot.ImportedMaterialSlotName = SlotName;
#endif
        Mesh->GetStaticMaterials().Add(Slot);
    }
#if WITH_EDITORONLY_DATA
    for (int32 LodIdx = 0; LodIdx < ScreenSizes.Num(); ++LodIdx)
    {
        for (int32 Section = 0; Section < Taken->Data->LODResources[LodIdx].Sections.Num(); ++Section)
        {
            FMeshSectionInfo Info(Section);
            Info.bEnableCollision = false;
            Info.bCastShadow = true;
            Info.bVisibleInRayTracing = true;
            Info.bAffectDistanceFieldLighting = false;
            Info.bForceOpaque = Options.bForceOpaqueRt;
            Mesh->GetSectionInfoMap().Set(LodIdx, Section, Info);
        }
    }
#endif

    AddRayTracing(*Taken->Data);
    Mesh->SetRenderData(MoveTemp(Taken->Data));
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
