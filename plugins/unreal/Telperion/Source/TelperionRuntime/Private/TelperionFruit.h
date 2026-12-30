#pragma once

#include "CoreMinimal.h"
#include "TelperionFFIWrappers.h"

class UTexture2D;
struct FTexturePlatformData;

/**
 * A tree's flowers through the year, as TelperionFruit.ush reads them from one texture:
 * tables of how far a flower and its fruit are at every age and, on a tree that bears fruit,
 * each organ's own year and three bands of where every organ stands on one day. The core
 * answers all of it, on any thread. It keeps the fruit after the tree is cut or gone.
 */
class FTelperionFruit
{
public:
    /** Null on a tree without flowers and on one built for a single day. */
    static TSharedPtr<const FTelperionFruit, ESPMode::ThreadSafe> Of(const TelperionMesh* Mesh);
    ~FTelperionFruit();
    UE_NONCOPYABLE(FTelperionFruit)

    /** Whether it bears fruit, which swings with the season. Any other tree's flowers stay where they were built. */
    bool Bears() const { return View.organ_count > 0u; }
    /** The whole texture, with the bands of `Season`. Null where the core refuses. */
    TUniquePtr<FTexturePlatformData> Lay(double Season) const;
    /** The texels of one band as they stand at `Season`; empty where the core refuses. */
    TArray<FVector4f> Band(double Season) const;
    int32 BandRows() const { return FMath::DivideAndRoundUp(static_cast<int32>(View.organ_count), Wide); }
    int32 BandRow(int32 Slot) const { return FirstBandRow + Slot * BandRows(); }

    /** Clock and Places of TelperionFruit.ush at `Season`, where the bands `From` and `To` hold it `Share` apart. */
    FLinearColor Clock(double Season) const;
    FLinearColor Places(int32 From, int32 To, float Share) const;
    /** What the fruit weighs, how far its inner petals are its scales, and whether petals can show at `Season`. */
    FLinearColor Form(double Season) const;
    /** Whether petals can show at `Season`, or do within `Room` of a year before or after it. */
    bool PetalsWithin(double Season, float Room) const;
    FLinearColor Skin() const { return FLinearColor(View.skin_rgb[0], View.skin_rgb[1], View.skin_rgb[2], View.skin_roughness); }
    /** Whether anything of a flower or a fruit is there at `Season`. */
    bool Shows(double Season) const;
    /** How large the petals of a flower that opens at `Opening` are, for the CPU pose; a rachis's are 1 while it stands. */
    float PetalsAt(double Season, float Opening) const;

    static constexpr int32 Wide = 1024;

private:
    explicit FTelperionFruit(TelperionFruit* InHandle);

    TelperionFruit* const Handle;
    TelperionFruitView View{};
    int32 FirstOrgan = 0;
    int32 FirstBandRow = 0;
    /** The share of the year from the first flower to the last fruit's fall; 1 where some hang for years. */
    float ShowsFor = 0.0f;
};

using FTelperionFruitPtr = TSharedPtr<const FTelperionFruit, ESPMode::ThreadSafe>;

/** What a draft carries of its fruit: the texture's texels, laid for the season it was drafted in. */
struct FTelperionFruitDraft
{
    FTelperionFruitPtr Fruit;
    TUniquePtr<FTexturePlatformData> Texels;
    double Season = 0.0;
};

/**
 * Keeps one tree's fruit gliding with its season. The card holds where all of it stands on two
 * days and hangs it between them; a worker lays the next day while the season moves, and a
 * tenth of it goes to the card a frame, of one tree at a time. What is not ready is waited
 * for: the fruit holds where it is, and glides from there.
 */
class FTelperionFruitGlide
{
public:
    /** Takes over from `Before`, whose last day may still be with a worker. */
    FTelperionFruitGlide(const FTelperionFruitDraft& Draft, const FTelperionFruitGlide* Before);

    /** Follows the season to `Season`. True when Places changed. */
    bool Tick(double Season, float DeltaTime, UTexture2D* Texture);
    FLinearColor Places() const { return Fruit->Places(Slots[0], Slots[1], Share); }
    /** UTelperionTreeComponent::GetFruitDays. */
    FVector2D DaysOff(double Season) const
    {
        const double Off = FMath::Lerp(Days[0], Days[1], static_cast<double>(Share)) - Season;
        return 365.0 * FVector2D(FMath::Abs(Off - FMath::RoundToDouble(Off)), AtAnEnd() ? 0.0 : FMath::Abs(Days[1] - Days[0]));
    }

private:
    struct FJob;

    bool AtAnEnd() const { return Share <= 0.0f || Share >= 1.0f; }
    void Ask(double Day);
    void Send(UTexture2D* Texture);
    void TakeNext();
    /** Whether a fast season, which took long steps, stopped between two of them: then the day itself is laid. */
    bool Halted() const;
    /** The day to lay next, where one is wanted. */
    TOptional<double> Wanted() const;

    FTelperionFruitPtr Fruit;
    /** The bands of the two days it hangs between, and the one being filled. */
    int32 Slots[3] = { 0, 1, 2 };
    /** Those days in years, counted on past the turn of the year. */
    double Days[2];
    double Now;
    /** How far from the first of them to the second it is drawn. */
    float Share = 0.0f;
    /** Years a second, and which way the season last went. */
    double Speed = 0.0;
    double Way = 1.0;
    /** For how long it has stood, in seconds. */
    float Rested = 0.0f;
    TSharedPtr<FJob, ESPMode::ThreadSafe> Next;
    /** A day asked for the tree as it was before: nothing more is asked until that is done. */
    TSharedPtr<FJob, ESPMode::ThreadSafe> Outrun;
    int32 SentRows = 0;
    double AskedAt = 0.0;
    /** How long the last day took from asking to standing on the card. */
    double Latency = 0.3;
};

/** A floating-point texture read texel by texel, from texels a worker laid. */
UTexture2D* MakeTelperionFruitTexture(TUniquePtr<FTexturePlatformData> Texels);
