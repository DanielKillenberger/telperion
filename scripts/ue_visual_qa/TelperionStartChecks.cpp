// The trees BeginPlay plants, made on a worker one after the other: each against a twin made at once,
// what a game may ask of one that does not stand yet, and what stays behind when it is removed.
#include "TelperionCheckStage.h"

#include "Camera/PlayerCameraManager.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "GameFramework/PlayerController.h"
#include "HAL/FileManager.h"
#include "HAL/PlatformMemory.h"
#include "HAL/PlatformTime.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CoreMisc.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "RHIGPUReadback.h"
#include "RenderingThread.h"
#include "StaticMeshResources.h"
#include "TelperionTreeChecksCommandlet.h"
#include "TextureResource.h"
#include "UObject/StrongObjectPtr.h"
#include "UObject/UObjectIterator.h"

#include <sys/resource.h>
#include <unistd.h>

namespace
{
    const FTelperionSpecimen Birch{ TEXT("silver-birch"), 7, 9 };

    /** Every byte the card holds of a buffer. */
    uint32 CardCrc(FRHICommandListImmediate& Cmd, FRHIBuffer* Buffer, ERHIAccess Use, uint32 Crc)
    {
        if (!Buffer || Buffer->GetSize() == 0u)
        {
            return Crc;
        }
        const uint32 Bytes = Buffer->GetSize();
        FRHIGPUBufferReadback Readback(TEXT("TelperionStartCheck"));
        Cmd.Transition(FRHITransitionInfo(Buffer, ERHIAccess::Unknown, ERHIAccess::CopySrc));
        Readback.EnqueueCopy(Cmd, Buffer, Bytes);
        Cmd.Transition(FRHITransitionInfo(Buffer, ERHIAccess::CopySrc, Use));
        Cmd.SubmitAndBlockUntilGPUIdle();
        Crc = FCrc::MemCrc32(Readback.Lock(Bytes), Bytes, Crc);
        Readback.Unlock();
        return Crc;
    }

    uint32 CardCrc(FRHICommandListImmediate& Cmd, const UStaticMesh* Mesh, uint32 Crc)
    {
        const FStaticMeshRenderData* Data = Mesh ? Mesh->GetRenderData() : nullptr;
        for (int32 l = 0; Data && l < Data->LODResources.Num(); ++l)
        {
            const FStaticMeshLODResources& Level = Data->LODResources[l];
            const FStaticMeshVertexBuffers& Vertices = Level.VertexBuffers;
            for (FRHIBuffer* Buffer : { Vertices.PositionVertexBuffer.VertexBufferRHI.GetReference(),
                    Vertices.StaticMeshVertexBuffer.TangentsVertexBuffer.VertexBufferRHI.GetReference(),
                    Vertices.StaticMeshVertexBuffer.TexCoordVertexBuffer.VertexBufferRHI.GetReference(),
                    Vertices.ColorVertexBuffer.VertexBufferRHI.GetReference() })
            {
                Crc = CardCrc(Cmd, Buffer, ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask, Crc);
            }
            Crc = CardCrc(Cmd, Level.IndexBuffer.IndexBufferRHI.GetReference(), ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask, Crc);
            for (const FStaticMeshSection& Section : Level.Sections)
            {
                Crc = FCrc::TypeCrc32(Section.FirstIndex, FCrc::TypeCrc32(Section.NumTriangles, FCrc::TypeCrc32(Section.MaterialIndex, Crc)));
            }
        }
        return Crc;
    }

    uint32 CardCrc(FRHICommandListImmediate& Cmd, const UTexture2D* Texture, uint32 Crc)
    {
        FRHITexture* Texels = Texture && Texture->GetResource() ? Texture->GetResource()->TextureRHI.GetReference() : nullptr;
        for (uint32 Mip = 0u; Texels && Mip < Texels->GetNumMips(); ++Mip)
        {
            TArray<FColor> Read;
            FReadSurfaceDataFlags Flags(RCM_UNorm);
            Flags.SetLinearToGamma(false);
            Flags.SetMip(Mip);
            const FIntPoint Size(FMath::Max(Texels->GetSizeX() >> Mip, 1u), FMath::Max(Texels->GetSizeY() >> Mip, 1u));
            Cmd.ReadSurfaceData(Texels, FIntRect(FIntPoint::ZeroValue, Size), Read, Flags);
            Crc = FCrc::MemCrc32(Read.GetData(), Read.Num() * sizeof(FColor), Crc);
        }
        return Crc;
    }

