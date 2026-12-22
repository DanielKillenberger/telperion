#include "TelperionParamQACommandlet.h"

#include "AssetCompilingManager.h"
#include "Components/DirectionalLightComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/SceneCaptureComponent2D.h"
#include "Components/SkyAtmosphereComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/DirectionalLight.h"
#include "Engine/Engine.h"
#include "Engine/SceneCapture2D.h"
#include "Engine/SkyLight.h"
#include "Engine/StaticMesh.h"
#include "Engine/StaticMeshActor.h"
#include "Engine/TextureCube.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Engine/World.h"
#include "ImageUtils.h"
#include "Materials/Material.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "RenderingThread.h"
#include "ShaderCompiler.h"
#include "StaticMeshResources.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeComponent.h"
#include "TextureResource.h"

DEFINE_LOG_CATEGORY_STATIC(LogTelperionParamQA, Log, All);

namespace
{
    int32 Passed = 0;
    int32 Failed = 0;

    void Check(bool bOk, const FString& What)
    {
        ++(bOk ? Passed : Failed);
        UE_LOG(LogTelperionParamQA, Display, TEXT("%s: %s"), bOk ? TEXT("PASS") : TEXT("FAIL"), *What);
    }

    struct FTreeSize
    {
        int32 WoodVertices = 0;
        int32 Leaves = 0;
        int32 Flowers = 0;
        bool operator==(const FTreeSize& O) const
        {
            return WoodVertices == O.WoodVertices && Leaves == O.Leaves && Flowers == O.Flowers;
        }
        FString Text() const { return FString::Printf(TEXT("wood_verts=%d leaves=%d flowers=%d"), WoodVertices, Leaves, Flowers); }
    };

    FTreeSize SizeOf(const UTelperionTreeComponent* Tree)
    {
        FTreeSize Size;
        const UStaticMeshComponent* Wood = Tree->GetWoodStaticMeshComponent();
        if (const UStaticMesh* Mesh = Wood ? Wood->GetStaticMesh() : nullptr)
        {
            Size.WoodVertices = Mesh->GetNumVertices(0);
        }
        Size.Leaves = Tree->GetLeafInstancesComponent() ? Tree->GetLeafInstancesComponent()->GetInstanceCount() : 0;
        Size.Flowers = Tree->GetFlowerInstancesComponent() ? Tree->GetFlowerInstancesComponent()->GetInstanceCount() : 0;
        return Size;
    }

    /** True when both hold the same bits, NaN rows included. */
    bool SameBits(const TArray<float>& A, const TArray<float>& B)
    {
        return A.Num() == B.Num() && FMemory::Memcmp(A.GetData(), B.GetData(), A.Num() * sizeof(float)) == 0;
    }

    /** Counts the tree's materials that resolve to the engine's default material or fail to compile on this RHI. */
    int32 MaterialFallbacks(const UTelperionTreeComponent* Tree)
    {
        int32 Fallbacks = 0;
        const UPrimitiveComponent* Parts[] = {
            Tree->GetActiveWoodComponent(), Tree->GetLeafInstancesComponent(), Tree->GetFlowerInstancesComponent()};
        for (const UPrimitiveComponent* Part : Parts)
        {
            const UMaterialInterface* Bound = Part ? Part->GetMaterial(0) : nullptr;
            const UMaterial* Base = Bound ? Bound->GetMaterial() : nullptr;
            const FMaterialResource* Resource = Base ? Base->GetMaterialResource(GMaxRHIShaderPlatform) : nullptr;
            const bool bDefault = !Base || Base == UMaterial::GetDefaultMaterial(MD_Surface);
            Fallbacks += (bDefault || !Resource || Resource->GetCompileErrors().Num() > 0) ? 1 : 0;
            UE_LOG(LogTelperionParamQA, Display, TEXT("material %s -> %s"), Part ? *Part->GetName() : TEXT("none"),
                Base ? *Base->GetPathName() : TEXT("none"));
        }
        return Fallbacks;
    }

    bool SavePng(UTextureRenderTarget2D* Target, const FString& Path)
    {
        TArray<FLinearColor> Linear;
        FReadSurfaceDataFlags Flags(RCM_MinMax, CubeFace_MAX);
        Flags.SetLinearToGamma(false);
        if (!Target->GameThread_GetRenderTargetResource()->ReadLinearColorPixels(Linear, Flags))
        {
            return false;
        }
        TArray<FColor> Pixels;
        Pixels.Reserve(Linear.Num());
        for (const FLinearColor& P : Linear)
        {
            FColor C = P.GetClamped().ToFColor(true);
            C.A = 255;
            Pixels.Add(C);
        }
        TArray64<uint8> Png;
        FImageUtils::PNGCompressImageArray(Target->SizeX, Target->SizeY, TArrayView64<const FColor>(Pixels.GetData(), Pixels.Num()), Png);
        return FFileHelper::SaveArrayToFile(Png, *Path);
    }
}

