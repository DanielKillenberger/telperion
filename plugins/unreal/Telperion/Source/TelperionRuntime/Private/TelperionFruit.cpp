#include "TelperionFruit.h"

#include "Engine/Texture2D.h"
#include "HAL/PlatformTime.h"
#include "TelperionCoords.h"
#include "TelperionRuntimeModule.h"
#include "TelperionYearBuild.h"
#include "TextureResource.h"
#include "UObject/Package.h"

namespace
{
    constexpr double DaysAYear = 365.0;
    /** Two days whose places are told apart: fruit hung straight between them stays by its path. */
    constexpr double Step = 3.0 / DaysAYear;
    /** The fruit takes at least this long from one day's places to the next. */
    constexpr float GlideSeconds = 0.25f;
    /** A season that goes farther than this in a frame was set by hand, and is not on its way anywhere. */
    constexpr double Jump = 0.1;
    /** A season that stood this long has stopped. */
    constexpr float RestSeconds = 0.5f;
    /** However long a frame was, the fruit goes no farther in it than this allows. */
    constexpr float LongestFrame = 0.1f;

    /** A direction in 24 bits and a share in the exponent, never a number that is none (TelperionFruit.ush). */
    float Pack(const float Axis[3], float Share)
    {
        const FVector3f A = FVector3f(Axis[0], Axis[1], Axis[2]) / FMath::Max(
            FMath::Abs(Axis[0]) + FMath::Abs(Axis[1]) + FMath::Abs(Axis[2]), 1e-9f);
        FVector2f E(A.X, A.Y);
        if (A.Z < 0.0f)
        {
            E = FVector2f((1.0f - FMath::Abs(A.Y)) * (A.X >= 0.0f ? 1.0f : -1.0f),
                (1.0f - FMath::Abs(A.X)) * (A.Y >= 0.0f ? 1.0f : -1.0f));
        }
        auto Bits = [](float V) { return static_cast<uint32>(FMath::Clamp(FMath::RoundToInt((V + 1.0f) * 2047.5f), 0, 4095)); };
        const uint32 X = Bits(E.X);
        const uint32 Out = Bits(E.Y) | (X & 2047u) << 12 | (X >> 11) << 31 |
            static_cast<uint32>(1 + FMath::RoundToInt(FMath::Clamp(Share, 0.0f, 1.0f) * 253.0f)) << 23;
        return FPlatformMath::AsFloat(Out);
    }

    FVector4f PackYear(const TelperionOrganYear& Of)
    {
        return FVector4f(Of.sets, Of.comes, Of.gone, Of.age);
    }

    FVector4f PackSeat(const TelperionOrganYear& Of)
    {
        const int32 Tables = Of.table | FMath::Max(Of.before_table, 0) << 3;
        return FVector4f(static_cast<float>(Tables), Of.before_years, Of.along,
            Of.axis == MAX_uint32 ? -1.0f : static_cast<float>(Of.axis));
    }
}

FTelperionFruit::FTelperionFruit(TelperionFruit* InHandle)
    : Handle(InHandle)
{
    telperion_fruit_view(Handle, &View);
    const int32 Tabled = static_cast<int32>(View.table_count * View.stretches * View.samples * 2u);
    // From a row of its own, so that none is at texel 0, by which the shader knows there are none.
    FirstOrgan = FMath::DivideAndRoundUp(Tabled, Wide) * Wide;
    FirstBandRow = FMath::DivideAndRoundUp(FirstOrgan + 2 * static_cast<int32>(View.organ_count), Wide);
    ShowsFor = View.lasts;
    for (uint32 i = 0u; i < View.organ_count; ++i)
    {
        ShowsFor = FMath::Max(ShowsFor, View.organs[i].table > 0 ? 1.0f : View.organs[i].gone);
    }
}

FTelperionFruit::~FTelperionFruit()
{
    telperion_fruit_free(Handle);
}

