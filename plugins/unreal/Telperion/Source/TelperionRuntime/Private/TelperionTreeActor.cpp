#include "TelperionTreeActor.h"

#include "Components/CapsuleComponent.h"
#include "TelperionTreeComponent.h"

ATelperionTreeActor::ATelperionTreeActor()
{
    PrimaryActorTick.bCanEverTick = false;

    PhysicsRoot = CreateDefaultSubobject<UCapsuleComponent>(TEXT("PhysicsRoot"));
    PhysicsRoot->InitCapsuleSize(10.0f, 10.0f);
    PhysicsRoot->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    PhysicsRoot->SetSimulatePhysics(false);
    RootComponent = PhysicsRoot;

    TreeComponent = CreateDefaultSubobject<UTelperionTreeComponent>(TEXT("TelperionTreeComponent"));
    TreeComponent->SetupAttachment(PhysicsRoot);
}

void ATelperionTreeActor::EnableDynamicRigidBody(
    FVector LinearImpulseWorld,
    float MassKg,
    FVector LocalCenterOffsetUE,
    float AnchorRadiusCm
)
{
    bDynamicRigidBody = true;

    if (!PhysicsRoot)
    {
        return;
    }

    // Reposition actor root to the detached piece's actual world center of mass and offset
    // TreeComponent inversely so the wood remains in its exact world fracture pose without
    // spawning an unrelated trunk-sized blocking capsule at the standing tree's ground base.
    if (!LocalCenterOffsetUE.IsNearlyZero() && TreeComponent)
    {
        const FVector WorldOffset = GetActorTransform().TransformVector(LocalCenterOffsetUE);
        SetActorLocation(GetActorLocation() + WorldOffset, false, nullptr, ETeleportType::TeleportPhysics);
        TreeComponent->SetRelativeLocation(-LocalCenterOffsetUE);
    }

    // The engine makes no collider slighter than the least of these.
    const float FitRadius = FMath::Clamp(AnchorRadiusCm, 1.5f, 35.0f);
    PhysicsRoot->SetCapsuleSize(FitRadius, FitRadius, false);
    PhysicsRoot->SetCollisionProfileName(TEXT("PhysicsActor"));
    PhysicsRoot->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics);
    PhysicsRoot->SetSimulatePhysics(true);
    PhysicsRoot->SetEnableGravity(true);
    PhysicsRoot->SetMassOverrideInKg(NAME_None, FMath::Max(MassKg, 0.05f), true);
    PhysicsRoot->SetLinearDamping(0.25f);
    PhysicsRoot->SetAngularDamping(0.35f);

    // Weld the detached piece's own TreeColliders capsules onto the Chaos rigid body.
    if (TreeComponent)
    {
        for (UCapsuleComponent* Cap : TreeComponent->GetLimbCapsules())
        {
            if (Cap)
            {
                Cap->SetSimulatePhysics(false);
                Cap->WeldTo(PhysicsRoot);
            }
        }
    }

    // Chaos adds the weight of every welded capsule to the root's: together they are to weigh what the wood does.
    const float Share = FMath::Max(MassKg, 0.05f) / FMath::Max(PhysicsRoot->GetMass(), UE_SMALL_NUMBER);
    if (TreeComponent)
    {
        for (UCapsuleComponent* Cap : TreeComponent->GetLimbCapsules())
        {
            if (Cap)
            {
                Cap->BodyInstance.SetMassScale(Share); // Its own: the component hands out the root's once welded.
            }
        }
    }
    PhysicsRoot->SetMassOverrideInKg(NAME_None, FMath::Max(MassKg, 0.05f) * Share, true);

    // The capsules are a coarse picture of the wood. The body turns about the middle of the wood itself.
    // The offset moves only the root's own share of the weight.
    if (!LocalCenterOffsetUE.IsNearlyZero())
    {
        PhysicsRoot->SetCenterOfMass(PhysicsRoot->GetComponentQuat().UnrotateVector(
            PhysicsRoot->GetComponentLocation() - PhysicsRoot->GetCenterOfMass()) / Share);
    }

    if (!LinearImpulseWorld.IsNearlyZero())
    {
        PhysicsRoot->AddImpulse(LinearImpulseWorld);
    }
}
