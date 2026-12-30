#pragma once

#include "TelperionFFIWrappers.h"
#include "TelperionMeshDraft.h"

/** What one leaf, flower or rachis mesh is built from. */
struct FTelperionElementSource
{
    TelperionElementView View{};
    TelperionElementLodView Levels{};
    /** Leaves only: the blade's frame and seat per vertex. */
    const float* Frames = nullptr;
    const float* Pivots = nullptr;
    uint64 MaterialHash = 0u;
    float LodPixelError = 1.0f;
    /** The share of a blade's card its outline covers. */
    float AlphaCoverage = 1.0f;
    /** Whether a mask cuts the outline out of the blade. */
    bool bMasked() const { return Frames && AlphaCoverage < 0.92f; }
    bool bSheathed = false;
    /** Flowers only: whether they set fruit, whose skin and scales need more of each vertex. */
    bool bFruit = false;
    /** A cone's scales: six floats a vertex, else null. */
    const float* Hinges = nullptr;
    /** An open flower's stalk, in cm. */
    float PedicelCm = 0.0f;
    /** The farthest any flower's stalk stands from its base, in that flower's own scale: a bud on a full stalk reaches far. */
    float StalkReachCm = 0.0f;
    /** How far the smallest one may fall, in its own scale (FTelperionTreeDraft::FallRoomCm). */
    float FallRoomCm = 0.0f;

    /** Covers all the mesh is built from: equal keys mean equal meshes, whatever tree asks. */
    uint64 Key() const;
    float RadiusM() const;
    /** The radius Unreal picks a detail level by: a leaf's or shoot's bounds with their room for the wind. */
    float MeasuredRadiusM(const FTelperionMeshLod& Finest) const;
};

/** The farthest any vertex of an element stands from its base. */
double ElementReachCm(const TelperionElementView& View);
/** The core's own levels, and for a masked broadleaf the blade quads past them. */
TArray<FTelperionMeshLod> BuildElementLods(const FTelperionElementSource& Source);
FTelperionMeshDraft DraftElement(const FTelperionElementSource& Source, const TArray<FTelperionMeshLod>& Lods);

/**
 * One triangle a petal and a flat stalk, for a level whose petals are two triangles each; any other stays as it is.
 * How far a petal's outline has moved, in centimetres.
 */
float ThinFarFlower(FTelperionMeshLod& Lod);
/**
 * What is left of a flower once its petals are gone. Every level keeps its corners and loses triangles alone, so the
 * mesh has the same box and changes its detail at the same distances.
 */
TArray<FTelperionMeshLod> WithoutPetals(TArray<FTelperionMeshLod> Lods);

/**
 * A rachis, folded on its seat like the core's element: the tube while the thickest
 * seat is six pixels wide, then ribbons of 8, 4 and 2 pieces as their chords allow.
 */
FTelperionMeshDraft DraftRachis(
    const FTelperionElementSource& Organ, const TelperionStalkParams& Stalks, float ThickestSeatM);
uint64 RachisKey(const FTelperionElementSource& Organ, const TelperionStalkParams& Stalks, float ThickestSeatM);

/** Two triangles per blade past the coarsest level, then half as many, twice the size. */
void AppendBladeQuads(const FTelperionElementSource& Source, float CoarsestDeviationM, TArray<FTelperionMeshLod>& Lods);

/** The screen size at which `DeviationM` stands `Pixels` high at 1080p on a mesh Unreal measures as `RadiusM`. */
inline float ScreenSizeAt(float RadiusM, float DeviationM, float Pixels)
{
    return (Pixels / 540.0f) * (RadiusM / DeviationM);
}
