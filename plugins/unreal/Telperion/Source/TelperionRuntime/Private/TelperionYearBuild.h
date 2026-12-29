#pragma once

#include "Async/Async.h"
#include "HAL/Runnable.h"
#include "TelperionCut.h"
#include "TelperionTreeDraft.h"

#include <atomic>
#include <type_traits>

/** What FreeLater still holds. The module waits for it before the library goes away. */
extern std::atomic<int32> GTelperionFreeing;

/** Frees what a tree has no more use for on a worker: a big one's old mesh takes the game thread 10 ms. */
template <typename T>
void FreeLater(T&& Gone)
{
    static_assert(!std::is_lvalue_reference_v<T>, "Move in what is to be freed");
    ++GTelperionFreeing;
    AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [Held = MoveTemp(Gone)]() mutable
    {
        {
            const T Freed = MoveTemp(Held);
        }
        --GTelperionFreeing;
    });
}

/** One cut: where it goes through the tree, with what, and what becomes of the piece. */
struct FTelperionCut
{
    TelperionCutRegion Region{};
    ETelperionCutTool Tool = ETelperionCutTool::Chainsaw;
    /** How fast and which way the strike throws the piece, in the component's space. */
    FVector ThrowCmPerS = FVector::ZeroVector;
    /** The break a strike made, unset for a cut asked for by its plane. */
    TOptional<TelperionFractureEvent> Break;
    /** The year of the tree it was made on. */
    uint32 Age = 0u;
};

/** What a cut took off, ready to be shown. */
struct FTelperionPiece
{
    FTelperionMesh Mesh;
    FTelperionWindSolver Solver;
    FTelperionTreeDraft Draft;
    /** What the draft was made for. */
    FTelperionDraftSettings Settings;
    TelperionMeshMass Mass{};
    /** Its vertices and leaves: how much of it is to be brought into the scene. */
    int64 Size = 1;
    FVector ThrowCmPerS = FVector::ZeroVector;
};

/** What a tree is planted from: its family as TelperionFamily::At gives it, its seed and age, and the last year it may reach. */
struct FTelperionPlanting
{
    FString Family;
    int32 Seed = 0;
    int32 AgeYears = 1;
    int32 MaxAgeYears = 1;

    /** On any thread. Not valid, with the reason logged, where the library refuses it. */
    FTelperionSession MakeSession() const;
};

/** What one tree is built from: a session's year, and how the component wants it. */
struct FTelperionYearRequest
{
    /** A tree to plant first: the build then makes its session too. */
    TSharedPtr<const FTelperionPlanting> Planting;
    /** Years to grow first; 0 builds the year the session stands in. */
    uint32 Years = 0u;
    float SeasonFraction = 1.0f;
    float MinWoodRadiusM = 0.0f;
    uint32 WoodRadialCap = 0u;
    bool bFastGrowthStep = false;
    /** Whether the year may glide in from the one before it. */
    bool bGlides = false;
    /** The tree on screen, which the year after it grows out of. Unset, the new tree stands at once. */
    FTelperionMesh Shown;
    uint32 ShownAge = 0u;
    /** Cuts to make in the mesh `Uncut`, which was built at `UncutAge`, instead of building one. */
    TArray<FTelperionCut> Cuts;
    FTelperionMesh Uncut;
    uint32 UncutAge = 0u;
    /** A stem a cut lets go of is a piece from this weight up. Lighter ones share one, each a limb that falls. */
    double SmallestPieceKg = 1.0;
    FTelperionDraftSettings Draft;

    /** Whether a year built for `Other` is the year this asks for. Its season is only set on the materials. */
    bool Fits(const FTelperionYearRequest& Other) const
    {
        return MinWoodRadiusM == Other.MinWoodRadiusM && WoodRadialCap == Other.WoodRadialCap &&
            Shown.Get() == Other.Shown.Get() && ShownAge == Other.ShownAge && Draft.Fits(Other.Draft);
    }
};

/** A tree built and marshalled, with nothing left to do but the commit. */
struct FTelperionYear
{
    FTelperionMesh Mesh;
    FTelperionWindSolver Solver;
    FTelperionTreeDraft Draft;
    uint32 Age = 0u;
    bool bAnimated = false;
    /** The cuts that met wood, and the pieces they took off. */
    TArray<FTelperionCut> Cuts;
    TArray<FTelperionPiece> Pieces;

    /** Grows and builds on the calling thread. False, with the reason logged, leaves this unfinished.
     *  So do cuts that all miss the wood, without a word. */
    bool Build(TelperionSession* Session, const FTelperionYearRequest& Request);

private:
    bool BuildMesh(TelperionSession* Session, const FTelperionYearRequest& Request);
    bool MakeCuts(TelperionSession* Session, const FTelperionYearRequest& Request);
};

/**
 * One FTelperionYear::Build on its own thread. The build owns the session until the
 * component takes it back, so no session is ever used from two threads.
 * Everything but the build itself is called on the game thread.
 */
class FTelperionYearBuild final : private FRunnable
{
public:
    static TSharedRef<FTelperionYearBuild> Launch(FTelperionSession&& Session, FTelperionYearRequest&& Request);
    virtual ~FTelperionYearBuild() override;

    bool IsDone() const { return State.load() == EState::Done; }
    void Wait();
    /** Waits, and forgets the build: it is freed when the caller lets go of it. */
    void Take();
    /** Nobody will take the year: whichever finishes last, this call or the build, frees it. */
    void Abandon();

    /** Starts the threads the builds bake on. Once, before the first tree. */
    static void StartThreads();
    /** Waits for every build still running and all that is still being freed, before the module's code goes away. */
    static void WaitForAll();

    /** The build's own until IsDone. */
    FTelperionSession Session;
    FTelperionYearRequest Request;
    FTelperionYear Year;
    bool bBuilt = false;
    /** The crown of the year before this one. Set at launch; the build does not touch it. */
    TOptional<TelperionCrownSummary> CrownBefore;

private:
    enum class EState : uint8 { Running, Done, Abandoned, Freed };

    virtual uint32 Run() override;
    void Free();

    std::atomic<EState> State{ EState::Running };
    TUniquePtr<FRunnableThread> Thread;
};
