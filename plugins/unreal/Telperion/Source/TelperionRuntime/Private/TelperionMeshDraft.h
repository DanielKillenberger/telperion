#pragma once

#include "CoreMinimal.h"
#include "StaticMeshResources.h"

/** One level of a static mesh, as plain vertices and triangles. */
struct FTelperionMeshLod
{
    TArray<FStaticMeshBuildVertex> Vertices;
    TArray<uint32> Indices;
    float ScreenSize = 1.0f;

    int32 Triangles() const { return Indices.Num() / 3; }
};

struct FTelperionMeshOptions
{
    FName SlotName = FName(TEXT("TelperionSlot0"));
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
};

/**
 * A static mesh's buffers, filled without a UObject so any thread may do it.
 * Commit turns them into a UStaticMesh, on the game thread only.
 */
struct FTelperionMeshDraft
{
    FTelperionMeshDraft() = default;
    FTelperionMeshDraft(const TArray<FTelperionMeshLod>& Lods, const FTelperionMeshOptions& InOptions);

    bool IsValid() const { return RenderData.IsValid(); }
    UStaticMesh* Commit(UObject* Outer, const TCHAR* Name);

private:
    void AddRayTracing();

    TUniquePtr<FStaticMeshRenderData> RenderData;
    FTelperionMeshOptions Options;
    TArray<float, TInlineAllocator<MAX_STATIC_MESH_LODS>> ScreenSizes;
};

/** Keeps the vertices the triangles name, renumbered in the order they are met. */
bool CompactLod(
    const TArray<FStaticMeshBuildVertex>& Vertices,
    const TArray<uint32>& Indices,
    float ScreenSize,
    FTelperionMeshLod& OutLod);