    const UTexture2D* Atlas(const UPrimitiveComponent* Drawn, const TCHAR* Name)
    {
        UTexture* Out = nullptr;
        Drawn->GetMaterial(0)->GetTextureParameterValue(FMaterialParameterInfo(Name), Out);
        return Cast<UTexture2D>(Out);
    }

    /** All a tree is drawn from. */
    struct FDrawn
    {
        uint32 Kept = 0u;
        uint32 Meshes = 0u;
        uint32 Bark = 0u;
        uint32 Leaves = 0u;
        int32 AtlasEdge = 0;

        bool operator==(const FDrawn&) const = default;
    };

    FDrawn DrawnOf(const UTelperionTreeComponent& Tree)
    {
        FlushRenderingCommands();
        FDrawn Out;
        Out.Kept = DrawnCrc(Tree);
        TArray<const UStaticMesh*> Meshes{ Tree.GetWoodStaticMeshComponent()->GetStaticMesh() };
        for (const UInstancedStaticMeshComponent* Component :
            { Tree.GetLeafInstancesComponent(), Tree.GetFlowerInstancesComponent(), Tree.GetRachisInstancesComponent() })
        {
            Meshes.Add(Component ? Component->GetStaticMesh() : nullptr);
        }
        for (const UStaticMeshComponent* Piece : Tree.GetLeafShadowPieces())
        {
            Meshes.Add(Piece->GetStaticMesh());
        }
        const UTexture2D* Bark[] = { Atlas(Tree.GetWoodStaticMeshComponent(), TEXT("BarkAtlasA")), Atlas(Tree.GetWoodStaticMeshComponent(), TEXT("BarkAtlasB")) };
        const UTexture2D* Leaves[] = { Atlas(Tree.GetLeafInstancesComponent(), TEXT("LeafAtlasA")), Atlas(Tree.GetLeafInstancesComponent(), TEXT("LeafAtlasB")) };
        Out.AtlasEdge = Bark[0] ? Bark[0]->GetSizeX() : 0;
        ENQUEUE_RENDER_COMMAND(TelperionReadTree)([&](FRHICommandListImmediate& Cmd)
        {
            for (const UStaticMesh* Mesh : Meshes)
            {
                Out.Meshes = CardCrc(Cmd, Mesh, Out.Meshes);
            }
            for (int32 i = 0; i < 2; ++i)
            {
                Out.Bark = CardCrc(Cmd, Bark[i], Out.Bark);
                Out.Leaves = CardCrc(Cmd, Leaves[i], Out.Leaves);
            }
        });
        FlushRenderingCommands();
        return Out;
    }

    int32 AtlasCount()
    {
        int32 Count = 0;
        for (TObjectIterator<UTexture2D> It; It; ++It)
        {
            const FString Name = It->GetName();
            Count += Name.StartsWith(TEXT("TelperionBarkAtlas")) || Name.StartsWith(TEXT("TelperionLeafAtlas")) ? 1 : 0;
        }
        return Count;
    }

    /** The threads whose name begins like that, by the system's own list, and how many of them have the lowest priority. */
    int32 Threads(const ANSICHAR* Named, int32& OutLow)
    {
        // The engine counts a thread's priority from the process's own.
        const int32 Lowest = FMath::Clamp(getpriority(PRIO_PROCESS, static_cast<id_t>(getpid())) + FPlatformProcess::TranslateThreadPriority(TPri_Lowest), -20, 19);
        int32 Count = 0;
        OutLow = 0;
        IFileManager::Get().IterateDirectory(TEXT("/proc/self/task"), [&](const TCHAR* Task, bool)
        {
            // Not by FFileHelper, which reads a file of this kind as empty.
            char Name[32] = {};
            if (FILE* File = fopen(TCHAR_TO_UTF8(*(FString(Task) / TEXT("comm"))), "r"))
            {
                if (fgets(Name, sizeof(Name), File) && FCStringAnsi::Strncmp(Name, Named, FCStringAnsi::Strlen(Named)) == 0)
                {
                    ++Count;
                    const int32 Nice = getpriority(PRIO_PROCESS, static_cast<id_t>(FCString::Atoi(*FPaths::GetCleanFilename(Task))));
                    OutLow += Nice == Lowest ? 1 : 0;
                }
                fclose(File);
            }
            return true;
        });
        return Count;
    }

