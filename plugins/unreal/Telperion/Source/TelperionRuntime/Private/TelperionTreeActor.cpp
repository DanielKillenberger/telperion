#include "TelperionTreeActor.h"

#include "Components/CapsuleComponent.h"
#include "TelperionTreeComponent.h"

ATelperionTreeActor::ATelperionTreeActor()
{
    PrimaryActorTick.bCanEverTick = false;

    PhysicsRoot = CreateDefaultSubobject<UCapsuleComponent>(TEXT("PhysicsRoot"));
    PhysicsRoot->InitCapsuleSize(30.0f, 120.0f);
    PhysicsRoot->SetCollisionProfileName(TEXT("BlockAllDynamic"));
    PhysicsRoot->SetSimulatePhysics(false);
    RootComponent = PhysicsRoot;

    TreeComponent = CreateDefaultSubobject<UTelperionTreeComponent>(TEXT("TelperionTreeComponent"));
    TreeComponent->SetupAttachment(PhysicsRoot);
}

void ATelperionTreeActor::EnableDynamicRigidBody(FVector LinearImpulseWorld, float MassKg)
{
    bDynamicRigidBody = true;

    if (PhysicsRoot)
    {
        PhysicsRoot->SetSimulatePhysics(true);
        PhysicsRoot->SetEnableGravity(true);
        PhysicsRoot->SetMassOverrideInKg(NAME_None, FMath::Max(MassKg, 5.0f), true);
        PhysicsRoot->SetLinearDamping(0.25f);
        PhysicsRoot->SetAngularDamping(0.35f);

        // Weld TreeColliders capsules onto the Chaos rigid body so trunk & limbs collide faithfully.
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

        if (!LinearImpulseWorld.IsNearlyZero())
        {
            // Apply off-center top impulse so felled trunks topple cleanly in the strike direction.
            const FVector ImpulseAt = PhysicsRoot->GetComponentLocation() + FVector(0.0f, 0.0f, 150.0f);
            PhysicsRoot->AddImpulseAtLocation(LinearImpulseWorld, ImpulseAt);
        }
    }
}
