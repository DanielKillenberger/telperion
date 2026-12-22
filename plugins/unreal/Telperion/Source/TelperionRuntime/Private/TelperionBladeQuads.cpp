#include "TelperionElementDraft.h"

namespace
{
    /** The connected pieces of a level: one per blade. */
    struct FBlade
    {
        TArray<int32> Verts;
        int32 Triangles = 0;
    };

    TArray<FBlade> SplitBlades(const FTelperionMeshLod& Lod)
    {
        TArray<int32> Parent;
        Parent.SetNumUninitialized(Lod.Vertices.Num());
        for (int32 i = 0; i < Parent.Num(); ++i)
        {
            Parent[i] = i;
        }
        auto Root = [&Parent](int32 X)
        {
            while (Parent[X] != X)
            {
                Parent[X] = Parent[Parent[X]];
                X = Parent[X];
            }
            return X;
        };
        for (int32 t = 0; t + 2 < Lod.Indices.Num(); t += 3)
        {
            const int32 A = Root(static_cast<int32>(Lod.Indices[t]));
            Parent[Root(static_cast<int32>(Lod.Indices[t + 1]))] = A;
            Parent[Root(static_cast<int32>(Lod.Indices[t + 2]))] = A;
        }
        TMap<int32, FBlade> Pieces;
        for (int32 i = 0; i < Parent.Num(); ++i)
        {
            Pieces.FindOrAdd(Root(i)).Verts.Add(i);
        }
        for (int32 t = 0; t + 2 < Lod.Indices.Num(); t += 3)
        {
            Pieces[Root(static_cast<int32>(Lod.Indices[t]))].Triangles += 1;
        }
        TArray<FBlade> Blades;
        Pieces.GenerateValueArray(Blades);
        return Blades;
    }

    /** The plane P(u, v) = Origin + Along u + Across v nearest a blade's vertices. */
    struct FBladePlane
    {
        FVector2d Min = FVector2d(1e9, 1e9);
        FVector2d Max = FVector2d(-1e9, -1e9);
        FVector Origin, Along, Across;
        FVector Normal = FVector::ZeroVector;
        /** The vertex whose frame and seat the quad takes: one on the blade, not its stalk. */
        int32 Frame = INDEX_NONE;

        bool Fit(const TArray<FStaticMeshBuildVertex>& Vertices, const FBlade& Blade)
        {
            double S00 = 0.0, S01 = 0.0, S02 = 0.0, S11 = 0.0, S12 = 0.0, S22 = 0.0;
            FVector B0 = FVector::ZeroVector, B1 = FVector::ZeroVector, B2 = FVector::ZeroVector;
            for (int32 Index : Blade.Verts)
            {
                const FStaticMeshBuildVertex& V = Vertices[Index];
                const FVector2d UV(V.UVs[0]);
                const FVector P(V.Position);
                Min = FVector2d::Min(Min, UV);
                Max = FVector2d::Max(Max, UV);
                Normal += FVector(V.TangentZ);
                if (Frame == INDEX_NONE || (UV.X > 0.0 && Vertices[Frame].UVs[0].X <= 0.0f))
                {
                    Frame = Index;
                }
                S00 += 1.0;
                S01 += UV.X;
                S02 += UV.Y;
                S11 += UV.X * UV.X;
                S12 += UV.X * UV.Y;
                S22 += UV.Y * UV.Y;
                B0 += P;
                B1 += P * UV.X;
                B2 += P * UV.Y;
            }
            const double C00 = S11 * S22 - S12 * S12;
            const double C01 = S02 * S12 - S01 * S22;
            const double C02 = S01 * S12 - S02 * S11;
            const double Det = S00 * C00 + S01 * C01 + S02 * C02;
            if (Max.X - Min.X <= 0.3 || Max.Y - Min.Y <= 0.3 || FMath::Abs(Det) < 1e-9)
            {
                return false;
            }
            const double C11 = S00 * S22 - S02 * S02;
            const double C12 = S01 * S02 - S00 * S12;
            const double C22 = S00 * S11 - S01 * S01;
            Origin = (B0 * C00 + B1 * C01 + B2 * C02) / Det;
            Along = (B0 * C01 + B1 * C11 + B2 * C12) / Det;
            Across = (B0 * C02 + B1 * C12 + B2 * C22) / Det;
            return Along.SquaredLength() >= 1e-6 && Across.SquaredLength() >= 1e-6;
        }
    };