    /** The build threads that still run: Unreal shortens their name to "Telperi-arBuild". */
    int32 Workers()
    {
        int32 Low = 0;
        return Threads("Telperi-", Low);
    }

    /** Whether the last worker ends within a time that is long for one tree. */
    bool WorkersEnd()
    {
        const double Give = FPlatformTime::Seconds() + 30.0;
        while (Workers() > 0 && FPlatformTime::Seconds() < Give)
        {
            FPlatformProcess::Sleep(0.05f);
        }
        return Workers() == 0;
    }

    /** Runs what is expected to log an error, which the engine otherwise ends the run for. */
    void Quietly(TFunctionRef<void()> Do)
    {
        FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion off"), *GLog);
        Do();
        FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion log"), *GLog);
    }

    struct FStartChecks
    {
        FTelperionCheckStage& Stage;
        TStrongObjectPtr<UTelperionReadyListener> Heard{ NewObject<UTelperionReadyListener>() };
        mutable int32 Told = 0;
        mutable bool Grew = true;
        mutable bool Ended = true;

        UTelperionTreeComponent& Sow(const FTelperionSpecimen& Specimen, const FVector& At = FVector::ZeroVector) const
        {
            return *Stage.Sow(Specimen, [&](UTelperionTreeComponent& Tree)
            {
                Tree.GetOwner()->SetActorLocation(At);
                Tree.OnTreeReady.AddDynamic(Heard.Get(), &UTelperionReadyListener::Hear);
            });
        }

        UTelperionTreeComponent& AtOnce(const FTelperionSpecimen& Specimen) const
        {
            UTelperionTreeComponent& Tree = *Stage.Sow(Specimen, [](UTelperionTreeComponent& Fresh) { Fresh.bAutoGenerateOnBeginPlay = false; });
            Specimen.Species.EndsWith(TEXT(".json")) ? Tree.LoadFamilyJsonFile(Specimen.Species) : Tree.SetPreset(Specimen.Species);
            return Tree;
        }

        void Forget() const
        {
            Heard->Then = nullptr;
            Heard->Trees.Reset();
            Heard->Stood.Reset();
            Stage.Clear();
        }

        /** Frames until every tree has answered; the longest of them in ms, or -1 when one never did. */
        double Until(int32 Answers) const
        {
            double Longest = 0.0;
            const double Give = FPlatformTime::Seconds() + 120.0;
            while (Heard->Stood.Num() < Answers)
            {
                if (FPlatformTime::Seconds() > Give)
                {
                    return -1.0;
                }
                Longest = FMath::Max(Longest, 1000.0 * Stage.Frame().Tick);
                FPlatformProcess::Sleep(0.002f);
            }
            return Longest;
        }

