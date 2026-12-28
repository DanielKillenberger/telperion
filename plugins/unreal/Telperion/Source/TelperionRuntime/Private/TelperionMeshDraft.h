#pragma once

#include "CoreMinimal.h"
#include "StaticMeshResources.h"

/** One level of a static mesh, as plain vertices and triangles. */
struct FTelperionMeshLod
{
    TArray<FStaticMeshBuildVertex> Vertices;
    TArray<uint32> Indices;
    /** The first index the second material draws; none when unset. */
    int32 SecondFrom = MAX_int32;
    float ScreenSize = 1.0f;

    int32 Triangles() const { return Indices.Num() / 3; }
};

struct FTelperionMeshOptions
{
    FName SlotName = FName(TEXT("TelperionSlot0"));
    /** A second material, for what lies past a level's SecondFrom. */
    FName SecondSlotName;
    int32 NumUVChannels = 1;
    bool bVertexColors = false;
    bool bForceOpaqueRt = false;
    /** Ray tracing takes the first level at or under this many triangles (0: every level its own). */
    int32 RayTracingMaxTriangles = 0;
    /** How far the material may carry a vertex past the mesh's own box, in the mesh's cm. */
    float BoundsPadCm = 0.0f;
    /** How much larger the padded bounds are than the element whose detail the levels' screen sizes are meant for. */
    float PadScale = 1.0f;
    /** The sphere the level choice measures by, for a mesh the material unfolds from its origin. */
    float UnfoldedRadiusCm = 0.0f;

    /** Lets the material carry a mesh of this extent so much farther, each level drawn as far away as before. */
    void LeaveRoom(const FVector& Extent, float RoomCm)
    {
        const double Before = UnfoldedRadiusCm > 0.0f ? UnfoldedRadiusCm : (Extent + FVector(BoundsPadCm)).Size();
        if (RoomCm <= 0.0f || Before <= 0.0)
        {
            return;
        }
        BoundsPadCm += RoomCm;
        PadScale *= static_cast<float>((UnfoldedRadiusCm > 0.0f ? Before + UE_SQRT_3 * RoomCm : (Extent + FVector(BoundsPadCm)).Size()) / Before);
    }
};

/** A mesh's data for the renderer, and the commands that bring it to the card once a worker has recorded them. */
struct FTelperionMeshBuffers
{
    TUniquePtr<FStaticMeshRenderData> Data;
    FRHICommandList* Upload = nullptr;

    FTelperionMeshBuffers();
    /** What was uploaded and never drawn is given back on the render thread. */
    ~FTelperionMeshBuffers();
    FTelperionMeshBuffers(const FTelperionMeshBuffers&) = delete;
    FTelperionMeshBuffers& operator=(const FTelperionMeshBuffers&) = delete;
};

/**
 * A static mesh's buffers, filled without a UObject so any thread may do it.
 * Commit turns them into a UStaticMesh, on the game thread only.
 */
struct FTelperionMeshDraft
{
    FTelperionMeshDraft() = default;
    FTelperionMeshDraft(const TArray<FTelperionMeshLod>& Lods, const FTelperionMeshOptions& InOptions);

    bool IsValid() const { return Buffers.IsValid(); }
    /**
     * On a worker, once the draft is filled: makes the buffers on the card, which for a big tree takes the render
     * thread many frames' time. Does nothing where the renderer cannot; Commit then leaves it to the render thread.
     */
    void Upload();
    UStaticMesh* Commit(UObject* Outer, const TCHAR* Name);

private:
    void AddRayTracing(FStaticMeshRenderData& Data);

    TUniquePtr<FTelperionMeshBuffers> Buffers;
    FTelperionMeshOptions Options;
    TArray<float, TInlineAllocator<MAX_STATIC_MESH_LODS>> ScreenSizes;
};
