// Growing a tree and building it, at once or on a worker (TelperionYearBuild.h).
#include "TelperionTreeComponent.h"

#include "TelperionCoords.h"
#include "TelperionCuts.h"
#include "TelperionFamily.h"
#include "TelperionRuntimeModule.h"
#include "TelperionTreeActor.h"
#include "TelperionTimed.h"
#include "TelperionYearBuild.h"

namespace
{
    FTelperionSession MakeSession(const FString& Family, int32 Seed, int32 MaxAge)
    {
        TelperionSession* Raw = nullptr;
        if (TelperionFamily::LibraryFits() &&
            telperion_session_create(TCHAR_TO_UTF8(*Family), static_cast<uint32>(Seed),
                static_cast<uint32>(FMath::Max(MaxAge, 1)), &Raw) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("telperion_session_create failed: %s"), *FTelperionSession::LastError());
        }
        return FTelperionSession(Raw);
    }

    bool ReadCrown(const FTelperionSession& Session, TelperionCrownSummary& Out)
    {
        return Session.IsValid() && telperion_session_crown_summary(Session.Get(), &Out) == TELPERION_OK;
    }

    bool PlaceObstacles(const FTelperionSession& Session, const TArray<TelperionObstacle>& Obstacles)
    {
        return Session.IsValid() && telperion_session_set_obstacles(Session.Get(),
            Obstacles.Num() > 0 ? Obstacles.GetData() : nullptr, static_cast<uint32>(Obstacles.Num())) == TELPERION_OK;
    }
}

bool UTelperionTreeComponent::RebuildSession(const FString& Family, int32 TargetAge, const TArray<FTelperionCutRecord>& Cuts)
{
    // The new tree replaces the current one, and a year still being built for it, only once it stands.
    FString Kept;
    if (!TelperionFamily::At(Family, Seed, TargetAge, Kept))
    {
        return false;
    }
    FTelperionSession NewSession = MakeSession(Kept, Seed, FMath::Max(MaxAgeYears, TargetAge));
    if (!NewSession.IsValid() || !TelperionCuts::Grow(NewSession.Get(), Cuts, FMath::Max(TargetAge, 1)))
    {
        return false;
    }
    const int32 Grown = static_cast<int32>(telperion_session_age(NewSession.Get()));
    FTelperionYearRequest Request = YearRequest(FMath::Max(TargetAge, 1) - Grown, false);
    Request.Shown.Reset();
    FTelperionYear Year;
    if (!Year.Build(NewSession.Get(), Request))
    {
        return false;
    }
    AbandonGrowthBuild();
    Session = MoveTemp(NewSession);
    SeedlingSession.Reset();
    CurrentFamily = MoveTemp(Kept);
    CutRecords = Cuts;
    bIsDetachedPiece = false;
    CommitYear(MoveTemp(Year), false, false);
    return true;
}

bool UTelperionTreeComponent::StartEmptySession(const FString& Family, int32 InSeed, int32 InMaxAgeYears)
{
    FString Kept;
    if (!TelperionFamily::At(Family, InSeed, 1, Kept))
    {
        return false;
    }
    FTelperionSession NewSession = MakeSession(Kept, InSeed, InMaxAgeYears);
    if (!NewSession.IsValid())
    {
        return false;
    }
    AbandonGrowthBuild();
    Session = MoveTemp(NewSession);
    SeedlingSession.Reset();
    MeshAge = 0;
    CurrentFamily = MoveTemp(Kept);
    Seed = InSeed;
    MaxAgeYears = FMath::Max(InMaxAgeYears, 1);
    Mesh.Reset();
    Solver.Reset();
    CutRecords.Empty();
    bIsDetachedPiece = false;
    return true;
}

FTelperionYearRequest UTelperionTreeComponent::YearRequest(int32 Years, bool bFastGrowthStep) const
{
    FTelperionYearRequest Out;
    Out.Years = static_cast<uint32>(FMath::Max(Years, 0));
    Out.SeasonFraction = FMath::Clamp(SeasonFraction, 0.001f, 1.0f);
    Out.MinWoodRadiusM = FMath::Max(MinWoodRadiusMeters, 0.0f);
    Out.WoodRadialCap = static_cast<uint32>(FMath::Max(WoodRadialSegmentsCap, 0));
    Out.bFastGrowthStep = bFastGrowthStep;
    Out.Draft = DraftSettings(bFastGrowthStep);
    Out.bGlides = bEnableIntraYearGrowthTransition && !bIsDetachedPiece && Out.Draft.bStaticWood;
    if (Out.bGlides)
    {
        Out.Shown = Mesh;
        Out.ShownAge = MeshAge;
    }
    return Out;
}