FTelperionFruitPtr FTelperionFruit::Of(const TelperionMesh* Mesh)
{
    TelperionFruit* Raw = nullptr;
    if (telperion_mesh_fruit(Mesh, &Raw) != TELPERION_OK || !Raw)
    {
        return nullptr;
    }
    const FTelperionFruitPtr Out(new FTelperionFruit(Raw));
    // The shader looks for its rows by these counts.
    if (Out->View.stretches != 12u || Out->View.samples != 17u || Out->View.table_count > 7u)
    {
        UE_LOG(LogTelperion, Error, TEXT("This tree's fruit is told in tables the plugin does not read."));
        return nullptr;
    }
    return Out;
}

TArray<FVector4f> FTelperionFruit::Band(double Season) const
{
    TArray<TelperionOrganPlace> Stands;
    Stands.SetNumUninitialized(static_cast<int32>(View.organ_count));
    TArray<FVector4f> Out;
    if (telperion_fruit_places(Handle, Season, Stands.GetData(), View.organ_count) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("telperion_fruit_places failed: %s"), *FTelperionSession::LastError());
        return Out;
    }
    Out.SetNumZeroed(BandRows() * Wide);
    for (int32 i = 0; i < Stands.Num(); ++i)
    {
        const TelperionOrganPlace& At = Stands[i];
        Out[i] = FVector4f(At.foot[0], At.foot[1], At.foot[2], Pack(At.axis, At.share));
    }
    return Out;
}

TUniquePtr<FTexturePlatformData> FTelperionFruit::Lay(double Season) const
{
    const int32 High = FMath::Max(BandRow(Bears() ? 3 : 0), 1);
    TArray<FVector4f> Stands;
    if (Bears() && (Stands = Band(Season)).IsEmpty())
    {
        return nullptr;
    }
    TUniquePtr<FTexturePlatformData> Out = MakeUnique<FTexturePlatformData>();
    Out->SizeX = Wide;
    Out->SizeY = High;
    Out->SetNumSlices(1);
    Out->PixelFormat = PF_A32B32G32R32F;
    FTexture2DMipMap* Mip = new FTexture2DMipMap(Wide, High, 1u);
    Out->Mips.Add(Mip);
    Mip->BulkData.Lock(LOCK_READ_WRITE);
    const int64 Bytes = static_cast<int64>(Wide) * High * sizeof(FVector4f);
    FVector4f* Texels = reinterpret_cast<FVector4f*>(Mip->BulkData.Realloc(Bytes));
    FMemory::Memzero(Texels, Bytes);
    FMemory::Memcpy(Texels, View.stages, View.table_count * View.stretches * View.samples * 2u * sizeof(FVector4f));
    for (uint32 i = 0u; i < View.organ_count; ++i)
    {
        Texels[FirstOrgan + 2 * i] = PackYear(View.organs[i]);
        Texels[FirstOrgan + 2 * i + 1] = PackSeat(View.organs[i]);
    }
    for (int32 Slot = 0; Slot < 3 && Bears(); ++Slot)
    {
        FMemory::Memcpy(Texels + BandRow(Slot) * Wide, Stands.GetData(), Stands.Num() * sizeof(FVector4f));
    }
    Mip->BulkData.Unlock();
    return Out;
}

FLinearColor FTelperionFruit::Clock(double Season) const
{
    float Aged[2]{};
    telperion_fruit_age(Handle, Season, Aged);
    return FLinearColor(Aged[0], Aged[1], View.spread, View.lasts);
}

FLinearColor FTelperionFruit::Places(int32 From, int32 To, float Share) const
{
    return Bears()
        ? FLinearColor(static_cast<float>(BandRow(From) * Wide), static_cast<float>(BandRow(To) * Wide), Share, static_cast<float>(FirstOrgan))
        : FLinearColor(0.0f, 0.0f, 0.0f, 0.0f);
}

FLinearColor FTelperionFruit::Form(double Season) const
{
    return FLinearColor(View.load, View.scales_kept, PetalsWithin(Season, 0.0f) ? 1.0f : 0.0f, 0.0f);
}

