// A tree's fruit follows the season without a hop, stays on both halves of a cut, and costs a tree without any nothing.
#include "TelperionCheckStage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/Texture.h"
#include "EngineUtils.h"
#include "HAL/PlatformProcess.h"
#include "Materials/MaterialInterface.h"

namespace
{
    constexpr float FrameSeconds = 1.0f / 60.0f;
    /** The fruit takes at least a quarter of a second from one day's places to the next (TelperionFruit.cpp). */
    constexpr float MostAFrame = FrameSeconds / 0.25f + 1e-4f;

    /** The two bands the fruit hangs between, how far from one to the other, and where the organs' years begin. */
    FLinearColor PlacesOf(const UTelperionTreeComponent& Tree)
    {
        FLinearColor Out(-9.0f, -9.0f, -9.0f, -9.0f);
        const UInstancedStaticMeshComponent* Flowers = Tree.GetFlowerInstancesComponent();
        if (Flowers && Flowers->GetMaterial(0))
        {
            Flowers->GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(TEXT("FruitPlaces")), Out);
        }
        return Out;
    }

    const UTexture* TextureOf(const UTelperionTreeComponent& Tree)
    {
        UTexture* Out = nullptr;
        Tree.GetFlowerInstancesComponent()->GetMaterial(0)->GetTextureParameterValue(FMaterialParameterInfo(TEXT("FruitTex")), Out);
        return Out;
    }

    /** What a tree's fruit did over some frames. */
    struct FFruitWalk
    {
        int32 Days = 0;
        int32 Hops = 0;
        float Fastest = 0.0f;
    };

    /** Runs the season from `From` to `To`, with a rest before each frame: the worker needs real time. */
    FFruitWalk Walk(FTelperionCheckStage& Stage, UTelperionTreeComponent& Tree, double From, double To, int32 Frames)
    {
        FFruitWalk Out;
        FLinearColor Was = PlacesOf(Tree);
        for (int32 f = 1; f <= Frames; ++f)
        {
            const double Season = FMath::Lerp(From, To, double(f) / Frames);
            Tree.SetSeason(static_cast<float>(Season - FMath::FloorToDouble(Season)));
            FPlatformProcess::Sleep(0.002f);
            Stage.Frame();
            const FLinearColor Now = PlacesOf(Tree);
            // Whichever day it leaves, it stood on: that band is still one of the two, and it begins there.
            const bool bNewDay = Now.R != Was.R || Now.G != Was.G;
            const float Stood = Was.B <= 0.0f ? Was.R : Was.G;
            const bool bFromThere = Was.B <= 0.0f || Was.B >= 1.0f ? Now.R == Stood && Now.B <= MostAFrame : false;
            Out.Days += bNewDay ? 1 : 0;
            Out.Hops += bNewDay ? !bFromThere : FMath::Abs(Now.B - Was.B) > MostAFrame;
            Out.Fastest = FMath::Max(Out.Fastest, bNewDay ? Now.B : FMath::Abs(Now.B - Was.B));
            Was = Now;
        }
        return Out;
    }

    UTelperionTreeComponent* PlantFruiting(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
    {
        UTelperionTreeComponent* Tree = Stage.Plant(Cherry);
        Tree->ChangeParameters({ { TEXT("/bloom/fruitSet"), 0.8 }, { TEXT("/bloom/ovaryExpansion"), 0.5 },
            { TEXT("/bloom/fruitRipening"), 0.2 }, { TEXT("/bloom/fruitHang"), 0.08 } });
        FinishBuilds(*Tree);
        return Tree;
    }
}