bool UTelperionTreeComponent::RebuildMeshAndSolver(int32 Years, bool bFastGrowthStep)
{
    CommitNewestGrowthBuild();
    FTelperionYear Year;
    if (!Session.IsValid() || !Year.Build(Session.Get(), YearRequest(Years, bFastGrowthStep)))
    {
        return false;
    }
    CommitYear(MoveTemp(Year), true, bFastGrowthStep);
    return true;
}

void UTelperionTreeComponent::CommitYear(
    FTelperionYear&& Year, bool bPreserveDamage, bool bFastGrowthStep, FTelperionWindSolver* OutWhole)
{
    const TArray<FSavedLimbDamage> Damage = bPreserveDamage ? SnapshotIntactDamage() : TArray<FSavedLimbDamage>();
    Mesh = MoveTemp(Year.Mesh);
    if (OutWhole)
    {
        *OutWhole = MoveTemp(Solver);
        if (OutWhole->IsValid() && Year.Solver.IsValid())
        {
            // Refused where the year was grown again and has other limbs: then it starts from rest, as every year.
            telperion_wind_go_on_from(Year.Solver.Get(), OutWhole->Get(), nullptr, nullptr);
        }
    }
    Solver = MoveTemp(Year.Solver);
    MeshAge = Year.Age;
    RestoreSavedDamage(Damage);
    bHasCachedSeasonState = ReadSeasonState();
    CommitDraft(MoveTemp(Year.Draft), bFastGrowthStep, Year.bAnimated);
}

bool UTelperionTreeComponent::StepYears(int32 Years)
{
    return Years >= 0 && RebuildMeshAndSolver(Years);
}

bool UTelperionTreeComponent::FinalizeGrowthMesh(bool bFastGrowthStep)
{
    return RebuildMeshAndSolver(0, bFastGrowthStep);
}

bool UTelperionTreeComponent::StepGrowthYearOnly(int32 Years, int32* OutCommittedAge)
{
    CommitNewestGrowthBuild();
    if (!Session.IsValid() || Years < 0)
    {
        return false;
    }
    uint32 Age = 0u;
    if (telperion_session_step_year(Session.Get(), static_cast<uint32>(Years), &Age) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("StepGrowthYearOnly(%d) failed: %s"), Years, *FTelperionSession::LastError());
        return false;
    }
    if (OutCommittedAge)
    {
        *OutCommittedAge = static_cast<int32>(Age);
    }
    return true;
}

bool UTelperionTreeComponent::StepGrowthYearAsync(int32 Years, bool bFastGrowthStep)
{
    // The newest build hands its session on once its year is grown, so the years are built one after the other.
    const TSharedPtr<FTelperionYearBuild> Newest = YearBuilds.IsEmpty() ? nullptr : YearBuilds.Last();
    if (Years < 0 || !WaitingCuts.IsEmpty() || YearBuilds.Num() >= FMath::Max(GrowthYearsAhead, 1) ||
        (Newest && !(Newest->IsDone() && Newest->bBuilt)))
    {
        return false;
    }
    FTelperionSession& From = Newest ? Newest->Session : Session;
    if (!From.IsValid())
    {
        return false;
    }
    PlaceHeldObstacles(From);
    FTelperionYearRequest Request = YearRequest(Years, bFastGrowthStep);
    if (Newest)
    {
        // This year follows the one before it, not the tree on screen.
        Request.Draft.HoldMeshesOf(Newest->Year.Draft);
        if (Request.bGlides)
        {
            Request.Shown = Newest->Year.Mesh;
            Request.ShownAge = Newest->Year.Age;
        }
    }
    LaunchBuild(From, MoveTemp(Request));
    return true;
}

void UTelperionTreeComponent::LaunchBuild(FTelperionSession& From, FTelperionYearRequest&& Request)
{
    TOptional<TelperionCrownSummary> Before;
    TelperionCrownSummary Crown{};
    if (ReadCrown(From, Crown))
    {
        Before = Crown;
    }
    const TSharedRef<FTelperionYearBuild> Build = FTelperionYearBuild::Launch(MoveTemp(From), MoveTemp(Request));
    Build->CrownBefore = Before;
    YearBuilds.Add(Build);
}

bool UTelperionTreeComponent::CommitGrowthBuild(bool bWait)
{
    if (YearBuilds.IsEmpty() || (!bWait && !YearBuilds[0]->IsDone()))
    {
        return false;
    }
    if (!bWait && !PreparePieces())
    {
        return false;
    }
    // Only the newest build has the session a year is built again from, when the component was set to
    // draw another way meanwhile. The years before it are then left out.
    const FTelperionYearRequest& First = YearBuilds[0]->Request;
    return CommitGrowthBuilds(YearRequest(0, First.bFastGrowthStep).Fits(First) ? 1 : YearBuilds.Num(), bWait);
}