    void AddQuad(const TArray<FStaticMeshBuildVertex>& Vertices, const FBladePlane& Plane, int32 NumUVChannels,
        FTelperionMeshLod& Out)
    {
        FVector Normal = FVector::CrossProduct(Plane.Along, Plane.Across).GetSafeNormal();
        const bool bFlip = FVector::DotProduct(Normal, Plane.Normal) < 0.0;
        Normal = Normal.IsNearlyZero() ? FVector::UpVector : (bFlip ? -Normal : Normal);
        FStaticMeshBuildVertex V = Vertices[Plane.Frame];
        V.Color = FColor::White;
        V.TangentZ = FVector3f(Normal);
        V.TangentX = FVector3f(Plane.Along).GetSafeNormal();
        V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX).GetSafeNormal();
        for (int32 ch = NumUVChannels; ch < MAX_STATIC_TEXCOORDS; ++ch)
        {
            V.UVs[ch] = FVector2f::ZeroVector;
        }
        const uint32 Base = static_cast<uint32>(Out.Vertices.Num());
        const FVector2d Corners[4] = {
            Plane.Min, { Plane.Max.X, Plane.Min.Y }, Plane.Max, { Plane.Min.X, Plane.Max.Y } };
        for (const FVector2d& Corner : Corners)
        {
            V.Position = FVector3f(Plane.Origin + Plane.Along * Corner.X + Plane.Across * Corner.Y);
            V.UVs[0] = FVector2f(Corner);
            Out.Vertices.Add(V);
        }
        if (bFlip)
        {
            Out.Indices.Append({ Base, Base + 2u, Base + 1u, Base, Base + 3u, Base + 2u });
        }
        else
        {
            Out.Indices.Append({ Base, Base + 1u, Base + 2u, Base, Base + 2u, Base + 3u });
        }
    }

    /** Every second quad, scaled so the canopy keeps its area at half the cost. */
    FTelperionMeshLod HalveQuads(const FTelperionMeshLod& Quads)
    {
        FTelperionMeshLod Out;
        Out.ScreenSize = FMath::Clamp(Quads.ScreenSize * 0.55f, 0.004f, Quads.ScreenSize * 0.75f);
        for (int32 q = 0; 4 * q < Quads.Vertices.Num(); q += 2)
        {
            const FStaticMeshBuildVertex* Src = &Quads.Vertices[4 * q];
            const FVector3f Center =
                0.25f * (Src[0].Position + Src[1].Position + Src[2].Position + Src[3].Position);
            const uint32 Base = static_cast<uint32>(Out.Vertices.Num());
            for (int32 c = 0; c < 4; ++c)
            {
                FStaticMeshBuildVertex V = Src[c];
                V.Position = Center + (V.Position - Center) * UE_SQRT_2;
                Out.Vertices.Add(V);
            }
            for (int32 i = 0; i < 6; ++i)
            {
                Out.Indices.Add(Base + Quads.Indices[6 * q + i] - static_cast<uint32>(4 * q));
            }
        }
        return Out;
    }
}

void AppendBladeQuads(const FTelperionElementSource& Source, float CoarsestDeviationM, TArray<FTelperionMeshLod>& Lods)
{
    // A blade whose outline fills its card carries its shape in vertices, not in the atlas.
    if (!Source.Frames || Source.AlphaCoverage >= 0.92f || Lods.Num() >= MAX_STATIC_MESH_LODS ||
        Lods.Last().Triangles() <= 8)
    {
        return;
    }
    const FTelperionMeshLod& Base = Lods.Last();
    const int32 NumUVChannels = Source.Pivots ? 5 : 3;
    FTelperionMeshLod Quads;
    for (const FBlade& Blade : SplitBlades(Base))
    {
        FBladePlane Plane;
        if (Blade.Triangles >= 3 && Blade.Verts.Num() >= 4 && Plane.Fit(Base.Vertices, Blade))
        {
            AddQuad(Base.Vertices, Plane, NumUVChannels, Quads);
        }
    }
    if (Quads.Indices.Num() < 6 || Quads.Indices.Num() * 2 > Base.Indices.Num())
    {
        return;
    }
    const float PixelError = FMath::Clamp(Source.LodPixelError, 0.25f, 8.0f);
    const float DeviationM = FMath::Max(CoarsestDeviationM * 1.75f, 0.015f);
    Quads.ScreenSize = FMath::Clamp(ScreenSizeAt(Source.RadiusM(), DeviationM, PixelError),
        0.005f, FMath::Min(Base.ScreenSize * 0.80f, 0.20f));
    const bool bManyBlades = Quads.Vertices.Num() > 16;
    Lods.Add(MoveTemp(Quads));
    if (bManyBlades && Lods.Num() < MAX_STATIC_MESH_LODS)
    {
        Lods.Add(HalveQuads(Lods.Last()));
    }
}
