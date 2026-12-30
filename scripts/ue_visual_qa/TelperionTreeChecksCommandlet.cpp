#include "TelperionTreeChecksCommandlet.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/Engine.h"
#include "Engine/StaticMesh.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/WorldSettings.h"
#include "GlobalShader.h"
#include "HAL/PlatformTime.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CoreDelegates.h"
#include "Misc/Parse.h"
#include "RHIGPUReadback.h"
#include "RenderGraphUtils.h"
#include "RenderUtils.h"
#include "RenderingThread.h"
#include "ShaderCompiler.h"
#include "TelperionBlossomAudit.h"
#include "TelperionCheckStage.h"

DEFINE_LOG_CATEGORY(LogTelperionChecks);

class FTelperionShedTest : public FGlobalShader
{
    DECLARE_GLOBAL_SHADER(FTelperionShedTest);
    SHADER_USE_PARAMETER_STRUCT(FTelperionShedTest, FGlobalShader);
    BEGIN_SHADER_PARAMETER_STRUCT(FParameters, )
        SHADER_PARAMETER(FVector4f, Phase)
        SHADER_PARAMETER(uint32, Count)
        SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<float2>, Leaves)
        SHADER_PARAMETER_RDG_BUFFER_UAV(RWStructuredBuffer<uint>, Standing)
    END_SHADER_PARAMETER_STRUCT()
};

IMPLEMENT_GLOBAL_SHADER(FTelperionShedTest, "/Plugin/Telperion/Private/TelperionShedTest.usf", "Main", SF_Compute);

FTelperionCheckStage::FTelperionCheckStage()
{
    World = UWorld::CreateWorld(EWorldType::Game, false, TEXT("TelperionChecks"));
    GEngine->CreateNewWorldContext(EWorldType::Game).SetCurrentWorld(World);
    World->InitializeActorsForPlay(FURL());
    World->BeginPlay();
    // Without a game mode nobody else says so, and a tick that is switched on later never comes.
    World->GetWorldSettings()->NotifyBeginPlay();
}

FTelperionCheckStage::~FTelperionCheckStage()
{
    World->EndPlay(EEndPlayReason::Quit);
    Clear();
    GEngine->DestroyWorldContext(World);
    World->DestroyWorld(false);
    UE_LOG(LogTelperionChecks, Display, TEXT("CHECKS passed=%d failed=%d skipped=%d"), Passed, Failed, Skipped);
}

UTelperionTreeComponent* FTelperionCheckStage::Plant(
    const FTelperionSpecimen& Specimen, TFunctionRef<void(UTelperionTreeComponent&)> Setup)
{
    bool bBuilds = false;
    UTelperionTreeComponent* Tree = Sow(Specimen, [&](UTelperionTreeComponent& Fresh)
    {
        Setup(Fresh);
        bBuilds = Fresh.IsGrowthBuildRunning();
    });
    if (!bBuilds)
    {
        Tree->CommitGrowthBuild(true);
    }
    return Tree;
}