void UTelperionTreeComponent::CommitNewestGrowthBuild()
{
    // A cut asked for while a year was built begins once that year is shown.
    while (!YearBuilds.IsEmpty())
    {
        CommitGrowthBuilds(YearBuilds.Num(), true);
    }
}

bool UTelperionTreeComponent::CommitGrowthBuilds(int32 Count, bool bWait)
{
    if (Count <= 0 || (!bWait && !YearBuilds[Count - 1]->IsDone()))
    {
        return false;
    }
    const TSharedPtr<FTelperionYearBuild> Build = YearBuilds[Count - 1];
    const FTelperionTimed Whole(TEXT("whole"));
    for (int32 i = 0; i < Count; ++i)
    {
        const FTelperionTimed Timed(TEXT("waiting for the worker"));
        YearBuilds[i]->Take();
    }
    // A cut is only ever begun before the years that wait behind it.
    FTelperionYear Fallen;
    const bool bBroke = YearBuilds[0]->Request.Cuts.ContainsByPredicate(
        [](const FTelperionCut& Cut) { return Cut.Break.IsSet(); });
    Fallen.Cuts = MoveTemp(YearBuilds[0]->Year.Cuts);
    Fallen.Pieces = MoveTemp(YearBuilds[0]->Year.Pieces);
    // A newest year that failed leaves the session at the one before it, which is then the year to show.
    const bool bLost = Count > 1 && !Build->bBuilt;
    const bool bFast = YearBuilds[bLost ? Count - 2 : Count - 1]->Request.bFastGrowthStep;
    YearBuilds.RemoveAt(0, Count);
    if (YearBuilds.IsEmpty())
    {
        Session = MoveTemp(Build->Session);
        PlaceHeldObstacles(Session);
        const FTelperionYearRequest Now = YearRequest(0, bFast);
        if (bLost || (!Build->bBuilt && Fallen.Cuts.Num() > 0) || (Build->bBuilt && !Now.Fits(Build->Request)))
        {
            Build->Year = FTelperionYear();
            const FTelperionTimed Timed(TEXT("built a second time"));
            Build->bBuilt = Build->Year.Build(Session.Get(), Now);
        }
    }
    FTelperionWindSolver Whole;
    if (Build->bBuilt)
    {
        const FTelperionTimed Timed(TEXT("the tree or stump, all of it"));
        CommitYear(MoveTemp(Build->Year), true, bFast, Fallen.Cuts.IsEmpty() ? nullptr : &Whole);
    }
    else if (bBroke)
    {
        HealSolver();
    }
    CommitCuts(Fallen, Whole, bWait);
    { const FTelperionTimed Timed(TEXT("next cuts begun")); StartCuts(); }
    FreeLater(MoveTemp(Build->Year));
    FreeLater(MoveTemp(Build->Request));
    return Build->bBuilt;
}

void UTelperionTreeComponent::AbandonGrowthBuild()
{
    for (const TSharedPtr<FTelperionYearBuild>& Build : YearBuilds)
    {
        Build->Abandon();
    }
    YearBuilds.Empty();
    for (const TWeakObjectPtr<ATelperionTreeActor>& Piece : Falling)
    {
        if (Piece.IsValid())
        {
            Piece->Destroy();
        }
    }
    Falling.Empty();
    WaitingCuts.Empty();
    HeldObstacles.Reset();
}

void UTelperionTreeComponent::PlaceHeldObstacles(const FTelperionSession& On)
{
    if (HeldObstacles.IsSet())
    {
        PlaceObstacles(On, HeldObstacles.GetValue());
        HeldObstacles.Reset();
    }
}

bool UTelperionTreeComponent::SetGrowthObstacles(const TArray<TelperionObstacle>& Obstacles)
{
    if (YearBuilds.IsEmpty())
    {
        return PlaceObstacles(Session, Obstacles);
    }
    // The build holds the session. What the seedling refuses, the tree would have refused.
    if (!PlaceObstacles(Seedling(), Obstacles))
    {
        return false;
    }
    HeldObstacles = Obstacles;
    return true;
}

const FTelperionSession& UTelperionTreeComponent::Seedling()
{
    if (!SeedlingSession.IsValid())
    {
        SeedlingSession = MakeSession(CurrentFamily, Seed, 1);
        uint32 Age = 0u;
        telperion_session_step_year(SeedlingSession.Get(), 1u, &Age);
    }
    return SeedlingSession;
}

bool UTelperionTreeComponent::GetCrownSummary(TelperionCrownSummary& OutSummary) const
{
    if (!YearBuilds.IsEmpty())
    {
        OutSummary = YearBuilds[0]->CrownBefore.Get(TelperionCrownSummary{});
        return YearBuilds[0]->CrownBefore.IsSet();
    }
    return ReadCrown(Session, OutSummary);
}

