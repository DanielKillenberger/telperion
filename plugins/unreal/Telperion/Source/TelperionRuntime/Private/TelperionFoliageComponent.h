#pragma once

#include "Components/InstancedStaticMeshComponent.h"
#include "TelperionFoliageComponent.generated.h"

/**
 * The leaves or flowers of one tree. The engine's own component rebuilds itself, every instance of it,
 * to change the distance at which leaves stop moving; this one changes the number alone, as Nanite does.
 */
UCLASS()
class UTelperionFoliageComponent : public UInstancedStaticMeshComponent
{
    GENERATED_BODY()

public:
    /** Leaves farther than this many centimetres stand still; 0 moves all of them. */
    static void SetMotionDistance(UInstancedStaticMeshComponent* Foliage, int32 Centimeters);

protected:
    virtual FPrimitiveSceneProxy* CreateStaticMeshSceneProxy(Nanite::FMaterialAudit& NaniteMaterials, bool bCreateNanite) override;
};
