#include "TelperionYearBuild.h"

#include "HAL/RunnableThread.h"
#include "TelperionRuntimeModule.h"

std::atomic<int32> GTelperionFreeing{ 0 };

namespace
{
    // The mesh build recurses over the crown, past what a pool thread's stack is made for.
    constexpr uint32 BuildStackBytes = 8u * 1024u * 1024u;

    /** The builds nobody has taken yet. What no component wants any more goes at the next launch, or at shutdown. */
    TArray<TSharedRef<FTelperionYearBuild>> GBuilds;

    bool Failed(const TCHAR* Step)
    {
        UE_LOG(LogTelperion, Error, TEXT("%s failed: %s"), Step, *FTelperionSession::LastError());
        return false;
    }

    bool MakeSolver(const FTelperionMesh& Mesh, FTelperionWindSolver& Out)
    {
        TelperionWindSolver* Raw = nullptr;
        const bool bMade = telperion_wind_create(Mesh.Get(), &Raw) == TELPERION_OK;
        Out.Reset(Raw);
        return bMade;
    }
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
        // The cut counts only once its piece is ready: until then the tree stands whole.
        FTelperionPiece Piece;
        Piece.Mesh = Fallen;
        Piece.Settings = Own;
        Piece.ThrowCmPerS = Asked.ThrowCmPerS;
        if (!MakeSolver(Fallen, Piece.Solver) || telperion_mesh_mass(Fallen.Get(), &Piece.Mass) != TELPERION_OK ||
            !Piece.Draft.Fill(Fallen.Get(), Own, nullptr, 0u))
        {
            Failed(TEXT("Marshalling the piece"));
            continue;
        }
        if (telperion_session_cut(Session, &Asked.Region, &Tool, &Outcome) != TELPERION_OK)
        {
            Failed(TEXT("telperion_session_cut"));
            continue;
        }
        Mesh = Standing;
        Cuts.Add_GetRef(Asked).Age = Age;
        Pieces.Add(MoveTemp(Piece));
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
    return Draft.Fill(Mesh.Get(), Request.Draft, bAnimated ? &Transition : nullptr, telperion_wind_limb_count(Solver.Get()))
        || Failed(TEXT("Marshalling the tree"));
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
        Build->Thread.Reset(FRunnableThread::Create(&Build.Get(), TEXT("TelperionYearBuild"), BuildStackBytes, TPri_BelowNormal));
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
    bBuilt = Year.Build(Session.Get(), Request);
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
