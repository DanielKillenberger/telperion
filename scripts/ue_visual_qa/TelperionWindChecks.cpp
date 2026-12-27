// One wind over trees that are turned apart: they bend to one side of the world.
#include "TelperionCheckStage.h"

#include "Engine/GameInstance.h"
#include "Engine/World.h"
#include "TelperionCoords.h"
#include "TelperionSubsystem.h"

namespace
{
    /** How far the limbs' tips stand from rest, summed over the tree and averaged over some seconds, in metres of the world. */
    struct FLean
    {
        const UTelperionTreeComponent& Tree;
        FVector SumM = FVector::ZeroVector;
        int32 Frames = 0;

        void Read()
        {
            const TelperionLimbPose* Poses = nullptr;
            uint32 Count = 0u;
            telperion_wind_limb_poses(Tree.GetWindSolver(), &Poses, &Count);
            for (uint32 i = 0u; i < Count; ++i)
            {
                float Tip[3], To[3], Turn[4];
                for (int32 Axis = 0; Axis < 3; ++Axis)
                {
                    Tip[Axis] = Poses[i].base_rest[Axis] + Poses[i].dir[Axis] / Poses[i].base_rest[3];
                }
                if (telperion_wind_deform_point(&Poses[i], Tip, To, Turn) == TELPERION_OK)
                {
                    const float Moved[3] = { To[0] - Tip[0], To[1] - Tip[1], To[2] - Tip[2] };
                    SumM += Tree.GetComponentQuat().RotateVector(TelperionCoords::VectorToUE(Moved));
                }
            }
            ++Frames;
        }

        bool LeansTo(const FVector& Side) const
        {
            const FVector Level(SumM.X / Frames, SumM.Y / Frames, 0.0);
            const double Along = Level | Side;
            return Along > 1.0 && (Level - Along * Side).Size() < 0.5 * Along;
        }
    };
}

void CheckWind(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
{
    UTelperionTreeComponent* Trees[] = { Stage.Plant(Specimen), Stage.Plant(Specimen), Stage.Plant(Specimen) };
    UWorld* World = Trees[0]->GetWorld();
    UGameInstance* Game = NewObject<UGameInstance>(GEngine);
    World->SetGameInstance(Game);
    Game->Init();
    UTelperionSubsystem* Wind = Game->GetSubsystem<UTelperionSubsystem>();
    Wind->GlobalWindStrength = 1.0f;
    Wind->GlobalWindGust = 0.0f;

    // The second is turned by itself, the third by the actor it hangs on.
    Trees[1]->GetOwner()->SetActorRotation(FRotator(0.0, 90.0, 0.0));
    ATelperionTreeActor* Parent = World->SpawnActorDeferred<ATelperionTreeActor>(ATelperionTreeActor::StaticClass(), FTransform::Identity);
    Parent->TreeComponent->bAutoGenerateOnBeginPlay = false;
    Parent->FinishSpawning(FTransform::Identity);
    Trees[2]->GetOwner()->AttachToActor(Parent, FAttachmentTransformRules::KeepRelativeTransform);

    auto Blows = [&](float Degrees, const FVector& Side, const TCHAR* What)
    {
        Wind->GlobalWindDirectionDegrees = Degrees;
        TArray<FLean> Leans = { { *Trees[0] }, { *Trees[1] }, { *Trees[2] } };
        for (int32 i = 0; i < 480; ++i)
        {
            Stage.Frame();
            for (FLean& Lean : Leans)
            {
                // The first half of it lets the turn before die away.
                if (i >= 240)
                {
                    Lean.Read();
                }
            }
        }
        bool bAll = true;
        FString Read;
        for (const FLean& Lean : Leans)
        {
            bAll &= Lean.LeansTo(Side);
            Read += FString::Printf(TEXT(" (%.1f, %.1f)"), Lean.SumM.X / Lean.Frames, Lean.SumM.Y / Lean.Frames);
        }
        Stage.Check(bAll, FString::Printf(TEXT("%s: the limbs' tips move by%s m in the world's X and Y"), What, *Read));
    };
    Blows(0.0f, FVector(0.0, -1.0, 0.0), TEXT("0 degrees blows every tree toward -Y"));
    Blows(90.0f, FVector(1.0, 0.0, 0.0), TEXT("90 degrees blows every tree toward +X"));
    Parent->SetActorRotation(FRotator(0.0, 180.0, 0.0));
    Blows(90.0f, FVector(1.0, 0.0, 0.0), TEXT("  also after the parent is turned"));

    World->SetGameInstance(nullptr);
    Game->Shutdown();
    Stage.Clear();
}
