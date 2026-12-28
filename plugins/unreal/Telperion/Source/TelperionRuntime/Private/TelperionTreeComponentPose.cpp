// The limb pose texture the materials bend the tree with, and last frame's, which
// their motion vectors start from.
#include "TelperionTreeComponent.h"

#include "Engine/Texture2D.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/CoreDelegates.h"
#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionRuntimeModule.h"
#include "TelperionTreeDraft.h"
#include "TextureResource.h"

struct UTelperionTreeComponent::FPoseUpload
{
    TArray<float> Pixels;
    int32 SlotCount = 0;
    int32 LiveCount = 0;

    bool HasSlots() const { return SlotCount > 0 || LiveCount > 0; }
};

namespace
{
    constexpr int32 Rows = FTelperionDefaultMaterials::PoseTextureRows;
    constexpr int32 Slots = FTelperionDefaultMaterials::TwigImpulseSlots;

    /** The texels of one pose, addressed by row and column. */
    struct FTexels
    {
        float* Data;
        int32 Width;

        void Set(int32 Row, int32 Column, const FVector& V, float W) const
        {
            float* T = Data + (Row * Width + Column) * 4;
            T[0] = static_cast<float>(V.X);
            T[1] = static_cast<float>(V.Y);
            T[2] = static_cast<float>(V.Z);
            T[3] = W;
        }
    };

    void PackLimbs(const FTexels& Out, const TelperionLimbPose* Poses, int32 Count)
    {
        for (int32 i = 0; i < Count; ++i)
        {
            const TelperionLimbPose& Pose = Poses[i];
            const FQuat Q = TelperionCoords::QuatToUE(Pose.base_quat);
            Out.Set(0, i, TelperionCoords::PositionToUE(Pose.base_rest), Pose.base_rest[3] * TelperionCoords::CmToMeters);
            Out.Set(1, i, TelperionCoords::PositionToUE(Pose.base_world), Pose.base_world[3]);
            Out.Set(2, i, FVector(Q.X, Q.Y, Q.Z), static_cast<float>(Q.W));
            Out.Set(3, i, TelperionCoords::VectorToUE(Pose.dir), Pose.dir[3]);
            Out.Set(4, i, TelperionCoords::AxialToUE(Pose.bend), Pose.bend[3] * TelperionCoords::MetersToCm);
        }
        for (int32 i = Count; i < Out.Width; ++i)
        {
            Out.Set(2, i, FVector::ZeroVector, 1.0f);
            Out.Set(3, i, FVector::UpVector, 0.0f);
        }
    }

    void PackTwigs(const FTexels& Out, const TelperionWindSolver* Solver)
    {
        const TelperionTwigPose* Twigs = nullptr;
        uint32 Count = 0u;
        if (telperion_wind_twig_poses(Solver, &Twigs, &Count) != TELPERION_OK || !Twigs)
        {
            return;
        }
        for (int32 i = 0; i < FMath::Min(static_cast<int32>(Count), Out.Width); ++i)
        {
            const TelperionTwigPose& Twig = Twigs[i];
            Out.Set(5, i, TelperionCoords::AxialToUE(Twig.whip), Twig.core * TelperionCoords::MetersToCm);
            Out.Set(6, i, FVector(Twig.reach, Twig.root, 0.0) * TelperionCoords::MetersToCm, 0.0f);
        }
    }

    /** Returns how many impulse slots are live. */
    int32 PackImpulses(const FTexels& Out, const TelperionWindSolver* Solver)
    {
        const TelperionTwigImpulseSlot* Impulses = nullptr;
        uint32 Count = 0u;
        if (telperion_wind_twig_slots(Solver, &Impulses, &Count) != TELPERION_OK || !Impulses)
        {
            return 0;
        }
        int32 Live = 0;
        for (int32 i = 0; i < FMath::Min(static_cast<int32>(Count), Slots); ++i)
        {
            const TelperionTwigImpulseSlot& Slot = Impulses[i];
            if (Slot.start[3] <= 0.0f)
            {
                continue;
            }
            Out.Set(7, Live, TelperionCoords::PositionToUE(Slot.start), Slot.start[3] * TelperionCoords::MetersToCm);
            Out.Set(8, Live, TelperionCoords::VectorToUE(Slot.span) * TelperionCoords::MetersToCm,
                Slot.span[3] * TelperionCoords::CmToMeters * TelperionCoords::CmToMeters);
            Out.Set(9, Live, TelperionCoords::VectorToUE(Slot.flex), 0.0f);
            ++Live;
        }
        return Live;
    }

    /** Every row of a narrower pose at its own columns, and rest poses past them. */
    void Widen(const TArray<float>& From, int32 Width, TArray<float>& Out)
    {
        Out.Reset();
        Out.SetNumZeroed(Width * Rows * 4);
        PackLimbs(FTexels{ Out.GetData(), Width }, nullptr, 0);
        const int32 Narrow = From.Num() / (Rows * 4);
        for (int32 Row = 0; Row < Rows; ++Row)
        {
            FMemory::Memcpy(&Out[Row * Width * 4], &From[Row * Narrow * 4], Narrow * 4 * sizeof(float));
        }
    }