        void Same() const
        {
            const FString File = FPaths::ProjectSavedDir() / TEXT("StartCheck.family.json");
            FFileHelper::SaveStringToFile(AtOnce({ TEXT("silver-birch"), 11, 6 }).GetFamilyJson(), *File);
            Forget();
            const FTelperionSpecimen Trees[] = { Birch, { TEXT("scots-pine"), 7, 12 }, { TEXT("oregon-white-oak"), 7, 14 },
                { TEXT("japanese-maple"), 7, 12 }, { TEXT("european-beech"), 7, 12 }, { TEXT("yoshino-cherry"), 7, 14 },
                { TEXT("date-palm"), 7, 14 }, { TEXT("norway-spruce"), 7, 10 }, { FPaths::ConvertRelativePathToFull(File) } };
            for (const FTelperionSpecimen& Specimen : Trees)
            {
                UTelperionTreeComponent& Tree = Sow(Specimen);
                const bool bWaited = !Tree.IsTreeReady() && Tree.IsGrowthBuildRunning();
                const double Longest = Until(1);
                const bool bStands = Tree.IsTreeReady() && !Tree.IsGrowthBuildRunning() && Heard->Stood == TArray<bool>{ true };
                const FDrawn Grown = bStands ? DrawnOf(Tree) : FDrawn();
                const FString Family = Tree.GetFamilyJson();
                const int32 Seed = Tree.Seed, Age = Tree.InitialAgeYears;
                // The twin bakes its own maps, not those of the first.
                Forget();
                UTelperionTreeComponent& Twin = AtOnce(Specimen);
                const FDrawn Whole = DrawnOf(Twin);
                Stage.Check(bWaited && bStands && Grown == Whole && Whole.AtlasEdge > 1 && Family == Twin.GetFamilyJson() && Seed == Twin.Seed && Age == Twin.InitialAgeYears,
                    FString::Printf(TEXT("%s, %d years: the planted tree is the one made at once (kept %08x meshes %08x bark %08x leaves %08x, longest tick %.1f ms)"),
                        *FPaths::GetCleanFilename(Specimen.Species), Age, Grown.Kept, Grown.Meshes, Grown.Bark, Grown.Leaves, Longest));
                if (!(Grown == Whole))
                {
                    UE_LOG(LogTelperionChecks, Display, TEXT("  at once: kept %08x meshes %08x bark %08x leaves %08x"), Whole.Kept, Whole.Meshes, Whole.Bark, Whole.Leaves);
                }
                Forget();
            }
        }

        void Order() const
        {
            UTelperionTreeComponent& First = Sow(Birch, FVector(9000.0, 0.0, 0.0));
            UTelperionTreeComponent& Second = Sow({ Birch.Species, 8, 7 }, FVector(500.0, 0.0, 0.0));
            UTelperionTreeComponent& Third = Sow({ Birch.Species, 9, 6 }, FVector(3000.0, 0.0, 0.0));
            int32 Most = 0;
            Heard->Then = [&](UTelperionTreeComponent&) { Most = FMath::Max(Most, AtlasCount()); };
            Until(3);
            Stage.Check(Heard->Trees == TArray<TObjectPtr<UTelperionTreeComponent>>{ &First, &Second, &Third }, TEXT("without a player the trees come in the order of the level"));
            Stage.Check(Most == 4, FString::Printf(TEXT("  and three of one species share one bark and one leaf atlas (%d textures)"), Most));
            Forget();

            APlayerController* Player = Stage.GetWorld().SpawnActor<APlayerController>();
            Stage.GetWorld().AddController(Player);
            Player->SetInitialLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator);
            UTelperionTreeComponent& Far = Sow(Birch, FVector(9000.0, 0.0, 0.0));
            UTelperionTreeComponent& Near = Sow({ Birch.Species, 8, 7 }, FVector(500.0, 0.0, 0.0));
            UTelperionTreeComponent& Middle = Sow({ Birch.Species, 9, 6 }, FVector(3000.0, 0.0, 0.0));
            Until(3);
            Stage.Check(Heard->Trees == TArray<TObjectPtr<UTelperionTreeComponent>>{ &Near, &Middle, &Far }, TEXT("with a player the nearest comes first"));
            Player->Destroy();
            Forget();
        }

