#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "TelperionTreeActor.generated.h"

class UTelperionTreeComponent;
class UCapsuleComponent;

/**
 * Placeable always-physical botanical tree actor.
 *
 * Serves three physical states seamlessly with one class:
 *  1. Standing rooted tree (interactive wind, actor pushes, axe chopping & regrowth)
 *  2. Detached falling pruned branch (Chaos rigid body + live WindSolver + ground contacts)
 *  3. Felled Chaos rigid-body trunk (backed by TreeColliders capsules, still running
 *     WindSolver inertial whip & sloped-terrain branch bending every frame)
 */
UCLASS(Blueprintable)
class TELPERIONRUNTIME_API ATelperionTreeActor : public AActor
{
    GENERATED_BODY()

public:
    ATelperionTreeActor();

    UPROPERTY(VisibleAnywhere, BlueprintReadOnly, Category = "Telperion")
    TObjectPtr<UCapsuleComponent> PhysicsRoot = nullptr;

    UPROPERTY(VisibleAnywhere, BlueprintReadOnly, Category = "Telperion")
    TObjectPtr<UTelperionTreeComponent> TreeComponent = nullptr;

    /** Transitions this actor into a live Chaos physics rigid body centered on its detached geometry. */
    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    void EnableDynamicRigidBody(
        FVector LinearImpulseWorld,
        float MassKg = 250.0f,
        FVector LocalCenterOffsetUE = FVector::ZeroVector,
        float AnchorRadiusCm = 12.0f
    );

    UFUNCTION(BlueprintCallable, Category = "Telperion|Physics")
    bool IsDynamicRigidBody() const { return bDynamicRigidBody; }

private:
    bool bDynamicRigidBody = false;
};
