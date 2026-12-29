#include "TelperionFoliageComponent.h"

#include "Engine/InstancedStaticMesh.h"
#include "Engine/World.h"
#include "EngineModule.h"
#include "RendererInterface.h"
#include "RenderingThread.h"
#include "SceneInterface.h"

namespace
{
    class FTelperionFoliageProxy final : public FInstancedStaticMeshSceneProxy
    {
    public:
        using FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy;

        virtual void SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue) override
        {
            ENQUEUE_RENDER_COMMAND(TelperionFoliageMotionDistance)([this, Distance = static_cast<float>(NewValue)](FRHICommandList&)
            {
                if (WPODisableDistance == Distance)
                {
                    return;
                }
                const bool bUpdateDrawCommands = WPODisableDistance == 0.0f || Distance == 0.0f;
                WPODisableDistance = Distance;
                GetScene().RequestUniformBufferUpdate(*GetPrimitiveSceneInfo());
                GetScene().RequestGPUSceneUpdate(*GetPrimitiveSceneInfo(), EPrimitiveDirtyState::ChangedOther);
                if (bUpdateDrawCommands)
                {
                    GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo());
                }
            });
        }
    };
}

FPrimitiveSceneProxy* UTelperionFoliageComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit& NaniteMaterials, bool bCreateNanite)
{
    if (bCreateNanite)
    {
        return Super::CreateStaticMeshSceneProxy(NaniteMaterials, bCreateNanite);
    }
    if (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
    {
        return nullptr;
    }
    GetOrCreateInstanceDataSceneProxy();
    return ::new FTelperionFoliageProxy(this, GetWorld()->GetFeatureLevel());
}

void UTelperionFoliageComponent::SetMotionDistance(UInstancedStaticMeshComponent* Foliage, int32 Centimeters)
{
    if (!Foliage || Foliage->WorldPositionOffsetDisableDistance == Centimeters)
    {
        return;
    }
    Foliage->WorldPositionOffsetDisableDistance = Centimeters;
    if (Foliage->SceneProxy)
    {
        Foliage->SceneProxy->SetWorldPositionOffsetDisableDistance_GameThread(Centimeters);
    }
}
