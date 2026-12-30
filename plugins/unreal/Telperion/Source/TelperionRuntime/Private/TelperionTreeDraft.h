#pragma once

#include "ProceduralMeshComponent.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionElementDraft.h"
#include "TelperionFruit.h"
#include "TelperionGrowthTransition.h"

/** The coarsest leaf level, as the merged shadow pieces repeat it. */
struct FTelperionLeafCard
{
    TArray<FVector3f> Position;
    TArray<FVector3f> Normal;
    TArray<FVector2f> UV;
    TArray<uint32> Indices;

    static TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> FromLod(const FTelperionMeshLod& Lod);
    static TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> FromMesh(const UStaticMesh* Mesh);
};

/** Everything a draft reads of the component, copied so a worker never reads the component. */
struct FTelperionDraftSettings
{
    int32 Seed = 0;
    float LodPixelError = 1.0f;
    /** The time of year the fruit is first laid for. */
    double SeasonNow = 0.0;
    bool bStaticWood = true;
    bool bCoarseWood = true;
    bool bShadowPieces = false;
    /** Rays cast the shadows, so the wood they meet has to be the wood that is drawn. A year grown before a switch still fits. */
    bool bRayTracedShadows = false;
    bool bCpuPose = false;
    /** Its limbs are twigs that fall to the ground, each by itself. */
    bool bTwigs = false;
    /** The override meshes that stand in for the elements. Compared, never followed: a worker holds them too. */
    const UStaticMesh* OwnLeafMesh = nullptr;
    const UStaticMesh* OwnFlowerMesh = nullptr;
    /** How far the override leaf reaches from its own origin. */
    double OwnLeafReachCm = 0.0;
    /** The meshes the component already holds: an element of the same key is not built again. */
    uint64 LeafKey = 0u;
    uint64 FlowerKey = 0u;
    uint64 RachisKey = 0u;
    TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> LeafCard;

    /** The component will hold the meshes of `Before` once that draft is committed. */
    void HoldMeshesOf(const struct FTelperionTreeDraft& Before);
    /** The draft is for a component that has none yet. */
    void HoldNoMeshes();

    /** The same for a mesh of twigs that fall. Merged shadows would stay where those hung. */
    FTelperionDraftSettings ForTwigs() const
    {
        FTelperionDraftSettings Out = *this;
        Out.bTwigs = true;
        Out.bShadowPieces = false;
        return Out;
    }

    /** Whether a draft made for `Other` still fits a component that now asks for these. */
    bool Fits(const FTelperionDraftSettings& Other) const
    {
        return bStaticWood == Other.bStaticWood && bCoarseWood == Other.bCoarseWood &&
            bShadowPieces == Other.bShadowPieces && bCpuPose == Other.bCpuPose && bTwigs == Other.bTwigs &&
            LodPixelError == Other.LodPixelError &&
            OwnLeafMesh == Other.OwnLeafMesh && OwnFlowerMesh == Other.OwnFlowerMesh &&
            LeafKey == Other.LeafKey && FlowerKey == Other.FlowerKey && RachisKey == Other.RachisKey;
    }
};

struct FTelperionWoodVertex
{
    float Pos[3];
    float Normal[3];
    uint32 LimbId;
};

/** A leaf or flower as the CPU fallback poses it. */
struct FTelperionFoliageItem
{
    float Pivot[3];
    FTransform RestUETransform;
    uint32 LimbId;
    /** A leaf's draw against leaf_keep, or a flower's opening draw. */
    float SeasonDraw = 0.0f;
    /** The colouring clock at which a leaf falls; infinity for one that stays. */
    float FallsAt = TNumericLimits<float>::Max();
    bool bIsFlower = false;
};

/** The wood, or the cut wood, as the procedural mesh component takes it. */
struct FTelperionProceduralWood
{
    TArray<FVector> Positions;
    TArray<FVector> Normals;
    TArray<FVector2D> UV0;
    TArray<FVector2D> UV1;
    TArray<FVector2D> UV2;
    /** Cut wood only. */
    TArray<FVector2D> UV3;
    TArray<FLinearColor> Colors;
    TArray<FProcMeshTangent> Tangents;
    TArray<int32> Indices;
};

/** The core's foliage with every sidecar a draft packs: the leaves first, then the organs. */
struct FTelperionFoliageSource
{
    TelperionFoliageView View{};
    TelperionFoliageAttributesView Attrs{};
    TelperionOrganSeatView Seats{};
    TelperionStalkParams Stalks{};
    const float* OpeningDraws = nullptr;
    const float* FallClocks = nullptr;

