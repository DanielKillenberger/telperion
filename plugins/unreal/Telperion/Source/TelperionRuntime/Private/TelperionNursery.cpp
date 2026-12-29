#include "TelperionNursery.h"

#include "Engine/World.h"
#include "GameFramework/PlayerController.h"
#include "TelperionTreeComponent.h"

UTelperionNursery& UTelperionNursery::Of(const UTelperionTreeComponent& Tree)
{
    UTelperionNursery* Nursery = Tree.GetWorld()->GetSubsystem<UTelperionNursery>();
    check(Nursery);
    return *Nursery;
}

bool UTelperionNursery::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
    // Every world in which play can begin.
    return WorldType != EWorldType::None && WorldType != EWorldType::Inactive;
}

void UTelperionNursery::Tick(float)
{
    // Shown from here and not only by the tree's own tick, which a game may have turned off or paused.
    UTelperionTreeComponent* Tree = Growing.Get();
    if (Tree && !Tree->IsTreeReady() && !Tree->CommitGrowthBuild(false) && Tree->IsGrowthBuildRunning())
    {
        return;
    }
    Tree = TakeNext();
    Growing = Tree;
    if (Tree)
    {
        Tree->StartPlanting();
    }
}

UTelperionTreeComponent* UTelperionNursery::TakeNext()
{
    // Gone, replaced, or begun at once by a call that could not wait.
    Waiting.RemoveAll([](const TWeakObjectPtr<UTelperionTreeComponent>& Tree) { return !Tree.IsValid() || !Tree->Planting; });
    if (Waiting.IsEmpty())
    {
        return nullptr;
    }
    int32 Next = 0;
    if (const APlayerController* Player = GetWorld()->GetFirstPlayerController())
    {
        FVector Eye;
        FRotator Look;
        Player->GetPlayerViewPoint(Eye, Look);
        double Nearest = TNumericLimits<double>::Max();
        for (int32 i = 0; i < Waiting.Num(); ++i)
        {
            const double Far = FVector::DistSquared(Eye, Waiting[i]->GetComponentLocation());
            if (Far < Nearest)
            {
                Nearest = Far;
                Next = i;
            }
        }
    }
    UTelperionTreeComponent* Tree = Waiting[Next].Get();
    Waiting.RemoveAt(Next);
    return Tree;
}
