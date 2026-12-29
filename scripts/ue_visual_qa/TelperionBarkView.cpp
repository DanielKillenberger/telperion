#include "TelperionBarkView.h"

namespace
{
    constexpr double SliceCm = 6.0;
    constexpr double StrayCm = 16.0; // farther than this from the trunk below, wood is a limb's
    constexpr double LeafCm = 8.0;
    constexpr double TwigCm = 2.0;

    /** How many of `Points`, each `SizeCm` wide, stand before a trunk seen from `Eye`. */
    int32 Before(const TArray<FVector>& Points, const FVector& Eye, const FVector& Trunk, double RadiusCm, double SizeCm)
    {
        const FVector Ahead = (Trunk - Eye).GetSafeNormal();
        const double Bark = (Trunk - Eye).Size() - RadiusCm;
        int32 Count = 0;
        for (const FVector& Point : Points)
        {
            const double Depth = FVector::DotProduct(Point - Eye, Ahead);
            const double Aside = (Point - Eye - Ahead * Depth).Size();
            Count += Depth > -SizeCm && Depth < Bark - SizeCm && Aside < RadiusCm + SizeCm;
        }
        return Count;
    }
}

FTelperionBarkView FTelperionBarkView::Find(const TArray<FVector>& Wood, const TArray<FVector>& Leaves, const FVector& Foot,
    double HeightCm, const FVector& Wanted, double GapCm)
{
    FTelperionBarkView View;
    View.Trunk = Foot;
    TArray<FVector> Slice;
    for (double Z = SliceCm; Z < HeightCm + SliceCm; Z += SliceCm)
    {
        const double At = FMath::Min(Z, HeightCm);
        Slice = Wood.FilterByPredicate([&](const FVector& P)
            { return FMath::Abs(P.Z - At) < SliceCm && FVector::DistXY(P, View.Trunk) < StrayCm; });
        FVector Sum = FVector::ZeroVector;
        for (const FVector& P : Slice) Sum += P;
        if (!Slice.IsEmpty()) View.Trunk = FVector(Sum.X / Slice.Num(), Sum.Y / Slice.Num(), At);
    }
    TArray<double> Radii;
    for (const FVector& P : Slice) Radii.Add(FVector::DistXY(P, View.Trunk));
    Radii.Sort();
    View.RadiusCm = Radii.IsEmpty() ? 0.0 : Radii[Radii.Num() / 2];

    View.Hiding = MAX_int32;
    for (int32 Step = 0; Step <= 24 && View.Hiding > 0; ++Step)
    {
        const double Turn = 5.0 * ((Step + 1) / 2) * (Step % 2 ? 1 : -1);
        const FVector Side = Wanted.RotateAngleAxis(Turn, FVector::UpVector);
        const FVector Eye = View.Trunk + Side * (View.RadiusCm + GapCm);
        const int32 Hiding = Before(Leaves, Eye, View.Trunk, View.RadiusCm, LeafCm) + Before(Wood, Eye, View.Trunk, View.RadiusCm, TwigCm);
        if (Hiding < View.Hiding)
        {
            View.Hiding = Hiding;
            View.Side = Side;
        }
    }
    return View;
}