        /** What a game may ask of a tree that waits its turn, and of one that is being made. */
        void Asked() const
        {
            for (const bool bGrowing : { false, true })
            {
                const TCHAR* When = bGrowing ? TEXT("while it is made") : TEXT("while it waits");
                auto Early = [&]() -> UTelperionTreeComponent&
                {
                    UTelperionTreeComponent& Tree = Sow(Birch);
                    if (bGrowing)
                    {
                        Stage.Frame();
                    }
                    return Tree;
                };
                {
                    UTelperionTreeComponent& Tree = Early();
                    const bool bCut = Tree.CutTree(FVector(0.0, 0.0, 100.0), FVector::DownVector);
                    const bool bHit = Tree.ApplyAxeStrike(FVector(0.0, 0.0, 100.0), FVector::DownVector, 5.0f).bHit;
                    Stage.Check(!bCut && !bHit && !Tree.IsTreeReady() && Tree.IsGrowthBuildRunning(),
                        FString::Printf(TEXT("%s: a cut and a strike are refused"), When));
                    Tree.GrowthYearsAhead = 2;
                    if (bGrowing)
                    {
                        WorkersEnd();
                    }
                    Stage.Check(!Tree.StepGrowthYearAsync(1), TEXT("  and so is another year, also once the worker is done"));
                    Stage.Check(Tree.SetSeason(0.4f), TEXT("  the season is taken"));
                    const FString Family = Tree.GetFamilyJson();
                    Until(1);
                    const uint32 Turned = DrawnCrc(Tree);
                    Stage.Check(!Family.IsEmpty() && Family == Tree.GetFamilyJson(), TEXT("  the family is already the tree's"));
                    Forget();
                    UTelperionTreeComponent& Twin = AtOnce(Birch);
                    Twin.SetSeason(0.4f);
                    Stage.Check(DrawnCrc(Twin) == Turned, TEXT("  and the tree stands in it"));
                    Forget();
                }
                {
                    UTelperionTreeComponent& Tree = Early();
                    const bool bShown = Tree.CommitGrowthBuild(true);
                    Stage.Check(bShown && Tree.IsTreeReady() && Heard->Stood == TArray<bool>{ true }, TEXT("  CommitGrowthBuild(true) waits for it"));
                    Stage.Frame();
                    Stage.Check(Heard->Stood.Num() == 1, TEXT("  and it is told once"));
                    Forget();
                }
                {
                    UTelperionTreeComponent& Tree = Early();
                    const bool bGrew = Tree.StepYears(1);
                    const uint32 Older = DrawnCrc(Tree);
                    Forget();
                    UTelperionTreeComponent& Twin = AtOnce(Birch);
                    Twin.StepYears(1);
                    Stage.Check(bGrew && DrawnCrc(Twin) == Older, TEXT("  StepYears waits for it and grows on"));
                    Forget();
                }
                {
                    UTelperionTreeComponent& Twin = AtOnce(Birch);
                    Twin.CutTree(FVector(0.0, 0.0, 150.0), FVector::DownVector);
                    FinishBuilds(Twin);
                    const TArray<FTelperionCutRecord> Cuts = Twin.GetCuts();
                    Twin.ApplyCuts(Cuts);
                    const uint32 Stump = DrawnCrc(Twin);
                    Forget();
                    UTelperionTreeComponent& Tree = Early();
                    Stage.Check(Cuts.Num() == 1 && Tree.ApplyCuts(Cuts) && Tree.IsTreeReady() && DrawnCrc(Tree) == Stump, TEXT("  saved cuts bring the cut tree at once"));
                    Forget();
                }
                {
                    UTelperionTreeComponent& Tree = Early();
                    Tree.InitialAgeYears = 6;
                    const bool bSet = Tree.SetPreset(TEXT("scots-pine"));
                    const uint32 Pine = DrawnCrc(Tree);
                    for (int32 i = 0; i < 40; ++i)
                    {
                        Stage.Frame();
                        FPlatformProcess::Sleep(0.05f);
                    }
                    Stage.Check(bSet && Tree.IsTreeReady() && Heard->Stood == TArray<bool>{ true } && !Tree.IsGrowthBuildRunning() && DrawnCrc(Tree) == Pine,
                        TEXT("  another preset replaces it, and the first never comes"));
                    Forget();
                }
                {
                    UTelperionTreeComponent& Tree = Early();
                    const bool bChanged = Tree.ChangeParameters({ { TEXT("/canopy/scatter"), 40.0 } });
                    const uint32 Changed = DrawnCrc(Tree);
                    Stage.Frame();
                    Stage.Check(bChanged && Heard->Stood == TArray<bool>{ true } && !Tree.IsGrowthBuildRunning() && DrawnCrc(Tree) == Changed,
                        TEXT("  so does a changed parameter"));
                    Forget();
                }
            }
        }

        void Fails() const
        {
            Quietly([this]
            {
                UTelperionTreeComponent& None = Sow({ TEXT("no-such-tree"), 7, 9 });
                UTelperionTreeComponent& Lost = Sow({ TEXT("/nowhere/lost.json"), 7, 9 });
                Sow(Birch);
                Stage.Check(Heard->Stood.IsEmpty(), TEXT("a tree that cannot be made is not answered within BeginPlay"));
                Until(3);
                Stage.Check(Heard->Stood == TArray<bool>{ false, false, true } && Heard->Trees[0] == &None && Heard->Trees[1] == &Lost &&
                    !None.IsTreeReady() && !None.IsGrowthBuildRunning(), TEXT("  but by OnTreeReady, and the next one still comes"));
                Stage.Frame();
                Stage.Check(None.SetPreset(Birch.Species) && Heard->Stood.Num() == 3, TEXT("  once, also when another preset then stands"));
            });
            Forget();
        }

