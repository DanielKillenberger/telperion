#include "TelperionTreeDraft.h"

#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"

namespace
{
    FTelperionElementSource LeafSource(const TelperionMesh* Mesh, float LodPixelError, float AlphaCoverage)
    {
        FTelperionElementSource Out;
        telperion_mesh_leaf_element(Mesh, &Out.View);
        telperion_mesh_leaf_element_lods(Mesh, &Out.Levels);
        Out.Frames = telperion_mesh_leaf_frames(Mesh);
        Out.Pivots = telperion_mesh_leaf_pivots(Mesh);
        Out.LodPixelError = LodPixelError;
        Out.AlphaCoverage = AlphaCoverage;
        float Variation[2]{};
        telperion_mesh_blade_variation(Mesh, Variation);
        Out.bSheathed = Variation[0] > 0.0f;
        TelperionUnifiedMaterialParams Material{};
        telperion_mesh_material_params(Mesh, &Material);
        Out.MaterialHash = Material.leaf_param_hash;
        return Out;
    }

    FTelperionElementSource OrganSource(const TelperionMesh* Mesh, float LodPixelError, bool bFruit)
    {
        FTelperionElementSource Out;
        Out.bFruit = bFruit;
        telperion_mesh_organ_element(Mesh, &Out.View);
        telperion_mesh_organ_element_lods(Mesh, &Out.Levels);
        Out.Hinges = telperion_mesh_organ_hinges(Mesh);
        Out.LodPixelError = LodPixelError;
        return Out;
    }

    FTelperionFoliageItem RestItem(const TelperionFoliageInstance& Inst, const FTransform& Transform)
    {
        FTelperionFoliageItem Item;
        FMemory::Memcpy(Item.Pivot, Inst.transform + 12, sizeof(Item.Pivot));
        Item.RestUETransform = Transform;
        Item.LimbId = Inst.limb_id;
        return Item;
    }

    /** A stable draw in [0, 1] per leaf for the CPU fallback, as the ISM's own random is on the GPU. */
    float LeafDraw(uint32 Index, int32 Seed)
    {
        const uint32 Hash = (Index ^ static_cast<uint32>(Seed * 747796405u + 2891336453u)) * 277803737u;
        return static_cast<float>((Hash >> 8) & 0x00FFFFFFu) / 16777215.0f;
    }

    /** `RoomCm` in the scale of the smallest of these, which has to fall as far as the largest. */
    float RoomOf(const FTelperionInstances& Instances, float RoomCm)
    {
        if (RoomCm <= 0.0f)
        {
            return 0.0f;
        }
        double Smallest = 1.0;
        for (const FTransform& At : Instances.Transforms)
        {
            Smallest = FMath::Min(Smallest, At.GetMinimumAxisScale());
        }
        return RoomCm / static_cast<float>(FMath::Max(Smallest, 0.01));
    }

    /**
     * A flower's or rachis's row: it moves with the wood at its seat (TelperionDefaultMaterials.cpp). On a tree that
     * bears fruit the share of its stalk is a matter of the day, and it is told which organ it is instead.
     */
    void PackOrgan(TArray<float>& Out, const FTelperionFoliageSource& Source, uint32 Organ, float Sky, float Draw, float RadiusM, bool bFruit)
    {
        const float* Seat = Source.Seats.seats + 4 * Organ;
        const FVector At = TelperionCoords::PositionToUE(Seat);
        Out.Append({ static_cast<float>(Source.Seats.limb_ids[Organ]), static_cast<float>(At.X),
            static_cast<float>(At.Y), static_cast<float>(At.Z), Sky, Draw, bFruit ? static_cast<float>(Organ) : Seat[3], RadiusM });
    }
}

bool FTelperionFoliageSource::Read(const TelperionMesh* Mesh)
{
    uint32 Draws = 0u, Clocks = 0u;
    if (telperion_mesh_foliage(Mesh, &View) != TELPERION_OK ||
        telperion_mesh_organ_seats(Mesh, &Seats) != TELPERION_OK ||
        telperion_mesh_stalk_params(Mesh, &Stalks) != TELPERION_OK ||
        telperion_mesh_leaf_fall_clocks(Mesh, &FallClocks, &Clocks) != TELPERION_OK)
    {
        return false;
    }
    if (telperion_mesh_foliage_attributes(Mesh, &Attrs) != TELPERION_OK || Attrs.total_count != View.total_count)
    {
        Attrs.sky_visibility = nullptr;
    }
    if (telperion_mesh_organ_opening_draws(Mesh, &OpeningDraws, &Draws) != TELPERION_OK || Draws != View.organ_count)
    {
        OpeningDraws = nullptr;
    }
    return Seats.organ_count == View.organ_count && Clocks == View.leaf_count;
}

