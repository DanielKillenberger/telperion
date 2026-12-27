// Parameters by name: a tree changed by them, and grown again from the family it hands out.
#include "TelperionCheckStage.h"

#include "Engine/GameInstance.h"
#include "Misc/CoreMisc.h"
#include "TelperionSubsystem.h"

namespace
{
    /** The wood, bit for bit, and how many leaves and flowers it carries. */
    uint32 GrownCrc(const UTelperionTreeComponent& Tree)
    {
        TelperionWoodView Wood{};
        TelperionFoliageView Foliage{};
        if (telperion_mesh_wood(Tree.GetTelperionMesh(), &Wood) != TELPERION_OK ||
            telperion_mesh_foliage(Tree.GetTelperionMesh(), &Foliage) != TELPERION_OK)
        {
            return 0u;
        }
        const uint32 Crc = FCrc::MemCrc32(Wood.positions, Wood.vertex_count * 3u * sizeof(float));
        return FCrc::MemCrc32(Foliage.instances, Foliage.total_count * sizeof(TelperionFoliageInstance), Crc);
    }

    /** ChangeParameters where it must refuse: the engine ends a run that logged an error as a failed one. */
    bool Refuses(UTelperionTreeComponent& Tree, const TMap<FString, double>& Rows)
    {
        FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion off"), *GLog);
        const bool bChanged = Tree.ChangeParameters(Rows);
        FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion log"), *GLog);
        return !bChanged;
    }
}

void CheckFamilies(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
{
    UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
    UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, [](UTelperionTreeComponent& Fresh) { Fresh.bAutoGenerateOnBeginPlay = false; });
    Stage.Check(Twin.GetFamilyJson().IsEmpty() && Refuses(Twin, { { TEXT("/canopy/scatter"), 40.0 } }), TEXT("without a tree there is no family to change"));

    Stage.Check(Twin.InitializeEmptySession(TEXT("silver-birch"), Specimen.Seed, 30) && Twin.GetFamilyJson().IsEmpty(),
        TEXT("nor before the first year is shown"));

    const uint32 Planted = GrownCrc(Tree);
    Stage.Check(Planted != 0u && Twin.LoadFamilyJson(Tree.GetFamilyJson()) && Twin.Seed == Specimen.Seed &&
        Twin.InitialAgeYears == Specimen.Age && GrownCrc(Twin) == Planted, TEXT("a preset's family grows the preset's tree"));

    const TMap<FString, double> Rows = { { TEXT("/canopy/scatter"), 40.0 }, { TEXT("/element/length"), 0.09 } };
    Stage.Check(Tree.ChangeParameters(Rows) && GrownCrc(Tree) != Planted, TEXT("two parameters change the tree by name"));
    const uint32 Changed = GrownCrc(Tree);
    const FString Family = Tree.GetFamilyJson();
    Stage.Check(Twin.LoadFamilyJson(Family) && GrownCrc(Twin) == Changed, TEXT("  and its family grows it again"));

    const int32 Seed = Tree.Seed;
    Stage.Check(Refuses(Tree, { { TEXT("/canopy/scatterr"), 40.0 }, { TEXT("/skeleton/seed"), 8.0 } }) && Tree.Seed == Seed &&
        GrownCrc(Tree) == Changed && Tree.GetFamilyJson() == Family, TEXT("a wrong name changes nothing"));
    Stage.Check(Refuses(Tree, { { TEXT("/age"), 9.5 } }) && Tree.InitialAgeYears == Specimen.Age && GrownCrc(Tree) == Changed,
        TEXT("nor does an age within a year"));
    Stage.Check(Tree.ChangeParameters({ { TEXT("/skeleton/seed"), 8.0 }, { TEXT("/age"), 7.0 } }) && Tree.Seed == 8 && Tree.InitialAgeYears == 7 &&
        GrownCrc(Tree) != Changed, TEXT("seed and age change by name too"));

    Stage.Check(Tree.StepYears(1) && Twin.LoadFamilyJson(Tree.GetFamilyJson()) && Twin.InitialAgeYears == 8, TEXT("a family carries the age the tree has grown to"));

    const UTelperionSubsystem* Presets = NewObject<UTelperionSubsystem>(NewObject<UGameInstance>(GEngine));
    FString Birch, Oak, Half;
    Tree.Seed = Twin.Seed = Specimen.Seed;
    Tree.InitialAgeYears = Twin.InitialAgeYears = Specimen.Age;
    Stage.Check(Presets->GetPresetFamily(TEXT("silver-birch"), Birch) && Presets->GetPresetFamily(TEXT("oregon-white-oak"), Oak) &&
        Presets->BlendFamilies(Birch, Oak, 0.5f, Half) && Tree.LoadFamilyJson(Half, false) &&
        Twin.BlendPresets(TEXT("silver-birch"), TEXT("oregon-white-oak"), 0.5f) && GrownCrc(Tree) == GrownCrc(Twin),
        TEXT("two families blend into the tree that BlendPresets grows"));
    Stage.Clear();
}