UTelperionTreeComponent* FTelperionCheckStage::Sow(
    const FTelperionSpecimen& Specimen, TFunctionRef<void(UTelperionTreeComponent&)> Setup)
{
    ATelperionTreeActor* Actor = World->SpawnActorDeferred<ATelperionTreeActor>(
        ATelperionTreeActor::StaticClass(), FTransform::Identity, nullptr, nullptr, ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
    UTelperionTreeComponent* Tree = Actor->TreeComponent;
    const bool bFile = Specimen.Species.EndsWith(TEXT(".json"));
    (bFile ? Tree->FamilyJsonPath : Tree->PresetId) = Specimen.Species;
    Tree->Seed = Specimen.Seed;
    Tree->InitialAgeYears = Specimen.Age;
    Tree->bEnableActorContacts = false;
    Tree->bEnableTerrainContacts = false;
    Setup(*Tree);
    Actor->FinishSpawning(FTransform::Identity);
    if (!Actor->HasActorBegunPlay())
    {
        Actor->DispatchBeginPlay();
    }
    return Tree;
}

FTelperionFrameTime FTelperionCheckStage::Frame()
{
    return Frame([this] { World->Tick(LEVELTICK_All, 1.0f / 60.0f); });
}

FTelperionFrameTime FTelperionCheckStage::Frame(TFunctionRef<void()> Instead)
{
    FTelperionFrameTime Out;
    const double From = FPlatformTime::Seconds();
    FCoreDelegates::OnBeginFrame.Broadcast();
    Instead();
    const double Ticked = FPlatformTime::Seconds();
    World->SendAllEndOfFrameUpdates();
    const double Sent = FPlatformTime::Seconds();
    FlushRenderingCommands();
    Out.Tick = Ticked - From;
    Out.Updates = Sent - Ticked;
    Out.Render = FPlatformTime::Seconds() - Sent;
    // The engine counts the frames left open, and stops at the 256th.
    FCoreDelegates::OnEndFrame.Broadcast();
    ++GFrameCounter;
    return Out;
}

void FTelperionCheckStage::Clear()
{
    for (TActorIterator<ATelperionTreeActor> It(World); It; ++It)
    {
        It->Destroy();
    }
    CollectGarbage(RF_NoFlags, true);
    // The renderer gives back what the trees held, and what they were uploaded with, only as its frames end.
    for (int32 Ended = 0; Ended < 4; ++Ended)
    {
        ENQUEUE_RENDER_COMMAND(TelperionEndFrame)([](FRHICommandListImmediate& Cmd) { Cmd.EndFrame(); });
        FlushRenderingCommands();
    }
}

int32 FTelperionCheckStage::TreeCount() const
{
    int32 Count = 0;
    for (TActorIterator<ATelperionTreeActor> It(World); It; ++It)
    {
        ++Count;
    }
    return Count;
}

bool FTelperionCheckStage::Check(bool bPassed, const FString& What)
{
    ++(bPassed ? Passed : Failed);
    if (bPassed)
    {
        UE_LOG(LogTelperionChecks, Display, TEXT("CHECK pass  %s"), *What);
    }
    else
    {
        UE_LOG(LogTelperionChecks, Error, TEXT("CHECK FAIL  %s"), *What);
    }
    return bPassed;
}

void FTelperionCheckStage::Skip(const FString& What)
{
    ++Skipped;
    UE_LOG(LogTelperionChecks, Warning, TEXT("CHECK SKIP  %s"), *What);
}

namespace
{
    void CheckBlossoms(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
    {
        const UTelperionTreeComponent* Tree = Stage.Plant(Specimen);
        // The petals alone hang loose, as they were drawn before the stalks: the audit can fail. (Phase 0 of the
        // launch film counted fewer: it worked in metres, where the engine calls a twig's triangles degenerate.)
        const UStaticMesh* Flower = Tree->GetFlowerInstancesComponent()->GetStaticMesh();
        const int32 Levels = Flower ? Flower->GetNumLODs() : 0;
        const FTelperionBlossomCount Petals = AuditBlossoms(*Tree, FMath::Max(Levels - 1, 0), false, 0.4f);
        Stage.Check(Petals.Loose > 0, FString::Printf(TEXT("%s seed %d age %d: petals alone, %d of %d flowers loose (4 mm)"),
            *Specimen.Species, Tree->Seed, Tree->InitialAgeYears, Petals.Loose, Petals.Flowers));
        for (int32 Lod = 0; Lod < Levels; ++Lod)
        {
            // A bough is drawn as a prism, whose sides lie up to 1.5 mm inside its round.
            const FTelperionBlossomCount Count = AuditBlossoms(*Tree, Lod, true, 0.2f);
            Stage.Check(Count.Flowers > 0 && Count.Loose == 0, FString::Printf(
                TEXT("  drawn with stalks, flower level %d, %d of %d flowers loose (2 mm)"), Lod, Count.Loose, Count.Flowers));
        }
        Stage.Clear();
    }

    /** The leaves the shedding rule leaves standing, from what the component gave the material. The rule runs
        here in a shader of its own; CheckShedPicture looks at what the material does with it. */
    int32 StandingOnGpu(const UInstancedStaticMeshComponent& Leaves, FLinearColor& OutPhase)
    {
        TArray<FVector2f> Rows;
        for (int32 i = 0; i < Leaves.GetInstanceCount(); ++i)
        {
            const float* Data = &Leaves.PerInstanceSMCustomData[i * Leaves.NumCustomDataFloats];
            Rows.Add(FVector2f(Data[4], Data[5]));
        }
        Leaves.GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafPhase")), OutPhase);
        uint32 Standing = 0u;
        ENQUEUE_RENDER_COMMAND(TelperionCountStanding)([&Rows, Phase = FVector4f(OutPhase), &Standing](FRHICommandListImmediate& Cmd)
        {
            FRHIGPUBufferReadback Readback(TEXT("TelperionStanding"));
            FRDGBuilder Graph(Cmd);
            FRDGBufferRef Count = Graph.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), 1), TEXT("Standing"));
            auto* Params = Graph.AllocParameters<FTelperionShedTest::FParameters>();
            Params->Phase = Phase;
            Params->Count = Rows.Num();
            Params->Leaves = Graph.CreateSRV(CreateStructuredBuffer(Graph, TEXT("Leaves"), Rows));
            Params->Standing = Graph.CreateUAV(Count);
            AddClearUAVPass(Graph, Params->Standing, 0u);
            TShaderMapRef<FTelperionShedTest> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
            FComputeShaderUtils::AddPass(Graph, RDG_EVENT_NAME("ShedTest"), Shader, Params, FIntVector(FMath::DivideAndRoundUp(Rows.Num(), 64), 1, 1));
            AddEnqueueCopyPass(Graph, &Readback, Count, sizeof(uint32));
            Graph.Execute();
            Cmd.SubmitAndBlockUntilGPUIdle();
            Standing = *static_cast<const uint32*>(Readback.Lock(sizeof(uint32)));
            Readback.Unlock();
        });
        FlushRenderingCommands();
        return static_cast<int32>(Standing);
    }

    /** The leaves the core itself keeps at that moment of the year. The session has grown the summer that ends
        at Age, whose leaves these are, so the autumn and winter asked about are the ones after it. */
    int32 StandingInCore(const TelperionSession* Session, int32 Age, double Fraction)
    {
        TelperionMesh* Raw = nullptr;
        TelperionFoliageView View{};
        telperion_session_build_mesh(Session, Age + Fraction, 0.0f, 1.0f, 0u, &Raw);
        const FTelperionMesh Mesh(Raw);
        return Mesh.IsValid() && telperion_mesh_foliage(Mesh.Get(), &View) == TELPERION_OK ? int32(View.leaf_count) : -1;
    }

    /** The share of the crown's ray-traced shadow the scene still holds; -1 without any. A hidden piece
        stays in it while it casts a hidden shadow, so the engine is asked and not the visible flag. */
    double ShadowShare(const UTelperionTreeComponent& Tree)
    {
        double Showing = 0.0, All = 0.0;
        for (const UStaticMeshComponent* Piece : Tree.GetLeafShadowPieces())
        {
            const double Triangles = Piece->GetStaticMesh()->GetNumTriangles(0);
            All += Triangles;
            Showing += Piece->ShouldComponentAddToScene() ? Triangles : 0.0;
        }
        return All > 0.0 ? Showing / All : -1.0;
    }

    void CheckAutumn(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen, bool bEvergreen)
    {
        UTelperionTreeComponent* Tree = Stage.Plant(Specimen);
        TelperionSession* Raw = nullptr;
        uint32 Age = 0u;
        telperion_session_create(TCHAR_TO_UTF8(*Tree->GetFamilyJson()), Specimen.Seed, Specimen.Age, &Raw);
        const FTelperionSession Core(Raw);
        telperion_session_step_year(Core.Get(), Specimen.Age, &Age);
        const float* FallsAt = nullptr;
        uint32 Count = 0u;
        telperion_mesh_leaf_fall_clocks(Tree->GetTelperionMesh(), &FallsAt, &Count);
        int32 Partly = 0, Phases = 0;
        bool bExact = true, bShadow = true;
        for (double Fraction = 0.02; Fraction <= 1.0; Fraction += 0.02)
        {
            FLinearColor Phase;
            Tree->SetSeason(static_cast<float>(Fraction));
            const int32 Gpu = StandingOnGpu(*Tree->GetLeafInstancesComponent(), Phase);
            // An evergreen has no autumn clock: its year is asked about until the spring's flush.
            if (bEvergreen ? Fraction > 0.5 : Phase.R <= 0.0f)
            {
                continue;
            }
            const int32 Kept = StandingInCore(Core.Get(), Specimen.Age, Fraction);
            // The component sends the phase again once it has moved by a thousandth.
            int32 Tolerance = 0;
            for (uint32 i = 0u; i < Count; ++i)
            {
                Tolerance += FMath::Abs(FallsAt[i] - Phase.R) <= 0.001f ? 1 : 0;
            }
            const double Share = double(Gpu) / Count, Shadow = ShadowShare(*Tree);
            bExact &= FMath::Abs(Gpu - Kept) <= Tolerance;
            bShadow &= FMath::Abs(Shadow - Share) < 0.075;
            ++Phases;
            const bool bPartly = Gpu > 0 && Gpu < static_cast<int32>(Count);
            Partly += bPartly ? 1 : 0;
            if (bPartly || Gpu != Kept)
            {
                UE_LOG(LogTelperionChecks, Display, TEXT("  year %.2f clock %.3f: material %d, core %d of %u (tolerance %d), shadow %.3f of %.3f"),
                    Fraction, Phase.R, Gpu, Kept, Count, Tolerance, Shadow, Share);
            }
        }
        Stage.Check(bExact && Phases >= 5 && (bEvergreen ? Partly == 0 : Partly >= 5), FString::Printf(
            TEXT("%s: as many leaves standing as the core keeps at %d phases, %d of them half shed"),
            *Specimen.Species, Phases, Partly));
        const FString What = FString::Printf(TEXT("%s: the ray-traced shadow thins with the crown"), *Specimen.Species);
        if (IsRayTracingEnabled())
        {
            Stage.Check(bShadow, What);
        }
        else
        {
            Stage.Skip(What + TEXT(" (ray tracing is off here)"));
        }
        Stage.Clear();
    }

    void CheckConiferLevels(FTelperionCheckStage& Stage)
    {
        for (const TCHAR* Species : { TEXT("norway-spruce"), TEXT("scots-pine") })
        {
            const UTelperionTreeComponent* Tree = Stage.Plant({ Species, 7, 8 });
            TelperionElementLodView Levels{};
            const UStaticMesh* Mesh = Tree->GetLeafInstancesComponent()->GetStaticMesh();
            if (!Stage.Check(Tree->GetTelperionMesh() && Mesh &&
                    telperion_mesh_leaf_element_lods(Tree->GetTelperionMesh(), &Levels) == TELPERION_OK, Species))
            {
                continue;
            }
            FString Core, Drawn;
            for (uint32 l = 0u; l < Levels.level_count; ++l)
            {
                Core += FString::Printf(TEXT("%u "), Levels.levels[l].index_count / 3u);
            }
            for (int32 l = 0; l < Mesh->GetNumLODs(); ++l)
            {
                Drawn += FString::Printf(TEXT("%d "), Mesh->GetNumTriangles(l));
            }
            Stage.Check(Core == Drawn, FString::Printf(TEXT("  shoot levels in triangles: core %s, drawn %s"), *Core, *Drawn));
            Stage.Clear();
        }
    }
}

