#include "TelperionYearBuild.h"

#include "HAL/Event.h"
#include "HAL/PlatformMisc.h"
#include "HAL/RunnableThread.h"
#include "TelperionFamily.h"
#include "TelperionRuntimeModule.h"

std::atomic<int32> GTelperionFreeing{ 0 };

namespace
{
    // The mesh build recurses over the crown, past what a pool thread's stack is made for.
    constexpr uint32 BuildStackBytes = 8u * 1024u * 1024u;
    // The game's own threads go first: with fewer cores than work, a frame would wait behind a bake.
    constexpr EThreadPriority BuildPriority = TPri_Lowest;

    /** Starts the library's threads from one of that priority, which they take over on Linux. */
    struct FThreadStart final : FRunnable
    {
        /** Create sets the priority only once this runs. */
        FEventRef PrioritySet;

        virtual uint32 Run() override
        {
            PrioritySet->Wait();
            // As many as the engine's own background workers, which leaves a core or two for the game.
            if (telperion_start_threads(static_cast<uint32>(FPlatformMisc::NumberOfWorkerThreadsToSpawn())) != TELPERION_OK)
            {
                // The module was loaded again, and the library had stayed.
                UE_LOG(LogTelperion, Log, TEXT("telperion_start_threads: %s"), *FTelperionSession::LastError());
            }
            return 0u;
        }
    };

    /** The builds nobody has taken yet. What no component wants any more goes at the next launch, or at shutdown. */
    TArray<TSharedRef<FTelperionYearBuild>> GBuilds;

    bool Failed(const TCHAR* Step)
    {
        UE_LOG(LogTelperion, Error, TEXT("%s failed: %s"), Step, *FTelperionSession::LastError());
        return false;
    }

    double SeasonNow(const TelperionSession* Session, uint32 Age, float SeasonFraction)
    {
        TelperionSeasonState State{};
        telperion_session_season_state(Session, static_cast<double>(Age - 1u) + SeasonFraction, &State);
        return State.season_now;
    }

    bool MakeSolver(const FTelperionMesh& Mesh, FTelperionWindSolver& Out)
    {
        TelperionWindSolver* Raw = nullptr;
        const bool bMade = telperion_wind_create(Mesh.Get(), &Raw) == TELPERION_OK;
        Out.Reset(Raw);
        return bMade;
    }

    /** The stems of what one cut took off, a mesh of each. `bOutLoose` where the last is one of all too light for that. */
    bool PartStems(const FTelperionMesh& Fallen, double LeastKg, TArray<FTelperionMesh>& Out, bool& bOutLoose)
    {
        uint32 Count = 0u, Loose = 0u;
        if (telperion_mesh_stems(Fallen.Get(), LeastKg, nullptr, 0u, &Count, &Loose) != TELPERION_OK)
        {
            return false;
        }
        bOutLoose = Loose > 0u;
        TArray<TelperionMesh*> Raw;
        Raw.SetNumZeroed(static_cast<int32>(Count));
        const bool bParted = telperion_mesh_stems(Fallen.Get(), LeastKg, Raw.GetData(), Count, &Count, &Loose) == TELPERION_OK;
        for (TelperionMesh* Stem : Raw)
        {
            Out.Add(FTelperionMesh(Stem));
        }
        return bParted;
    }

    bool MakePiece(const FTelperionMesh& Stem, const FTelperionDraftSettings& Settings, FTelperionPiece& Out)
    {
        TelperionWoodView Wood{};
        TelperionFoliageView Foliage{};
        Out.Mesh = Stem;
        Out.Settings = Settings;
        if (!Stem.IsValid() || !MakeSolver(Stem, Out.Solver) || telperion_mesh_mass(Stem.Get(), &Out.Mass) != TELPERION_OK ||
            telperion_mesh_wood(Stem.Get(), &Wood) != TELPERION_OK || telperion_mesh_foliage(Stem.Get(), &Foliage) != TELPERION_OK)
        {
            return false;
        }
        Out.Size = 1 + static_cast<int64>(Wood.vertex_count) + Foliage.leaf_count + Foliage.organ_count;
        return Out.Draft.Fill(Stem.Get(), Settings, nullptr, 0u);
    }
}

