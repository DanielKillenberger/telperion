#include "TelperionYearBuild.h"

#include "HAL/RunnableThread.h"
#include "TelperionRuntimeModule.h"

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
}

bool FTelperionYear::Build(TelperionSession* Session, const FTelperionYearRequest& Request)
{
    Age = telperion_session_age(Session);
    if (Request.Years > 0u && telperion_session_step_year(Session, Request.Years, &Age) != TELPERION_OK)
    {
        return Failed(TEXT("telperion_session_step_year"));
    }
    if (Age == 0u)
    {
        return false;
    }
    TelperionMesh* RawMesh = nullptr;
    const double SeasonAge = static_cast<double>(Age - 1u) + static_cast<double>(Request.SeasonFraction);
    if (telperion_session_build_seasonal_mesh(
            Session, SeasonAge, Request.MinWoodRadiusM, 1.0f, Request.WoodRadialCap, &RawMesh) != TELPERION_OK)
    {
        return Failed(TEXT("telperion_session_build_seasonal_mesh"));
    }
    Mesh.Reset(RawMesh);
    TelperionWindSolver* RawSolver = nullptr;
    if (telperion_wind_create(RawMesh, &RawSolver) != TELPERION_OK)
    {
        return Failed(TEXT("telperion_wind_create"));
    }
    Solver.Reset(RawSolver);

    FTelperionGrowthTransition Transition;
    bAnimated = Request.Shown.IsValid() && Request.ShownAge > 0u && Age == Request.ShownAge + 1u &&
        Transition.Prepare(Request.Shown.Get(), RawMesh);
    return Draft.Fill(RawMesh, Request.Draft, bAnimated ? &Transition : nullptr, telperion_wind_limb_count(RawSolver))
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
}