bool FTelperionFruit::PetalsWithin(double Season, float Room) const
{
    const float Since = Clock(Season).R;
    return Since < View.lasts + Room || Since > 1.0f - Room;
}

bool FTelperionFruit::Shows(double Season) const
{
    return ShowsFor >= 1.0f || Clock(Season).R < ShowsFor;
}

float FTelperionFruit::PetalsAt(double Season, float Opening) const
{
    const float Since = Clock(Season).R;
    if (Opening < -0.5f)
    {
        return Opening < -1.5f || Since < View.lasts ? 1.0f : 0.0f;
    }
    // As TelperionStage of TelperionFruit.ush reads the first table.
    const float Age = FMath::Frac(Since - Opening * View.spread + 4.0f);
    const FVector4f* Rows = reinterpret_cast<const FVector4f*>(View.stages);
    int32 Row = 0;
    while (Row + 1 < static_cast<int32>(View.stretches) && Rows[(Row + 1) * 34 + 1].Y <= Age)
    {
        ++Row;
    }
    const FVector4f* Own = Rows + Row * 34;
    const float X = (Age - Own[1].Y) / Own[1].Z * 16.0f;
    const int32 K = 2 * static_cast<int32>(X);
    return X >= 16.0f ? 0.0f : FMath::Lerp(Own[K].X, Own[K + 2].X, FMath::Frac(X));
}

/** One day's places, laid on a worker. */
struct FTelperionFruitGlide::FJob
{
    double Day = 0.0;
    TArray<FVector4f> Texels;
    std::atomic<bool> bDone{ false };
};

FTelperionFruitGlide::FTelperionFruitGlide(const FTelperionFruitDraft& Draft, const FTelperionFruitGlide* Before)
    : Fruit(Draft.Fruit), Days{ Draft.Season, Draft.Season }, Now(Draft.Season)
{
    if (Before && Fruit->Bears())
    {
        Outrun = Before->Next ? Before->Next : Before->Outrun;
    }
}

bool FTelperionFruitGlide::Halted() const
{
    return Rested > RestSeconds && FMath::Abs(Days[1] - Days[0]) > 1.5 * Step && Days[1] != Now;
}

TOptional<double> FTelperionFruitGlide::Wanted() const
{
    const double Low = FMath::Min(Days[0], Days[1]), High = FMath::Max(Days[0], Days[1]);
    const double Ahead = Way > 0.0 ? High : Low;
    const double Past = (Now - Ahead) * Way;
    // By the time a day stands on the card, the season has gone on.
    const double Lead = FMath::Min(Speed * Latency, Jump);
    const double Stride = FMath::Max(Step, 1.5 * Lead);
    if (Past > Stride || (Now - (Way > 0.0 ? Low : High)) * Way < 0.0)
    {
        return Now + Way * Lead;
    }
    if (Halted())
    {
        return Now;
    }
    return Speed > 0.0 || Past > 0.0 ? TOptional<double>(Ahead + Way * Stride) : TOptional<double>();
}

void FTelperionFruitGlide::Ask(double Day)
{
    Next = MakeShared<FJob, ESPMode::ThreadSafe>();
    Next->Day = Day;
    SentRows = 0;
    AskedAt = FPlatformTime::Seconds();
    ++GTelperionFreeing;
    AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [Job = Next, Of = Fruit]() mutable
    {
        TRACE_CPUPROFILER_EVENT_SCOPE(TelperionLayFruit);
        Job->Texels = Of->Band(Job->Day - FMath::FloorToDouble(Job->Day));
        Job->bDone = true;
        Job.Reset();
        Of.Reset();
        --GTelperionFreeing;
    });
}