void CheckFruit(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
{
    const UTelperionTreeComponent* Plain = Stage.Plant(Cherry);
    const UTexture* Tables = TextureOf(*Plain);
    Stage.Check(PlacesOf(*Plain).A == 0.0f && Tables && Tables->GetSurfaceHeight() <= 1.0f, FString::Printf(
        TEXT("%s bears no fruit: its flowers stay where they were built and carry the season's table alone (%.0f rows of texels)"),
        *Cherry.Species, Tables ? Tables->GetSurfaceHeight() : -1.0f));
    Stage.Clear();

    UTelperionTreeComponent* Tree = PlantFruiting(Stage, Cherry);
    Stage.Check(PlacesOf(*Tree).A > 0.0f, TEXT("the same cherry with fruit reads its places"));

    // A year in 20 seconds, and one in a third of a second: then it takes longer steps, and waits.
    const FFruitWalk Slow = Walk(Stage, *Tree, 0.0, 1.0, 1200);
    Stage.Check(Slow.Days > 20 && Slow.Hops == 0, FString::Printf(
        TEXT("  through a year in 20 s the fruit is laid for %d days, and glides from each to the next (%d hops, %.3f of the way a frame at most)"),
        Slow.Days, Slow.Hops, Slow.Fastest));
    const FFruitWalk Fast = Walk(Stage, *Tree, 1.0, 4.0, 600);
    Stage.Check(Fast.Days > 5 && Fast.Hops == 0 && Fast.Days < Slow.Days * 3, FString::Printf(
        TEXT("  through three years in 10 s, %d days, %d hops"), Fast.Days, Fast.Hops));
    const FFruitWalk Back = Walk(Stage, *Tree, 1.0, 0.7, 300);
    Stage.Check(Back.Days > 3 && Back.Hops == 0, FString::Printf(TEXT("  and backwards, %d days, %d hops"), Back.Days, Back.Hops));
    const FFruitWalk Still = Walk(Stage, *Tree, 0.7, 0.7, 180);
    const FFruitWalk Rest = Walk(Stage, *Tree, 0.7, 0.7, 60);
    Stage.Check(Rest.Days == 0 && Rest.Fastest == 0.0f, FString::Printf(
        TEXT("  once the season stands, so does the fruit (%d days, %d after the last step)"), Rest.Days, Still.Days));

    // Stopped after long steps, it hangs as on the day it stopped on, whether or not the next of them is still on
    // its way: on that day, or between two so near that the way from one to the other is straight.
    // The plugin lays the day itself where those two are more than one and a half of its steps of three days apart.
    constexpr double Near = 4.5 + 1e-4;
    int32 Between = 0, Hopped = 0;
    double Off = 0.0, Apart = 0.0;
    for (int32 k = 0; k < 8; ++k)
    {
        const double Stop = 0.4 + 0.007 * k;
        Hopped += Walk(Stage, *Tree, 0.1, Stop, 60 + 3 * k).Hops;
        // The worker takes as long as the machine lets it, so this waits for the fruit and gives up after 40 seconds.
        FVector2D Days = Tree->GetFruitDays();
        for (int32 f = 0; f < 80 && (f == 0 || Days.X >= 0.01 || Days.Y > Near); ++f)
        {
            Hopped += Walk(Stage, *Tree, Stop, Stop, 30).Hops;
            Days = Tree->GetFruitDays();
        }
        // Whatever it settled on, it stays there.
        Hopped += Walk(Stage, *Tree, Stop, Stop, 150).Hops;
        Days = FVector2D::Max(Days, Tree->GetFruitDays());
        Off = FMath::Max(Off, Days.X);
        Apart = FMath::Max(Apart, Days.Y);
        Between += Days.Y > 0.0 ? 1 : 0;
    }
    Stage.Check(Off < 0.01 && Apart <= Near && Hopped == 0, FString::Printf(
        TEXT("  stopped after a fast season, it settles on the day itself (%.2f days off at most; %d of 8 times between two days, %.1f apart at most; %d hops)"),
        Off, Between, Apart, Hopped));

    // The trunk cut through: what falls and what stands both keep their places, each its own.
    Tree->SetSeason(0.42f);
    const FBox Wood = Tree->GetWoodStaticMeshComponent()->Bounds.GetBox();
    const int32 Whole = Tree->GetFlowerInstancesComponent()->GetInstanceCount();
    const bool bCut = Tree->CutTree(FVector(0.0, 0.0, Wood.Min.Z + 0.45 * Wood.GetSize().Z), FVector::DownVector, ETelperionCutTool::Chainsaw);
    FinishBuilds(*Tree);
    int32 Kept = 0, Halves = 0, Bare = 0;
    for (TActorIterator<ATelperionTreeActor> It(&Stage.GetWorld()); It; ++It)
    {
        const UInstancedStaticMeshComponent* Flowers = It->TreeComponent->GetFlowerInstancesComponent();
        if (!IsValid(*It) || !Flowers || Flowers->GetInstanceCount() == 0)
        {
            continue;
        }
        ++Halves;
        Kept += Flowers->GetInstanceCount();
        const UTexture* Own = TextureOf(*It->TreeComponent);
        Bare += PlacesOf(*It->TreeComponent).A > 0.0f && Own && Own->GetSurfaceHeight() > 1.0f ? 0 : 1;
    }
    Stage.Check(bCut && Halves > 1 && Bare == 0 && Kept > 0.95 * Whole && Kept <= Whole, FString::Printf(
        TEXT("  cut through, %d parts keep %d of its %d flowers and fruits, %d of them without places"), Halves, Kept, Whole, Bare));
    Stage.Clear();

    UTelperionTreeComponent* Barren = PlantFruiting(Stage, Cherry);
    const UTexture* Borne = TextureOf(*Barren);
    Barren->ChangeParameters({ { TEXT("/bloom/lateralFlowering"), 0.0 } });
    FinishBuilds(*Barren);
    Stage.Check(Barren->GetFlowerInstancesComponent()->GetInstanceCount() == 0 && TextureOf(*Barren) != Borne && PlacesOf(*Barren).A == 0.0f,
        FString::Printf(TEXT("a tree changed to one without flowers lets go of its fruit's texture (%d flowers left, %s, places %.0f)"),
            Barren->GetFlowerInstancesComponent()->GetInstanceCount(), TextureOf(*Barren) == Borne ? TEXT("held") : TEXT("gone"), PlacesOf(*Barren).A));
    Stage.Clear();
}