        /** A tree whose own tick is off, and one that is destroyed by whoever hears of it. */
        void Heeded() const
        {
            UTelperionTreeComponent& Still = Sow(Birch);
            Still.SetComponentTickEnabled(false);
            Until(1);
            Stage.Check(Still.IsTreeReady(), TEXT("a tree that does not tick is shown too"));
            Forget();

            Heard->Then = [](UTelperionTreeComponent& Tree) { Tree.GetOwner()->Destroy(); };
            Sow(Birch);
            Sow({ Birch.Species, 8, 7 });
            Until(2);
            Stage.Check(Heard->Stood == TArray<bool>{ true, true } && Stage.TreeCount() == 0, TEXT("a tree may be destroyed by who hears of it"));
            Forget();
        }

        /** Maps the garbage collector took with their tree are baked again, and not on the game thread. */
        void Collected() const
        {
            const FTelperionSpecimen Maple{ TEXT("japanese-maple"), 7, 6 };
            Sow(Maple);
            Until(1);
            Forget();
            Stage.Check(AtlasCount() == 0, TEXT("a tree that is gone leaves no atlas"));
            Sow(Maple);
            const double Longest = Until(1);
            Stage.Check(AtlasCount() == 4 && Longest >= 0.0 && Longest < 200.0, FString::Printf(TEXT("  the next one bakes on the worker (longest tick %.1f ms)"), Longest));
            Forget();
        }

        /** Ten oaks, each removed at another moment: waiting, growing, meshed, baked, sent to the card. */
        void RemoveTen() const
        {
            for (const float Seconds : { -1.0f, 0.0f, 0.02f, 0.1f, 0.3f, 0.6f, 1.0f, 1.5f, 2.0f, 2.5f })
            {
                UTelperionTreeComponent& Tree = Sow({ TEXT("oregon-white-oak"), 7, 14 });
                if (Seconds >= 0.0f)
                {
                    Stage.Frame();
                    FPlatformProcess::Sleep(Seconds);
                }
                Seconds == 0.1f ? Tree.DestroyComponent() : static_cast<void>(Tree.GetOwner()->Destroy());
                Stage.Frame();
                Told += Heard->Stood.Num();
                Forget();
            }
            Ended &= WorkersEnd();
            // A build begun later throws out what the ones that have ended left.
            Sow(Birch);
            Grew &= Until(1) >= 0.0 && Heard->Stood[0];
            Forget();
        }

        void Removed() const
        {
            // The first two rounds fill what the allocators keep, which then goes up and down by a hundred MB or so.
            // What leaks is added in every one of the three that are measured.
            uint64 Before = 0;
            for (int32 Round = 0; Round < 5; ++Round)
            {
                Before = Round == 2 ? FPlatformMemory::GetStats().UsedPhysical : Before;
                RemoveTen();
            }
            const double MoreMb = (double(FPlatformMemory::GetStats().UsedPhysical) - double(Before)) / 1048576.0;
            Stage.Check(Grew && Told == 0 && AtlasCount() == 0 && Ended && MoreMb < 200.0, FString::Printf(
                TEXT("oaks removed on the way are never told of, and thirty leave no atlas, no worker and no tree behind (told %d, atlases %d, workers %d, %.0f MB more)"), Told, AtlasCount(), Workers(), MoreMb));
        }

        /** Play is stopped with one tree in work and one waiting. */
        void Stopped() const
        {
            bool bWorked = false;
            {
                FTelperionCheckStage Play;
                for (int32 Seed : { 7, 8 })
                {
                    Play.Sow({ TEXT("oregon-white-oak"), Seed, 14 }, [&](UTelperionTreeComponent& Tree) { Tree.OnTreeReady.AddDynamic(Heard.Get(), &UTelperionReadyListener::Hear); });
                }
                Play.Frame();
                FPlatformProcess::Sleep(0.1f);
                bWorked = Workers() == 1;
            }
            Stage.Check(bWorked && WorkersEnd() && AtlasCount() == 0 && Heard->Stood.IsEmpty(), TEXT("stopping Play ends the one worker, begins no other tree and leaves no atlas"));
            Forget();
        }