void FTelperionFruitGlide::Send(UTexture2D* Texture)
{
    // One tree a frame, whichever asks first. It asks again until all of its day is there.
    static uint64 SentFrame = 0u;
    if (SentFrame == GFrameCounter || !Texture || !Texture->GetResource())
    {
        return;
    }
    SentFrame = GFrameCounter;
    const int32 Rows = Fruit->BandRows();
    const int32 Tenth = FMath::Min(FMath::Max(FMath::DivideAndRoundUp(Rows, 10), 8), Rows - SentRows);
    constexpr uint32 Texel = sizeof(FVector4f);
    const FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(
        0, Fruit->BandRow(Slots[2]) + SentRows, 0, SentRows, FTelperionFruit::Wide, Tenth);
    Texture->UpdateTextureRegions(0, 1u, Region, FTelperionFruit::Wide * Texel, Texel,
        reinterpret_cast<uint8*>(Next->Texels.GetData()),
        [Held = Next](uint8*, const FUpdateTextureRegion2D* Sent) { delete Sent; });
    SentRows += Tenth;
}

void FTelperionFruitGlide::TakeNext()
{
    Latency = FMath::Lerp(Latency, FPlatformTime::Seconds() - AskedAt, 0.5);
    // It stands at one of its two days: the other one's band is free.
    if (Share >= 1.0f)
    {
        Swap(Slots[0], Slots[1]);
        Days[0] = Days[1];
    }
    Swap(Slots[1], Slots[2]);
    Days[1] = Next->Day;
    Share = 0.0f;
    Next.Reset();
}

bool FTelperionFruitGlide::Tick(double Season, float DeltaTime, UTexture2D* Texture)
{
    if (!Fruit->Bears())
    {
        return false;
    }
    const double Turn = Season - (Now - FMath::FloorToDouble(Now));
    const double Off = Turn - FMath::RoundToDouble(Turn);
    // What is under a thirtieth of a second of the year is rounding, or adds up.
    const double Moved = FMath::Abs(Off) < 1e-9 ? 0.0 : Off;
    const float Was = Share;
    const int32 Band = Slots[1];
    Now += Moved;
    Way = Moved == 0.0 ? Way : FMath::Sign(Moved);
    Speed = DeltaTime > 0.0f && FMath::Abs(Moved) < Jump ? FMath::Abs(Moved) / DeltaTime : 0.0;
    Rested = Moved == 0.0 ? Rested + DeltaTime : 0.0f;
    if (Next && Next->bDone.load())
    {
        if (Next->Texels.IsEmpty() || (Halted() && Next->Day != Now))
        {
            Next.Reset();
        }
        else if (SentRows < Fruit->BandRows())
        {
            Send(Texture);
        }
        else if (AtAnEnd())
        {
            TakeNext();
        }
    }
    if (!Next && !(Outrun && !Outrun->bDone.load()))
    {
        Outrun.Reset();
        if (const TOptional<double> Day = Wanted())
        {
            Ask(*Day);
        }
    }
    const double Apart = Days[1] - Days[0];
    float Target = Apart == 0.0 ? 0.0f : static_cast<float>(FMath::Clamp((Now - Days[0]) / Apart, 0.0, 1.0));
    if (Next && Next->Day == Now)
    {
        // From between two days it cannot set out for a third.
        Target = FMath::RoundToFloat(Target);
    }
    const float Most = FMath::Min(DeltaTime, LongestFrame) / GlideSeconds;
    Share += FMath::Clamp(Target - Share, -Most, Most);
    return Share != Was || Band != Slots[1];
}

UTexture2D* MakeTelperionFruitTexture(TUniquePtr<FTexturePlatformData> Texels)
{
    UTexture2D* Out = NewObject<UTexture2D>(GetTransientPackage(), NAME_None, RF_Transient);
    Out->SRGB = false;
    Out->CompressionSettings = TC_HDR_F32;
    Out->Filter = TF_Nearest;
    Out->AddressX = TA_Clamp;
    Out->AddressY = TA_Clamp;
    Out->LODGroup = TEXTUREGROUP_Pixels2D;
    Out->NeverStream = true;
    Out->bNotOfflineProcessed = true;
#if WITH_EDITORONLY_DATA
    Out->MipGenSettings = TMGS_LeaveExistingMips;
#endif
    Out->SetPlatformData(Texels.Release());
    Out->UpdateResource();
    return Out;
}