    UTexture2D* MakePoseTexture(int32 Width)
    {
        UTexture2D* Tex = UTexture2D::CreateTransient(Width, Rows, PF_A32B32G32R32F);
        if (!Tex)
        {
            return nullptr;
        }
        Tex->SRGB = false;
        Tex->CompressionSettings = TC_HDR_F32;
        Tex->Filter = TF_Nearest;
        Tex->AddressX = TA_Clamp;
        Tex->AddressY = TA_Clamp;
        Tex->LODGroup = TEXTUREGROUP_Pixels2D;
        Tex->NeverStream = true;
#if WITH_EDITORONLY_DATA
        Tex->MipGenSettings = TMGS_NoMipmaps;
#endif
        FTexture2DMipMap& Mip = Tex->GetPlatformData()->Mips[0];
        if (float* Pixels = static_cast<float*>(Mip.BulkData.Lock(LOCK_READ_WRITE)))
        {
            FMemory::Memzero(Pixels, static_cast<size_t>(Width) * Rows * 4u * sizeof(float));
            PackLimbs(FTexels{ Pixels, Width }, nullptr, 0);
        }
        Mip.BulkData.Unlock();
        Tex->UpdateResource();
        return Tex;
    }
}

void UTelperionTreeComponent::OnRegister()
{
    Super::OnRegister();
    // A frame may upload no pose (the game is paused, or the component ticks at an
    // interval), and what stands still must not keep last upload's motion.
    BeginFrameHandle = FCoreDelegates::OnBeginFrame.AddUObject(this, &UTelperionTreeComponent::KeepLastFramesPose);
}

void UTelperionTreeComponent::OnUnregister()
{
    FCoreDelegates::OnBeginFrame.Remove(BeginFrameHandle);
    BeginFrameHandle.Reset();
    Super::OnUnregister();
}

bool UTelperionTreeComponent::EnsureLimbPoseTexture(uint32 PoseCount)
{
    // Keep capacity across contact churn, including on tiny saplings.
    const uint32 Required = static_cast<uint32>(Slots + FMath::Max(8, LiveColliders.Num()));
    const int32 Width = FMath::Max(LimbPoseTextureWidth,
        static_cast<int32>(FMath::RoundUpToPowerOfTwo(FMath::Max(PoseCount, Required))));
    if (LimbPoseTexture && LimbPoseTexturePrev && LimbPoseTextureWidth == Width)
    {
        return true;
    }
    UTexture2D* Now = MakePoseTexture(Width);
    UTexture2D* Before = MakePoseTexture(Width);
    if (!Now || !Before)
    {
        UE_LOG(LogTelperion, Error, TEXT("Could not allocate %d x %d limb and contact textures"), Width, Rows);
        return false;
    }
    LimbPoseTexture = Now;
    LimbPoseTexturePrev = Before;
    LimbPoseTextureWidth = Width;
    WidenPoses();
    BindLimbPoseParameters();
    return true;
}

void UTelperionTreeComponent::WidenPoses()
{
    if (!DrawnPose.IsValid())
    {
        ForgetPoses();
        return;
    }
    // More colliders than before, but the same tree: its motion goes on.
    auto Wide = [this](const FPosePtr& Pose)
    {
        const FPosePtr Out = FreePoseUpload();
        Widen(Pose->Pixels, LimbPoseTextureWidth, Out->Pixels);
        Out->SlotCount = Pose->SlotCount;
        Out->LiveCount = Pose->LiveCount;
        return Out;
    };
    const bool bStill = LastFramesPose == DrawnPose;
    DrawnPose = Wide(DrawnPose);
    LastFramesPose = bStill || !LastFramesPose.IsValid() ? DrawnPose : Wide(LastFramesPose);
    SendPose(LimbPoseTexture, DrawnPose, nullptr);
    SendPose(LimbPoseTexturePrev, LastFramesPose, nullptr);
}

void UTelperionTreeComponent::ForgetPoses()
{
    DrawnPose.Reset();
    LastFramesPose.Reset();
    SeedFrame = GFrameCounter;
}

UTelperionTreeComponent::FPosePtr UTelperionTreeComponent::FreePoseUpload()
{
    // The render thread holds a reference until its copy completes, and the two textures' poses one each.
    const FPosePtr* Free = PoseUploads.FindByPredicate([](const FPosePtr& Item) { return Item.IsUnique(); });
    return Free ? *Free : PoseUploads.Add_GetRef(MakeShared<FPoseUpload, ESPMode::ThreadSafe>());
}

void UTelperionTreeComponent::SendPose(UTexture2D* Texture, const FPosePtr& Pose, const FPosePtr& Held)
{
    if (!Texture || !Texture->GetResource())
    {
        return;
    }
    // Rows 6 to 9 stay as they are while no impulse or collider comes or goes.
    const uint32 Height = Held.IsValid() && !Held->HasSlots() && !Pose->HasSlots() ? 6u : static_cast<uint32>(Rows);
    const uint32 Width = static_cast<uint32>(LimbPoseTextureWidth);
    const FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(0, 0, 0, 0, Width, Height);
    Texture->UpdateTextureRegions(
        0, 1u, Region, Width * 4u * sizeof(float), 4u * sizeof(float), reinterpret_cast<uint8*>(Pose->Pixels.GetData()),
        [Pose](uint8*, const FUpdateTextureRegion2D* Sent) { delete Sent; });
}