UTelperionParamQACommandlet::UTelperionParamQACommandlet()
{
    IsClient = true;
    IsEditor = true;
    IsServer = false;
    LogToConsole = true;
    UseCommandletResultAsExitCode = true; // the refusal checks log errors on purpose
}

int32 UTelperionParamQACommandlet::Main(const FString& Params)
{
    FString OutDir;
    FParse::Value(*Params, TEXT("OutDir="), OutDir);

    UWorld* World = UWorld::CreateWorld(EWorldType::Game, false, TEXT("TelperionParamQAWorld"));
    FWorldContext& Context = GEngine->CreateNewWorldContext(EWorldType::Game);
    Context.SetCurrentWorld(World);
    World->InitializeActorsForPlay(FURL());
    World->BeginPlay();
    World->GetWorldSettings()->NotifyBeginPlay();

    auto Plant = [&](double Y, TFunctionRef<void(UTelperionTreeComponent&)> Configure)
    {
        const FTransform At(FVector(0.0, Y, 0.0));
        ATelperionTreeActor* Actor = World->SpawnActorDeferred<ATelperionTreeActor>(ATelperionTreeActor::StaticClass(), At);
        Configure(*Actor->TreeComponent);
        Actor->FinishSpawning(At);
        if (!Actor->HasActorBegunPlay())
        {
            Actor->DispatchBeginPlay();
        }
        return Actor->TreeComponent.Get();
    };
    const FString Species = FPaths::ProjectContentDir() / TEXT("Species");
    auto Read = [&](const TCHAR* Name)
    {
        FString Text;
        Check(FFileHelper::LoadFileToString(Text, *(Species / Name)), FString::Printf(TEXT("read %s"), Name));
        return Text;
    };
    const FString Custom = Read(TEXT("qa-cherry.family.json"));
    const int32 CustomSeed = static_cast<int32>(4000000007u);
    const int32 ParamCount = static_cast<int32>(telperion_param_count());

    // BeginPlay grows FamilyJsonPath, project-relative, instead of PresetId, at the file's own seed and age.
    UTelperionTreeComponent* FromPath = Plant(0.0, [](UTelperionTreeComponent& T)
    {
        T.FamilyJsonPath = TEXT("Content/Species/qa-cherry.family.json");
    });
    const FTreeSize CustomSize = SizeOf(FromPath);
    const TArray<float> CustomParams = FromPath->GetCurrentParameters();
    Check(CustomSize.WoodVertices > 1000 && CustomSize.Leaves > 100 && CustomSize.Flowers > 100,
        TEXT("FamilyJsonPath tree has wood, leaves and flowers: ") + CustomSize.Text());
    Check(FromPath->Seed == CustomSeed && FromPath->InitialAgeYears == 16, TEXT("BeginPlay takes the file's seed and age"));
    Check(CustomParams.Num() == ParamCount, TEXT("GetCurrentParameters returns every parameter"));
    Check(FromPath->GetLeafSectionMaterialIndex() == 0 && FromPath->GetFlowerSectionMaterialIndex() == 0, TEXT("leaf and flower slot 0 bound"));

    // An empty FamilyJsonPath still grows PresetId.
    UTelperionTreeComponent* Preset = Plant(400.0, [](UTelperionTreeComponent& T)
    {
        T.PresetId = TEXT("yoshino-cherry");
        T.InitialAgeYears = 16;
    });
    const FTreeSize PresetSize = SizeOf(Preset);
    const TArray<float> PresetParams = Preset->GetCurrentParameters();
    Check(PresetSize.WoodVertices > 1000 && !(PresetSize == CustomSize), TEXT("PresetId tree still grows: ") + PresetSize.Text());

    // A missing or refused file grows no tree at all, never the preset.
    for (const TCHAR* Bad : {TEXT("Content/Species/absent.family.json"), TEXT("Content/Species/misspelt.family.json")})
    {
        UTelperionTreeComponent* None = Plant(90000.0, [Bad](UTelperionTreeComponent& T) { T.FamilyJsonPath = Bad; });
        const FTreeSize Size = SizeOf(None);
        Check(Size == FTreeSize() && None->GetCurrentParameters().IsEmpty() && !None->StepYears(1),
            FString::Printf(TEXT("%s grows no tree: %s"), Bad, *Size.Text()));
        None->GetOwner()->Destroy();
    }

    // Every exported shape grows the same tree at runtime; the preset's own JSON grows the preset.
    UTelperionTreeComponent* Live = Plant(90000.0, [](UTelperionTreeComponent& T) { T.bAutoGenerateOnBeginPlay = false; });
    for (const TCHAR* Name : {TEXT("qa-cherry.family.json"), TEXT("qa-cherry.submission.json"), TEXT("qa-cherry.library-entry.json")})
    {
        Live->Seed = 1;
        Live->InitialAgeYears = 3;
        const bool bLoaded = Live->LoadFamilyJsonFile(Species / Name);
        Check(bLoaded && Live->Seed == CustomSeed && Live->InitialAgeYears == 16 && SizeOf(Live) == CustomSize &&
            SameBits(Live->GetCurrentParameters(), CustomParams), FString::Printf(TEXT("LoadFamilyJsonFile %s"), Name));
    }
    Live->Seed = 42;
    Live->InitialAgeYears = 16;
    Check(Live->LoadFamilyJson(Read(TEXT("yoshino.family.json")), false) && Live->Seed == 42 && Live->InitialAgeYears == 16 &&
        SizeOf(Live) == PresetSize, TEXT("LoadFamilyJson without the file's seed and age matches SetPreset: ") + SizeOf(Live).Text());

    // SetParameters with an edited copy regrows; what it cannot use leaves the tree and its parameters alone.
    Check(Live->SetParameters(CustomParams) && SameBits(Live->GetCurrentParameters(), CustomParams), TEXT("SetParameters takes custom parameters"));
    const FTreeSize Before = SizeOf(Live);
    TArray<float> Short = CustomParams;
    Short.Pop();
    TArray<float> Wild = CustomParams;
    Wild[0] = -5.0f;
    // The switch /element/card is the row two documents that differ only in it disagree on.
    TArray<float> Coerced = CustomParams, Card, NoCard;
    Card.SetNumZeroed(ParamCount);
    NoCard.SetNumZeroed(ParamCount);
    telperion_params_from_json("{\"element\":{\"card\":true}}", Card.GetData(), ParamCount, nullptr, nullptr);
    telperion_params_from_json("{\"element\":{\"card\":false}}", NoCard.GetData(), ParamCount, nullptr, nullptr);
    int32 Switch = 0;
    while (Switch < ParamCount - 1 && !(Card[Switch] != NoCard[Switch] && !FMath::IsNaN(Card[Switch])))
    {
        ++Switch;
    }
    Coerced[Switch] = 2.0f;
    Check(!Live->SetParameters(Coerced) && !Live->InitializeEmptySessionFromParams(Coerced, 1, 30), TEXT("a switch of 2 is refused"));
    // This document parses and grows, and only its mesh is refused.
    Check(!Live->LoadFamilyJson(TEXT("{\"age\": 9, \"skeleton\": {\"seed\": 5}, \"canopy\": {\"maxInstances\": 1}}")) &&
        Live->InitialAgeYears == 16, TEXT("a tree whose mesh cannot be built is refused"));
    Check(!Live->SetParameters(Short) && !Live->SetParameters(TArray<float>()) && !Live->SetParameters(Wild) &&
        !Live->LoadFamilyJson(TEXT("{\"age\": 12")) && !Live->LoadFamilyJsonFile(Species / TEXT("absent.family.json")),
        TEXT("wrong length, out of range, malformed and missing are refused"));
    int32 LiveAge = 0;
    Check(SameBits(Live->GetCurrentParameters(), CustomParams) && SizeOf(Live) == Before && Live->Seed == 42 &&
        Live->StepYears(1) && Live->StepGrowthYearOnly(1, &LiveAge) && LiveAge == 18, TEXT("a refusal keeps the tree, which still grows"));

    // Two custom trees 1.5 m apart grow a year at a time, each in the other's shade.
    UTelperionTreeComponent* A = Plant(4000.0, [](UTelperionTreeComponent& T) { T.bAutoGenerateOnBeginPlay = false; });
    UTelperionTreeComponent* B = Plant(4150.0, [](UTelperionTreeComponent& T) { T.bAutoGenerateOnBeginPlay = false; });
    Check(A->InitializeEmptySessionFromJson(Custom, -1, 30) && A->Seed == CustomSeed && A->MaxAgeYears == 30, TEXT("InitializeEmptySessionFromJson takes the JSON's seed"));
    Check(B->InitializeEmptySessionFromJson(Custom, 7, 30) && B->Seed == 7, TEXT("InitializeEmptySessionFromJson takes a seed override"));
    Check(SameBits(A->GetCurrentParameters(), CustomParams), TEXT("the empty session holds the JSON's parameters"));
    bool bStepped = true;
    int32 Age = 0;
    TelperionCrownSummary CrownA{}, CrownB{}, CrownAlone{};
    for (int32 Year = 0; Year < 16; ++Year)
    {
        bStepped &= A->StepGrowthYearOnly(1, &Age) && B->StepGrowthYearOnly(1);
        bStepped &= A->GetCrownSummary(CrownA) && B->GetCrownSummary(CrownB);
        auto Shade = [](const TelperionCrownSummary& Crown, double OffsetX)
        {
            // A crown is measured in growth coordinates (Z up), an obstacle stands in tree-local Y-up metres.
            const double Radius = FMath::Max(Crown.radius, 0.05), HalfHeight = FMath::Max(Crown.half_height, 0.05);
            TelperionObstacle O{};
            O.center[0] = static_cast<float>(Crown.center[0] + OffsetX);
            O.center[1] = static_cast<float>(Crown.center[2]);
            O.center[2] = static_cast<float>(-Crown.center[1]);
            O.half_extents[0] = O.half_extents[2] = static_cast<float>(Radius);
            O.half_extents[1] = static_cast<float>(HalfHeight);
            O.attenuation = static_cast<float>(Crown.extinction_k * Crown.leaf_area / (8.0 * Radius * Radius * HalfHeight));
            return TArray<TelperionObstacle>{O};
        };
        // UE +Y is Telperion -X, so B stands 1.5 m along A's -X.
        bStepped &= A->SetGrowthObstacles(Shade(CrownB, -1.5)) && B->SetGrowthObstacles(Shade(CrownA, 1.5));
    }
    bStepped &= A->FinalizeGrowthMesh() && B->FinalizeGrowthMesh();
    const FTreeSize SizeA = SizeOf(A), SizeB = SizeOf(B);
    Check(bStepped && Age == 16 && SizeA.WoodVertices > 1000 && SizeA.Leaves > 100 && SizeA.Flowers > 100 && SizeB.Flowers > 100,
        FString::Printf(TEXT("two custom trees step together: A %s, B %s"), *SizeA.Text(), *SizeB.Text()));
    Check(Live->InitializeEmptySessionFromParams(CustomParams, CustomSeed, 80) && Live->StepGrowthYearOnly(16) && Live->FinalizeGrowthMesh() &&
        SizeOf(Live) == CustomSize && Live->GetCrownSummary(CrownAlone), TEXT("InitializeEmptySessionFromParams stepped to 16 matches the tree BeginPlay grew"));
    Check(!(SizeA == CustomSize) && CrownA.center[0] > CrownAlone.center[0] + 0.01, FString::Printf(
        TEXT("B's shade moves A's crown away: centre x %.3f m alone, %.3f m beside B"), CrownAlone.center[0], CrownA.center[0]));
    Check(!Live->InitializeEmptySessionFromJson(TEXT("{}"), -1, 80) && !Live->InitializeEmptySessionFromParams(Short, 1, 30) &&
        SameBits(Live->GetCurrentParameters(), CustomParams) && Live->Seed == CustomSeed && Live->MaxAgeYears == 80,
        TEXT("an empty session refuses what it cannot use"));

    // Blueprint reaches the API: call one through its UFunction.
    for (const TCHAR* Name : {TEXT("SetParameters"), TEXT("LoadFamilyJson"), TEXT("LoadFamilyJsonFile"), TEXT("GetCurrentParameters")})
    {
        const UFunction* Function = Live->FindFunction(Name);
        Check(Function && Function->HasAnyFunctionFlags(FUNC_BlueprintCallable), FString::Printf(TEXT("%s is Blueprint-callable"), Name));
    }
    Live->GetOwner()->Destroy();

    // Stills: the FamilyJsonPath tree beside the preset it was edited from, the pair in each other's shade, and the
    // custom blossom. The first is taken at the plugin's own wood LODs, the rest with every twig drawn (LOD 0).
    AStaticMeshActor* Ground = World->SpawnActorDeferred<AStaticMeshActor>(AStaticMeshActor::StaticClass(), FTransform::Identity);
    Ground->GetStaticMeshComponent()->SetMobility(EComponentMobility::Movable);
    Ground->GetStaticMeshComponent()->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane")));
    Ground->FinishSpawning(FTransform(FRotator::ZeroRotator, FVector::ZeroVector, FVector(6500.0, 6500.0, 1.0)));
    const FRotator SunRot(-38.0, 160.0, 0.0);
    ADirectionalLight* Sun = World->SpawnActor<ADirectionalLight>();
    Sun->GetLightComponent()->SetMobility(EComponentMobility::Movable);
    Sun->GetLightComponent()->SetIntensity(5.6f);
    Sun->SetActorRotation(SunRot);
    World->SpawnActor<ASkyAtmosphere>();
    ASkyLight* Sky = World->SpawnActor<ASkyLight>();
    Sky->GetLightComponent()->SetMobility(EComponentMobility::Movable);
    Sky->GetLightComponent()->SourceType = SLS_SpecifiedCubemap;
    Sky->GetLightComponent()->SetCubemap(LoadObject<UTextureCube>(nullptr, TEXT("/Engine/EngineResources/GrayLightTextureCube.GrayLightTextureCube")));
    Sky->GetLightComponent()->SetIntensity(2.2f);

    UTextureRenderTarget2D* Target = NewObject<UTextureRenderTarget2D>();
    Target->RenderTargetFormat = RTF_RGBA16f;
    Target->InitAutoFormat(1280, 720);
    Target->UpdateResourceImmediate(true);
    ASceneCapture2D* Camera = World->SpawnActor<ASceneCapture2D>();
    USceneCaptureComponent2D* Capture = Camera->GetCaptureComponent2D();
    Capture->TextureTarget = Target;
    Capture->CaptureSource = SCS_FinalToneCurveHDR;
    Capture->bCaptureEveryFrame = false;
    Capture->bCaptureOnMovement = false;
    Capture->bAlwaysPersistRenderingState = true;
    Capture->PostProcessSettings.bOverride_AutoExposureMethod = true;
    Capture->PostProcessSettings.AutoExposureMethod = AEM_Manual;
    Capture->PostProcessSettings.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
    Capture->PostProcessSettings.AutoExposureApplyPhysicalCameraExposure = false;
    auto Shoot = [&](const FVector& From, const FVector& At, float Fov, const TCHAR* Name)
    {
        Camera->SetActorLocationAndRotation(From, (At - From).Rotation());
        Capture->FOVAngle = Fov;
        for (int32 Pass = 0; Pass < 2; ++Pass)
        {
            for (int32 Frame = 0; Frame < 6; ++Frame)
            {
                ++GFrameCounter;
                World->Tick(LEVELTICK_All, 1.0f / 60.0f);
                Capture->CaptureScene();
                FlushRenderingCommands();
            }
            GShaderCompilingManager->FinishAllCompilation();
            FAssetCompilingManager::Get().FinishAllCompilation();
        }
        Check(SavePng(Target, OutDir / Name), FString::Printf(TEXT("captured %s"), Name));
    };
    const double Tall = FromPath->GetWoodStaticMeshComponent()->Bounds.GetBox().Max.Z;
    const FVector Aim(0.0, 200.0, 0.45 * Tall), Back(3.0 * Tall, 0.0, 0.0);
    Shoot(Aim + Back, Aim, 45.0f, TEXT("custom-beside-preset-default-lod.png"));
    for (const UTelperionTreeComponent* Tree : {FromPath, Preset, A, B})
    {
        Tree->GetWoodStaticMeshComponent()->SetForcedLodModel(1);
    }
    Shoot(Aim + Back, Aim, 45.0f, TEXT("custom-beside-preset.png"));
    const FVector PairAim(0.0, 4075.0, 0.45 * Tall);
    Shoot(PairAim + Back, PairAim, 45.0f, TEXT("competing-pair.png"));
    for (const UTelperionTreeComponent* Tree : {FromPath, Preset})
    {
        // The flower nearest the camera's side, 60 cm away.
        FVector Nearest(-UE_BIG_NUMBER, 0.0, 0.0);
        for (int32 i = 0; i < Tree->GetFlowerInstancesComponent()->GetInstanceCount(); ++i)
        {
            FTransform At;
            Tree->GetFlowerInstancesComponent()->GetInstanceTransform(i, At, true);
            Nearest = At.GetLocation().X > Nearest.X ? At.GetLocation() : Nearest;
        }
        Shoot(Nearest + FVector(60.0, 0.0, 5.0), Nearest, 40.0f, Tree == Preset ? TEXT("preset-blossom.png") : TEXT("custom-blossom.png"));
    }
    Check(MaterialFallbacks(FromPath) == 0 && MaterialFallbacks(A) == 0, TEXT("0 material fallbacks on the custom trees"));

    UE_LOG(LogTelperionParamQA, Display, TEXT("RESULT: %d passed, %d failed"), Passed, Failed);
    World->EndPlay(EEndPlayReason::Quit);
    GEngine->DestroyWorldContext(World);
    World->DestroyWorld(false);
    return Failed == 0 ? 0 : 1;
}
