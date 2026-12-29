#pragma once

#include "Subsystems/WorldSubsystem.h"
#include "TelperionNursery.generated.h"

class UTelperionTreeComponent;

/**
 * The trees of a world that BeginPlay planted and nobody has seen yet. One is made at a time, on a worker, and the next
 * begins once it is shown: its bake already uses every core, and a tree of the same species then finds the maps made.
 */
UCLASS()
class UTelperionNursery final : public UTickableWorldSubsystem
{
    GENERATED_BODY()

public:
    static UTelperionNursery& Of(const UTelperionTreeComponent& Tree);
    void Add(UTelperionTreeComponent& Tree) { Waiting.Add(&Tree); }

    virtual void Tick(float DeltaTime) override;
    virtual TStatId GetStatId() const override { RETURN_QUICK_DECLARE_CYCLE_STAT(UTelperionNursery, STATGROUP_Tickables); }
    /** A game that starts paused, behind its loading screen, gets its trees too. */
    virtual bool IsTickableWhenPaused() const override { return true; }

protected:
    virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;

private:
    /** The tree nearest the player, or the first of the level where there is no player yet. */
    UTelperionTreeComponent* TakeNext();

    TArray<TWeakObjectPtr<UTelperionTreeComponent>> Waiting;
    TWeakObjectPtr<UTelperionTreeComponent> Growing;
};