    bool Read(const TelperionMesh* Mesh);
    float Sky(uint32 i) const { return Attrs.sky_visibility ? Attrs.sky_visibility[i] : 1.0f; }
};

struct FTelperionInstances
{
    TArray<FTransform> Transforms;
    TArray<float> CustomData;
};

struct FTelperionElementDraft
{
    FTelperionMeshDraft Mesh;
    uint64 Key = 0u;
};

/** A share of the crown's shadow, hidden once the colouring clock reaches HidesAt. */
struct FTelperionShadowPiece
{
    FTelperionMeshDraft Mesh;
    float HidesAt = TNumericLimits<float>::Max();
};

/**
 * A tree's mesh marshalled for Unreal without touching a UObject: all that is left is
 * the commit. The component keeps the committed draft for the rest geometry in it.
 */
struct FTelperionTreeDraft
{
    /** What the atlases are made from, or those another tree already made. */
    FTelperionAtlasMaps BarkMaps;
    FTelperionAtlasMaps LeafMaps;
    float LeafAlphaCoverage = 1.0f;

    FTelperionMeshDraft Wood;
    FTelperionProceduralWood ProceduralWood;
    TArray<FTelperionWoodVertex> RestWood;
    /** The wood cuts laid bare: what their material reads of it, empty on a tree never cut. */
    TArray<FLinearColor> CutRows;
    FTelperionProceduralWood ProceduralCuts;
    TArray<FTelperionWoodVertex> RestCuts;
    FBox WoodBounds = FBox(ForceInit);
    /** How far a twig may fall from where it was built: the card culls by bounds that hold it all the way. */
    float FallRoomCm = 0.0f;

    FTelperionElementDraft LeafElement;
    FTelperionElementDraft FlowerElement;
    FTelperionElementDraft RachisElement;
    /** The flower's mesh without petals, on a tree that bears fruit. FlowerElement's key is its too. */
    FTelperionMeshDraft FruitMesh;
    TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> LeafCard;

    FTelperionInstances Leaves;
    FTelperionInstances Flowers;
    FTelperionInstances Rachises;
    FTelperionFruitDraft Fruit;
    TArray<FTelperionShadowPiece> ShadowPieces;
    TArray<FTelperionFoliageItem> RestLeaves;
    TArray<FTelperionFoliageItem> RestFlowers;
    /** The farthest any blade or petal stands from its own base: what a collider keeps clear of the wood. */
    float BladeReachCm = 0.0f;

    /** Fills the draft on the calling thread. False when the mesh lacks a view it needs. */
    bool Fill(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings,
        FTelperionGrowthTransition* Transition, uint32 LimbCount);
    /** Sends what is large of it to the card, from the worker that filled it. */
    void Upload();

private:
    void FillWood(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings, bool bGrowth);
    bool FillFoliage(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings,
        FTelperionGrowthTransition* Transition, uint32 LimbCount);
    /** Returns the clock at which each leaf it kept falls. */
    TArray<float> FillLeaves(const FTelperionFoliageSource& Source, const FTelperionDraftSettings& Settings,
        double ReachCm, FTelperionGrowthTransition* Transition);
    void FillOrgans(const FTelperionFoliageSource& Source, const FTelperionDraftSettings& Settings,
        double ReachCm, float& OutThickestSeatM, float& OutStalkReachCm);
    void FillLeafElement(const FTelperionElementSource& Leaf, const FTelperionDraftSettings& Settings);
    void FillOrganElements(FTelperionElementSource Organ, const TelperionStalkParams& Stalks,
        const FTelperionDraftSettings& Settings, float ThickestSeatM, float StalkReachCm);
};

/** A flower's custom data floats; a leaf's are FTelperionGrowthTransition::Pack's. */
constexpr int32 TelperionLeafFloats = 10;
constexpr int32 TelperionFlowerFloats = 8;

/**
 * The crown's shadow merged for ray tracing, in pieces of equal leaf count over the
 * leaves' fall clocks. Each hides at its middle leaf's clock, so the shadow thins with
 * the crown; the leaves that stay on share one piece that never hides, the first.
 */
TArray<FTelperionShadowPiece> BuildShadowPieces(
    const FTelperionLeafCard& Card, const TArray<FTransform>& Leaves, const TArray<float>& FallClocks,
    float AlphaCoverage);