TArray<float> FTelperionTreeDraft::FillLeaves(const FTelperionFoliageSource& Source,
    const FTelperionDraftSettings& Settings, double ReachCm, FTelperionGrowthTransition* Transition)
{
    TArray<float> FallClocks;
    const int32 Count = static_cast<int32>(Source.View.leaf_count);
    FallClocks.Reserve(Count);
    Leaves.Transforms.Reserve(Count);
    Leaves.CustomData.Reserve(Count * TelperionLeafFloats);
    for (uint32 i = 0u; i < Source.View.leaf_count; ++i)
    {
        const TelperionFoliageInstance& Inst = Source.View.instances[i];
        const FTransform Rest = TelperionCoords::MatrixToUETransform(Inst.transform);
        BladeReachCm = FMath::Max(BladeReachCm, static_cast<float>(ReachCm * Rest.GetMaximumAxisScale()));
        Leaves.Transforms.Add(Rest);
        FallClocks.Add(Source.FallClocks[i]);
        const FTelperionGrowthTransition::FLeaf Leaf{
            Rest, Inst.limb_id, Source.Sky(i), FTelperionGrowthTransition::AxisOf(Inst) };
        if (Transition)
        {
            Transition->Match(Leaves.CustomData, i, Leaf);
        }
        else
        {
            FTelperionGrowthTransition::Pack(Leaves.CustomData, Leaf, 0.0f, FVector::ZeroVector);
        }
        if (Settings.bCpuPose)
        {
            FTelperionFoliageItem& Item = RestLeaves.Add_GetRef(RestItem(Inst, Rest));
            Item.SeasonDraw = LeafDraw(static_cast<uint32>(RestLeaves.Num() - 1), Settings.Seed);
            Item.FallsAt = Source.FallClocks[i];
        }
    }
    return FallClocks;
}

void FTelperionTreeDraft::FillOrgans(const FTelperionFoliageSource& Source, const FTelperionDraftSettings& Settings,
    double ReachCm, float& OutThickestSeatM, float& OutStalkReachCm)
{
    const bool bFruit = Fruit.Fruit.IsValid() && Fruit.Fruit->Bears();
    for (uint32 o = 0u; o < Source.View.organ_count; ++o)
    {
        const uint32 i = Source.View.leaf_count + o;
        const TelperionFoliageInstance& Inst = Source.View.instances[i];
        const FTransform Rest = TelperionCoords::MatrixToUETransform(Inst.transform);
        const float Draw = Source.OpeningDraws ? Source.OpeningDraws[o] : -2.0f;
        if (Draw >= -1.5f && Draw < -0.5f)
        {
            if (Source.Stalks.rachis_m <= 0.0f)
            {
                continue; // It only marks where a forked cluster is seated.
            }
            // The core scales a rachis's placement by the wood's radius at its seat.
            const float RadiusM = static_cast<float>(Rest.GetMaximumAxisScale());
            OutThickestSeatM = FMath::Max(OutThickestSeatM, RadiusM);
            Rachises.Transforms.Add(FTransform(Rest.GetRotation(), Rest.GetLocation()));
            PackOrgan(Rachises.CustomData, Source, o, Source.Sky(i), Draw, RadiusM, bFruit);
            continue;
        }
        BladeReachCm = FMath::Max(BladeReachCm, static_cast<float>(ReachCm * Rest.GetMaximumAxisScale()));
        // The material draws a stalk at its own length, however small the flower on it.
        OutStalkReachCm = FMath::Max(OutStalkReachCm, Source.Stalks.pedicel_m * TelperionCoords::MetersToCm *
            Source.Seats.seats[4 * o + 3] / FMath::Max(static_cast<float>(Rest.GetMinimumAxisScale()), 1e-4f));
        Flowers.Transforms.Add(Rest);
        PackOrgan(Flowers.CustomData, Source, o, Source.Sky(i), Draw, Source.Stalks.forked, bFruit);
        if (Settings.bCpuPose)
        {
            FTelperionFoliageItem& Item = RestFlowers.Add_GetRef(RestItem(Inst, Rest));
            Item.SeasonDraw = Draw;
            Item.bIsFlower = true;
        }
    }
}

void FTelperionDraftSettings::HoldMeshesOf(const FTelperionTreeDraft& Before)
{
    LeafKey = Before.LeafElement.Key;
    FlowerKey = Before.FlowerElement.Key;
    RachisKey = Before.RachisElement.Key;
    if (!OwnLeafMesh)
    {
        LeafCard = Before.LeafCard;
    }
}

void FTelperionDraftSettings::HoldNoMeshes()
{
    LeafKey = FlowerKey = RachisKey = 0u;
    if (!OwnLeafMesh)
    {
        LeafCard.Reset();
    }
}