void UTelperionTreeComponent::KeepLastFramesPose()
{
    if (PoseFrame == GFrameCounter)
    {
        return;
    }
    PoseFrame = GFrameCounter;
    if (DrawnPose.IsValid() && LastFramesPose != DrawnPose)
    {
        SendPose(LimbPoseTexturePrev, DrawnPose, LastFramesPose);
        LastFramesPose = DrawnPose;
        BindPoseCounts();
    }
}

void UTelperionTreeComponent::UpdateLimbPoseTexture(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    if (!EnsureLimbPoseTexture(PoseCount))
    {
        return;
    }
    KeepLastFramesPose();
    const FPosePtr Pose = FreePoseUpload();
    Pose->Pixels.Reset();
    Pose->Pixels.SetNumZeroed(LimbPoseTextureWidth * Rows * 4);
    const FTexels Out{ Pose->Pixels.GetData(), LimbPoseTextureWidth };
    PackLimbs(Out, Poses, FMath::Min(static_cast<int32>(PoseCount), LimbPoseTextureWidth));
    PackTwigs(Out, Solver.Get());
    const int32 Impulses = PackImpulses(Out, Solver.Get());
    Pose->SlotCount = bUseCpuPoseFallback ? 0 : Impulses;
    Pose->LiveCount = bUseCpuPoseFallback ? 0 : LiveColliders.Num();
    for (int32 i = 0; i < Pose->LiveCount; ++i)
    {
        const FLiveCollider& Cl = LiveColliders[i];
        Out.Set(7, Slots + i, FVector(Cl.Center), Cl.Radius);
        Out.Set(8, Slots + i, FVector(Cl.Push), Drawn.IsValid() ? Drawn->BladeReachCm : 0.0f);
        Out.Set(9, Slots + i, FVector(Cl.Travel), 0.0f);
    }
    SendPose(LimbPoseTexture, Pose, DrawnPose);
    DrawnPose = Pose;
    if (SeedFrame == GFrameCounter)
    {
        // Another tree's limbs than last frame's: they have not moved from anywhere.
        SendPose(LimbPoseTexturePrev, Pose, LastFramesPose);
        LastFramesPose = Pose;
    }
    BindPoseCounts();
}

void UTelperionTreeComponent::BindPoseCounts()
{
    const FIntVector4 Counts(
        DrawnPose.IsValid() ? DrawnPose->SlotCount : 0, DrawnPose.IsValid() ? DrawnPose->LiveCount : 0,
        LastFramesPose.IsValid() ? LastFramesPose->SlotCount : 0, LastFramesPose.IsValid() ? LastFramesPose->LiveCount : 0);
    static const FName Names[] = { TEXT("TwigSlotCount"), TEXT("LiveCount"), TEXT("TwigSlotCountPrev"), TEXT("LiveCountPrev") };
    for (int32 i = 0; i < 4; ++i)
    {
        if (Counts[i] == BoundPoseCounts[i])
        {
            continue;
        }
        for (UMaterialInstanceDynamic* MID : { BarkMID.Get(), LeafMID.Get(), FlowerMID.Get(), CutWoodMID.Get() })
        {
            if (MID)
            {
                MID->SetScalarParameterValue(Names[i], static_cast<float>(Counts[i]));
            }
        }
    }
    BoundPoseCounts = Counts;
}

void UTelperionTreeComponent::BindLimbPoseParameters()
{
    // When CPU pose fallback owns deformation, bind the 1x10 identity pose texture so
    // any WPO material (including default foliage alongside custom bark) produces exact
    // zero GPU displacement instead of double-deforming geometry.
    const bool bLive = !bUseCpuPoseFallback && LimbPoseTexture && LimbPoseTexturePrev;
    UTexture2D* Identity = BuiltInIdentityPoseTexture
        ? BuiltInIdentityPoseTexture.Get()
        : FTelperionDefaultMaterials::GetIdentityPoseTexture();
    UTexture2D* Now = bLive ? LimbPoseTexture.Get() : Identity;
    UTexture2D* Before = bLive ? LimbPoseTexturePrev.Get() : Identity;
    for (UMaterialInstanceDynamic* MID : { BarkMID.Get(), LeafMID.Get(), FlowerMID.Get(), CutWoodMID.Get() })
    {
        if (MID && Now)
        {
            MID->SetTextureParameterValue(TEXT("LimbPoseTex"), Now);
            MID->SetTextureParameterValue(TEXT("LimbPoseTexPrev"), Before);
            MID->SetScalarParameterValue(TEXT("LimbPoseTexWidth"), bLive ? static_cast<float>(LimbPoseTextureWidth) : 1.0f);
        }
    }
    BoundPoseCounts = FIntVector4(-1, -1, -1, -1);
    BindPoseCounts();
}