FTelperionSession FTelperionPlanting::MakeSession() const
{
    TelperionSession* Raw = nullptr;
    if (TelperionFamily::LibraryFits() && telperion_session_create(TCHAR_TO_UTF8(*Family), static_cast<uint32>(Seed),
            static_cast<uint32>(FMath::Max(MaxAgeYears, 1)), &Raw) != TELPERION_OK)
    {
        Failed(TEXT("telperion_session_create"));
    }
    return FTelperionSession(Raw);
}

bool FTelperionYear::BuildMesh(TelperionSession* Session, const FTelperionYearRequest& Request)
{
    TelperionMesh* Raw = nullptr;
    const double SeasonAge = static_cast<double>(Age - 1u) + static_cast<double>(Request.SeasonFraction);
    if (telperion_session_build_seasonal_mesh(
            Session, SeasonAge, Request.MinWoodRadiusM, 1.0f, Request.WoodRadialCap, &Raw) != TELPERION_OK)
    {
        return Failed(TEXT("telperion_session_build_seasonal_mesh"));
    }
    Mesh.Reset(Raw);
    return true;
}

bool FTelperionYear::MakeCuts(TelperionSession* Session, const FTelperionYearRequest& Request)
{
    // The mesh on screen is cut as it is, unless the session has grown past it.
    Mesh = Request.Uncut;
    if ((!Mesh.IsValid() || Request.UncutAge != Age) && !BuildMesh(Session, Request))
    {
        return false;
    }
    FTelperionDraftSettings Own = Request.Draft;
    Own.SeasonNow = SeasonNow(Session, Age, Request.SeasonFraction);
    Own.HoldNoMeshes();
    for (const FTelperionCut& Asked : Request.Cuts)
    {
        TelperionCutTool Tool{};
        TelperionCutOutcome Outcome{};
        TelperionMesh* RawStanding = nullptr;
        TelperionMesh* RawFallen = nullptr;
        if (telperion_cut_tool(static_cast<uint32>(Asked.Tool), &Tool) != TELPERION_OK ||
            telperion_mesh_cut(Mesh.Get(), Session, &Asked.Region, &Tool, &RawStanding, &RawFallen) != TELPERION_OK)
        {
            Failed(TEXT("telperion_mesh_cut"));
            continue;
        }
        const FTelperionMesh Standing(RawStanding), Fallen(RawFallen);
        if (!Standing.IsValid() || !Fallen.IsValid())
        {
            continue; // No wood was there.
        }
        // The cut counts only once all its pieces are ready: until then the tree stands whole.
        TArray<FTelperionMesh> Stems;
        TArray<FTelperionPiece> Fell;
        bool bLoose = false;
        bool bMade = PartStems(Fallen, Request.SmallestPieceKg, Stems, bLoose);
        for (int32 i = 0; bMade && i < Stems.Num(); ++i)
        {
            FTelperionPiece& Piece = Fell.AddDefaulted_GetRef();
            Piece.ThrowCmPerS = Asked.ThrowCmPerS;
            bMade = MakePiece(Stems[i], bLoose && i == Stems.Num() - 1 ? Own.ForTwigs() : Own, Piece);
        }
        if (!bMade)
        {
            Failed(TEXT("Marshalling the pieces"));
            continue;
        }
        if (telperion_session_cut(Session, &Asked.Region, &Tool, &Outcome) != TELPERION_OK)
        {
            Failed(TEXT("telperion_session_cut"));
            continue;
        }
        Mesh = Standing;
        Cuts.Add_GetRef(Asked).Age = Age;
        Pieces.Append(MoveTemp(Fell));
    }
    return Cuts.Num() > 0;
}