void FTelperionTreeDraft::FillLeafElement(const FTelperionElementSource& Leaf, const FTelperionDraftSettings& Settings)
{
    LeafCard = Settings.LeafCard;
    LeafElement.Key = Settings.OwnLeafMesh ? 0u : Leaf.Key();
    if (LeafElement.Key != 0u && LeafElement.Key != Settings.LeafKey)
    {
        const TArray<FTelperionMeshLod> Lods = BuildElementLods(Leaf);
        LeafElement.Mesh = DraftElement(Leaf, Lods);
        LeafCard = Lods.Num() > 0 ? FTelperionLeafCard::FromLod(Lods.Last()) : nullptr;
    }
}

void FTelperionTreeDraft::FillOrganElements(FTelperionElementSource Organ, const TelperionStalkParams& Stalks,
    const FTelperionDraftSettings& Settings, float ThickestSeatM, float StalkReachCm)
{
    Organ.PedicelCm = Stalks.pedicel_m * TelperionCoords::MetersToCm;
    // To the next whole centimetre, so trees of one species share a mesh.
    Organ.StalkReachCm = FMath::CeilToFloat(StalkReachCm);
    FlowerElement.Key = Settings.OwnFlowerMesh || Organ.View.vertex_count == 0u ? 0u : Organ.Key();
    if (FlowerElement.Key != 0u && FlowerElement.Key != Settings.FlowerKey)
    {
        TArray<FTelperionMeshLod> Lods = BuildElementLods(Organ);
        FlowerElement.Mesh = DraftElement(Organ, Lods);
        if (Organ.bFruit && !Organ.Hinges)
        {
            FruitMesh = DraftElement(Organ, WithoutPetals(MoveTemp(Lods)));
        }
    }
    if (Rachises.Transforms.Num() == 0)
    {
        return;
    }
    RachisElement.Key = RachisKey(Organ, Stalks, ThickestSeatM);
    if (RachisElement.Key != Settings.RachisKey)
    {
        RachisElement.Mesh = DraftRachis(Organ, Stalks, ThickestSeatM);
    }
}

bool FTelperionTreeDraft::FillFoliage(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings,
    FTelperionGrowthTransition* Transition, uint32 LimbCount)
{
    FTelperionFoliageSource Source;
    if (!Source.Read(Mesh))
    {
        return false;
    }
    FTelperionElementSource Leaf = LeafSource(Mesh, Settings.LodPixelError, LeafAlphaCoverage);
    Fruit.Fruit = FTelperionFruit::Of(Mesh);
    const bool bFruit = Fruit.Fruit.IsValid() && Fruit.Fruit->Bears();
    if (Fruit.Fruit && !Settings.bCpuPose)
    {
        Fruit.Season = Settings.SeasonNow;
        Fruit.Texels = Fruit.Fruit->Lay(Fruit.Season);
        if (!Fruit.Texels)
        {
            return false;
        }
    }
    FTelperionElementSource Organ = OrganSource(Mesh, Settings.LodPixelError, bFruit);
    const double LeafReachCm = Settings.OwnLeafMesh ? Settings.OwnLeafReachCm : ElementReachCm(Leaf.View);
    const TArray<float> FallClocks = FillLeaves(Source, Settings, LeafReachCm, Transition);
    float ThickestSeatM = 0.0f, StalkReachCm = 0.0f;
    FillOrgans(Source, Settings, ElementReachCm(Organ.View), ThickestSeatM, StalkReachCm);
    if (bFruit)
    {
        // It swings about its seat with the season, as far as its stalks are long.
        StalkReachCm = 2.0f * (StalkReachCm + Source.Stalks.rachis_m * TelperionCoords::MetersToCm);
    }

    Leaf.FallRoomCm = RoomOf(Leaves, FallRoomCm);
    Organ.FallRoomCm = RoomOf(Flowers, FallRoomCm);
    FillLeafElement(Leaf, Settings);
    FillOrganElements(Organ, Source.Stalks, Settings, ThickestSeatM, StalkReachCm);
    if (Settings.bShadowPieces && LeafCard && Leaves.Transforms.Num() > 64)
    {
        ShadowPieces = BuildShadowPieces(*LeafCard, Leaves.Transforms, FallClocks, LeafAlphaCoverage);
    }
    if (Transition)
    {
        // Last year's leaves close behind this year's, and cast no merged shadow.
        Transition->Shed(Leaves.Transforms, Leaves.CustomData, LimbCount);
    }
    return true;
}

bool FTelperionTreeDraft::Fill(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings,
    FTelperionGrowthTransition* Transition, uint32 LimbCount)
{
    TelperionUnifiedMaterialParams Material{};
    if (telperion_mesh_material_params(Mesh, &Material) != TELPERION_OK)
    {
        return false;
    }
    BarkMaps = FTelperionDefaultMaterials::BakeBarkMapsOnce(Mesh, Material.bark_param_hash);
    LeafMaps = FTelperionDefaultMaterials::BakeLeafMapsOnce(Mesh, Material.leaf_param_hash, LeafAlphaCoverage);
    FillWood(Mesh, Settings, Transition != nullptr);
    return FillFoliage(Mesh, Settings, Transition, LimbCount);
}