bool UTelperionTreeComponent::ReadSeasonState()
{
    const FTelperionSession* From = &Session;
    if (!YearBuilds.IsEmpty())
    {
        // The season depends on the parameters and the fraction of the year alone (season_tests.rs).
        From = &Seedling();
    }
    const uint32 Age = From->IsValid() ? telperion_session_age(From->Get()) : 0u;
    if (Age == 0u)
    {
        return false;
    }
    TelperionSeasonState State{};
    if (telperion_session_season_state(From->Get(),
            static_cast<double>(Age - 1u) + static_cast<double>(FMath::Clamp(SeasonFraction, 0.001f, 1.0f)), &State) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("telperion_session_season_state failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    CachedSeasonState = State;
    return true;
}

bool UTelperionTreeComponent::SetSeason(float NewSeasonFraction)
{
    if (!FMath::IsFinite(NewSeasonFraction))
    {
        return false;
    }
    SeasonFraction = FMath::Clamp(NewSeasonFraction, 0.001f, 1.0f);
    if (!Mesh.IsValid())
    {
        // A first tree still being built takes the season when it is committed.
        return !YearBuilds.IsEmpty() || RebuildMeshAndSolver();
    }
    if (!ReadSeasonState())
    {
        return false;
    }
    bHasCachedSeasonState = true;
    FMemory::Memcpy(LeafPhase, CachedSeasonState.leaf_phase, sizeof(LeafPhase));
    ApplySeasonalMaterialState();
    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0u;
    if (bUseCpuPoseFallback && Solver.IsValid() &&
        telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
    {
        ApplyLimbPosesCpuFallback(Poses, PoseCount);
    }
    return true;
}

TArray<UTelperionTreeComponent::FSavedLimbDamage> UTelperionTreeComponent::SnapshotIntactDamage() const
{
    TArray<FSavedLimbDamage> Out;
    if (!Solver.IsValid())
    {
        return Out;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (uint32 i = 0; i < Count; ++i)
    {
        TelperionLimbDamage Dmg{};
        TelperionLimbInfo Info{};
        if (telperion_wind_limb_damage(Solver.Get(), i, &Dmg) == TELPERION_OK &&
            Dmg.cut_depth > 0.0f && Dmg.severed == 0u &&
            telperion_wind_limb_info(Solver.Get(), i, &Info) == TELPERION_OK)
        {
            FSavedLimbDamage Entry;
            Entry.PivotT = FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]);
            Entry.ChordS = Dmg.cut_chord_s;
            Entry.CutDepthRatio = Dmg.cut_depth;
            const FVector StoredDir(Dmg.notch_dir[0], Dmg.notch_dir[1], Dmg.notch_dir[2]);
            Entry.NotchDirT = StoredDir.IsNearlyZero() ? FVector(0.0, -1.0, 0.0) : StoredDir.GetSafeNormal();
            Out.Add(Entry);
        }
    }
    return Out;
}

void UTelperionTreeComponent::RestoreSavedDamage(const TArray<FSavedLimbDamage>& Saved)
{
    if (!Solver.IsValid() || Saved.Num() == 0)
    {
        return;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (const FSavedLimbDamage& Entry : Saved)
    {
        uint32 BestLimb = TELPERION_LIMB_NONE;
        float BestDistSq = 0.15f * 0.15f; // match surviving limb within 15 cm of original pivot
        for (uint32 i = 0; i < Count; ++i)
        {
            TelperionLimbInfo Info{};
            if (telperion_wind_limb_info(Solver.Get(), i, &Info) != TELPERION_OK)
            {
                continue;
            }
            const float DistSq = FVector::DistSquared(Entry.PivotT, FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]));
            if (DistSq < BestDistSq)
            {
                BestDistSq = DistSq;
                BestLimb = i;
            }
        }
        if (BestLimb != TELPERION_LIMB_NONE)
        {
            float RealRadius = 0.0f;
            if (telperion_wind_limb_sample(Solver.Get(), BestLimb, Entry.ChordS, nullptr, nullptr, &RealRadius) == TELPERION_OK &&
                RealRadius > 0.0f)
            {
                const float DirT[3] = {
                    static_cast<float>(Entry.NotchDirT.X),
                    static_cast<float>(Entry.NotchDirT.Y),
                    static_cast<float>(Entry.NotchDirT.Z)
                };
                // Re-apply structural notch depth without injecting a spurious impulse.
                const float RestoredCutMeters = FMath::Min(Entry.CutDepthRatio, 0.99f) * 2.0f * RealRadius;
                telperion_wind_apply_strike(Solver.Get(), BestLimb, Entry.ChordS, DirT, 0.0f, RestoredCutMeters, nullptr);
            }
        }
    }
}