bool FTelperionYear::Build(TelperionSession* Session, const FTelperionYearRequest& Request)
{
    Age = telperion_session_age(Session);
    if (Request.Years > 0u && telperion_session_step_year(Session, Request.Years, &Age) != TELPERION_OK)
    {
        return Failed(TEXT("telperion_session_step_year"));
    }
    if (Age == 0u || !(Request.Cuts.Num() > 0 ? MakeCuts(Session, Request) : BuildMesh(Session, Request)))
    {
        return false;
    }
    if (!MakeSolver(Mesh, Solver))
    {
        return Failed(TEXT("telperion_wind_create"));
    }

    FTelperionGrowthTransition Transition;
    bAnimated = Request.Shown.IsValid() && Request.ShownAge > 0u && Age == Request.ShownAge + 1u &&
        Transition.Prepare(Request.Shown.Get(), Mesh.Get());
    FTelperionDraftSettings Settings = Request.Draft;
    Settings.SeasonNow = SeasonNow(Session, Age, Request.SeasonFraction);
    return Draft.Fill(Mesh.Get(), Settings, bAnimated ? &Transition : nullptr, telperion_wind_limb_count(Solver.Get()))
        || Failed(TEXT("Marshalling the tree"));
}

void FTelperionYearBuild::StartThreads()
{
    if (FPlatformProcess::SupportsMultithreading())
    {
        FThreadStart Start;
        const TUniquePtr<FRunnableThread> Thread(FRunnableThread::Create(&Start, TEXT("TelperionBake"), 0u, BuildPriority));
        if (Thread)
        {
            Start.PrioritySet->Trigger();
            Thread->WaitForCompletion();
        }
    }
}

TSharedRef<FTelperionYearBuild> FTelperionYearBuild::Launch(FTelperionSession&& Session, FTelperionYearRequest&& Request)
{
    check(IsInGameThread());
    GBuilds.RemoveAllSwap([](const TSharedRef<FTelperionYearBuild>& Build)
    {
        const EState State = Build->State.load();
        return State == EState::Freed || (State == EState::Done && Build.IsUnique());
    });
    const TSharedRef<FTelperionYearBuild> Build = MakeShared<FTelperionYearBuild>();
    Build->Session = MoveTemp(Session);
    Build->Request = MoveTemp(Request);
    GBuilds.Add(Build);
    if (FPlatformProcess::SupportsMultithreading())
    {
        Build->Thread.Reset(FRunnableThread::Create(&Build.Get(), TEXT("TelperionYearBuild"), BuildStackBytes, BuildPriority));
    }
    if (!Build->Thread)
    {
        Build->Run();
    }
    return Build;
}

FTelperionYearBuild::~FTelperionYearBuild()
{
    Wait();
}

uint32 FTelperionYearBuild::Run()
{
    TRACE_CPUPROFILER_EVENT_SCOPE(TelperionYearBuild);
    if (Request.Planting)
    {
        Session = Request.Planting->MakeSession();
    }
    bBuilt = Session.IsValid() && Year.Build(Session.Get(), Request);
    // Not for a tree nobody waits for any more.
    if (bBuilt && State.load() == EState::Running)
    {
        Year.Draft.Upload();
        for (FTelperionPiece& Piece : Year.Pieces)
        {
            Piece.Draft.Upload();
        }
    }
    if (State.exchange(EState::Done) == EState::Abandoned)
    {
        Free();
    }
    return 0u;
}

void FTelperionYearBuild::Wait()
{
    if (Thread)
    {
        Thread->WaitForCompletion();
    }
}

void FTelperionYearBuild::Take()
{
    Wait();
    GBuilds.RemoveAllSwap([this](const TSharedRef<FTelperionYearBuild>& Build) { return &Build.Get() == this; });
}

void FTelperionYearBuild::Abandon()
{
    if (State.exchange(EState::Abandoned) == EState::Done)
    {
        Free();
    }
}

void FTelperionYearBuild::Free()
{
    Year = FTelperionYear();
    Request = FTelperionYearRequest();
    Session.Reset();
    State = EState::Freed;
}

void FTelperionYearBuild::WaitForAll()
{
    for (const TSharedRef<FTelperionYearBuild>& Build : GBuilds)
    {
        Build->Wait();
    }
    GBuilds.Empty();
    while (GTelperionFreeing.load() > 0)
    {
        FPlatformProcess::Sleep(0.001f);
    }
}