        /** An actor that is streamed out and in again before the garbage collector came is planted anew. */
        void Again() const
        {
            UTelperionTreeComponent& Tree = Sow(Birch);
            Until(1);
            const uint32 Whole = DrawnCrc(Tree);
            const bool bCut = Tree.CutTree(FVector(0.0, 0.0, 150.0), FVector::DownVector);
            FinishBuilds(Tree);
            Stage.Check(bCut && Tree.GetCuts().Num() == 1 && DrawnCrc(Tree) != Whole, TEXT("a tree is cut"));
            bool bLeft = true;
            auto Replant = [&]
            {
                Tree.GetOwner()->RouteEndPlay(EEndPlayReason::RemovedFromWorld);
                bLeft &= !Tree.IsGrowthBuildRunning() && !Tree.IsTreeReady();
                // As the engine does when a level comes back; without it the next EndPlay is skipped.
                Tree.GetOwner()->PostInitializeComponents();
                Tree.GetOwner()->DispatchBeginPlay();
            };
            Replant();
            Stage.Check(Tree.GetCuts().IsEmpty() && !Tree.IsTreeReady(), TEXT("  streamed out and in it waits again, without its cuts"));
            Stage.Frame();
            // Taken away while it is made, and back before the next frame: the tree behind it must not wait for it.
            const bool bInWork = Tree.IsGrowthBuildRunning();
            Replant();
            Stage.Check(bInWork && bLeft, TEXT("  taken away it has no build, also while one is in work"));
            Sow({ Birch.Species, 8, 7 });
            Stage.Check(Until(3) >= 0.0 && Heard->Stood == TArray<bool>{ true, true, true } && DrawnCrc(Tree) == Whole, TEXT("  and stands whole, and so does the next"));

            Tree.FamilyJsonPath = TEXT("NoSuch.family.json");
            Quietly([&]
            {
                Replant();
                Stage.Check(Tree.GetFamilyJson().IsEmpty() && Tree.GetCuts().IsEmpty(), TEXT("  and keeps nothing of it when the new family is missing"));
                Until(4);
            });
            Stage.Check(Heard->Stood.Num() == 4 && !Heard->Stood.Last(), TEXT("  which is told"));
            Forget();

            // A game that plants by itself is told in every play.
            UTelperionTreeComponent& Own = *Stage.Sow(Birch, [&](UTelperionTreeComponent& Mine)
            {
                Mine.bAutoGenerateOnBeginPlay = false;
                Mine.OnTreeReady.AddDynamic(Heard.Get(), &UTelperionReadyListener::Hear);
                Mine.SetPreset(Birch.Species);
            });
            Own.StepYears(1);
            Stage.Check(Heard->Stood == TArray<bool>{ true }, TEXT("a tree made before BeginPlay is told of once"));
            Own.GetOwner()->RouteEndPlay(EEndPlayReason::RemovedFromWorld);
            Own.GetOwner()->PostInitializeComponents();
            Own.GetOwner()->DispatchBeginPlay();
            Own.SetPreset(Birch.Species);
            Stage.Check(Heard->Stood == TArray<bool>{ true, true }, TEXT("a tree planted by the game is told of in every play"));
            Forget();
        }
    };
}

void CheckStart(FTelperionCheckStage& Stage)
{
    // A frame of the game must not have to wait for a core behind a bake.
    int32 Low = 0;
    const int32 Pool = Threads("TelperionBake", Low);
    Stage.Check(Pool == FPlatformMisc::NumberOfWorkerThreadsToSpawn() && Low == Pool,
        FString::Printf(TEXT("%d threads bake, and %d of them give way to the game"), Pool, Low));
    const FStartChecks Checks{ Stage };
    Checks.Same();
    Checks.Order();
    Checks.Asked();
    Checks.Fails();
    Checks.Heeded();
    Checks.Collected();
    Checks.Again();
    Checks.Removed();
    Checks.Stopped();
}
