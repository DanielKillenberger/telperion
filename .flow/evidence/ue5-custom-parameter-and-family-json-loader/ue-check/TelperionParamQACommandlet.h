#pragma once

#include "CoreMinimal.h"
#include "Commandlets/Commandlet.h"
#include "TelperionParamQACommandlet.generated.h"

/** Drives UTelperionTreeComponent's custom-parameter and Family JSON API in UE 5.9 and captures the trees it grows. */
UCLASS()
class UTelperionParamQACommandlet : public UCommandlet
{
    GENERATED_BODY()

public:
    UTelperionParamQACommandlet();
    virtual int32 Main(const FString& Params) override;
};