UTelperionTreeChecksCommandlet::UTelperionTreeChecksCommandlet()
{
    IsClient = true;
    IsEditor = true;
    IsServer = false;
    LogToConsole = true;
}

int32 UTelperionTreeChecksCommandlet::Main(const FString& Params)
{
    FString Only, Family;
    FParse::Value(*Params, TEXT("Only="), Only);
    FParse::Value(*Params, TEXT("Family="), Family);
    bool bAny = false;
    auto Wanted = [&](const TCHAR* Name)
    {
        const bool bWanted = Only.IsEmpty() || Only == Name;
        bAny |= bWanted;
        return bWanted;
    };
    FTelperionCheckStage Stage;
    if (GShaderCompilingManager)
    {
        GShaderCompilingManager->FinishAllCompilation();
    }
    const FTelperionSpecimen Cherry{ TEXT("yoshino-cherry"), 1616, 26 };
    if (Wanted(TEXT("Start")))
    {
        CheckStart(Stage);
    }
    if (Wanted(TEXT("Blossoms")))
    {
        CheckBlossoms(Stage, Cherry);
        if (!Family.IsEmpty())
        {
            CheckBlossoms(Stage, { Family });
        }
    }
    if (Wanted(TEXT("FarFlowers")))
    {
        CheckFarFlowers(Stage, { TEXT("yoshino-cherry"), 7, 12 });
    }
    if (Wanted(TEXT("Fruit")))
    {
        CheckFruit(Stage, { TEXT("yoshino-cherry"), 7, 12 });
    }
    if (Wanted(TEXT("Autumn")))
    {
        CheckAutumn(Stage, { TEXT("japanese-maple"), 7, 20 }, false);
        CheckAutumn(Stage, { TEXT("oregon-white-oak"), 7, 20 }, false);
        CheckAutumn(Stage, { TEXT("norway-spruce"), 7, 12 }, true);
    }
    if (Wanted(TEXT("Picture")))
    {
        CheckShedPicture(Stage, { TEXT("japanese-maple"), 7, 20 });
        CheckShedPicture(Stage, { TEXT("oregon-white-oak"), 7, 20 });
    }
    if (Wanted(TEXT("Levels")))
    {
        CheckConiferLevels(Stage);
        CheckShootLevels(Stage);
        CheckWoodLevels(Stage);
        CheckFlowerBounds(Stage, Cherry);
    }
    if (Wanted(TEXT("Families")))
    {
        CheckFamilies(Stage, { TEXT("silver-birch"), 7, 9 });
    }
    if (Wanted(TEXT("Wind")))
    {
        CheckWind(Stage, { TEXT("silver-birch"), 7, 9 });
    }
    if (Wanted(TEXT("Pose")))
    {
        CheckLastFramesPose(Stage, Cherry);
    }
    if (Wanted(TEXT("Years")))
    {
        CheckYearBuilds(Stage, Cherry);
    }
    if (Wanted(TEXT("Cuts")))
    {
        CheckCuts(Stage);
    }
    Stage.Check(bAny, bAny ? TEXT("every check asked for has run") : *FString::Printf(TEXT("there is no check called %s"), *Only));
    return Stage.Failures() > 0 ? 1 : 0;
}
