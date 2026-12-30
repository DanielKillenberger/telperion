// A flower's coarsest level with fewer corners: the card moves each corner of each flower, and a crown has 100,000 of them.
#include "TelperionElementDraft.h"

#include "TelperionSilhouette.h"

namespace
{
    // What a corner belongs to, by its surface coordinate (bloom/stalk.rs, bloom/fruit.rs).
    bool OnStalk(const FStaticMeshBuildVertex& V) { return V.UVs[0].X < -0.5f; }
    bool OnFruit(const FStaticMeshBuildVertex& V) { return V.UVs[0].X > 1.5f; }
    bool OnPetal(const FStaticMeshBuildVertex& V) { return !OnStalk(V) && !OnFruit(V); }

    /** Two triangles on the edge from a petal's foot to the middle of its end, or a stamen's strip. */
    struct FPair
    {
        uint32 Foot = 0u;
        uint32 Middle = 0u;
        /** The first triangle with the second one's far corner for the middle: the whole petal, facing the same way. */
        uint32 Whole[3]{};
        float Area = 0.0f;
        bool bStamen = false;
    };

    float AreaOf(const FTelperionMeshLod& Lod, const uint32* Tri)
    {
        const FVector3f A = Lod.Vertices[Tri[0]].Position;
        return 0.5f * FVector3f::CrossProduct(Lod.Vertices[Tri[1]].Position - A, Lod.Vertices[Tri[2]].Position - A).Size();
    }

    /** What these petals cover on average, seen from everywhere: the measure the core's coarser levels are grown by. */
    float CoverOf(const FTelperionMeshLod& Lod, const TArray<uint32>& Sheets)
    {
        TArray<float> At, UV;
        for (const FStaticMeshBuildVertex& V : Lod.Vertices)
        {
            At.Append({ V.Position.X, V.Position.Y, V.Position.Z });
            UV.Append({ V.UVs[0].X, V.UVs[0].Y });
        }
        return TelperionMeanSilhouette(At.GetData(), UV.GetData(), Sheets.GetData(), Sheets.Num());
    }

    /** False where two triangles are no petal of this form: a corolla grown together, or a petal of more corners. A tube's
     *  wall is pairs too, but each stands on two corners at the foot. */
    bool ReadPair(const FTelperionMeshLod& Lod, const uint32* One, const uint32* Two, FPair& Out)
    {
        TArray<int32, TInlineAllocator<3>> Shared;
        int32 Far = INDEX_NONE;
        for (int32 c = 0; c < 3; ++c)
        {
            if (One[c] == Two[0] || One[c] == Two[1] || One[c] == Two[2])
            {
                Shared.Add(c);
            }
            if (Two[c] != One[0] && Two[c] != One[1] && Two[c] != One[2])
            {
                Far = c;
            }
        }
        if (Shared.Num() != 2 || Far == INDEX_NONE)
        {
            return false;
        }
        auto Along = [&Lod](uint32 i) { return Lod.Vertices[i].UVs[0].X; };
        Out.Area = AreaOf(Lod, One) + AreaOf(Lod, Two);
        Out.bStamen = FMath::Max3(Along(One[0]), Along(One[1]), FMath::Max(Along(One[2]), Along(Two[Far]))) == 0.0f;
        if (Out.bStamen)
        {
            return true;
        }
        if (Along(One[Shared[0]]) != 0.0f)
        {
            Swap(Shared[0], Shared[1]);
        }
        Out.Foot = One[Shared[0]];
        Out.Middle = One[Shared[1]];
        FMemory::Memcpy(Out.Whole, One, sizeof(Out.Whole));
        Out.Whole[Shared[1]] = Two[Far];
        const uint32 Side = One[3 - Shared[0] - Shared[1]];
        return Along(Out.Foot) == 0.0f && FMath::Min3(Along(Out.Middle), Along(Side), Along(Two[Far])) > 0.0f;
    }

    /**
     * Each petal as one triangle, all from one foot where theirs meet. How far the middle of an end stood off the
     * straight edge that is left of it.
     */
    float AppendPetals(FTelperionMeshLod& Lod, const TArray<FPair>& Pairs, TArray<uint32>& Out)
    {
        TArray<uint32> Feet;
        float Off = 0.0f;
        for (const FPair& Pair : Pairs)
        {
            const FVector3f Foot = Lod.Vertices[Pair.Foot].Position;
            const FVector Middle(Lod.Vertices[Pair.Middle].Position);
            TArray<FVector, TInlineAllocator<2>> End;
            const float Near = 0.05f * FMath::Sqrt(Pair.Area);
            const uint32* Known = Feet.FindByPredicate(
                [&](uint32 i) { return FVector3f::Distance(Lod.Vertices[i].Position, Foot) <= Near; });
            const uint32 Own = Known ? *Known : Feet.Add_GetRef(Pair.Foot);
            for (const uint32 i : Pair.Whole)
            {
                if (i == Pair.Foot)
                {
                    Out.Add(Own);
                    continue;
                }
                const FStaticMeshBuildVertex V = Lod.Vertices[i];
                End.Add(FVector(V.Position));
                Out.Add(static_cast<uint32>(Lod.Vertices.Add(V)));
            }
            Off = FMath::Max(Off, static_cast<float>(FMath::PointDistToSegment(Middle, End[0], End[1])));
        }
        return Off;
    }

    /** Grows petals from the flower's base until they cover `Cover`. How far that carries the farthest corner. */
    float GrowTo(FTelperionMeshLod& Lod, const TArray<uint32>& Petals, float Cover)
    {
        const float Now = CoverOf(Lod, Petals);
        const float Scale = Now > 0.0f && Cover > 0.0f ? FMath::Sqrt(Cover / Now) : 1.0f;
        float Reach = 0.0f;
        for (const uint32 i : TSet<uint32>(Petals))
        {
            Reach = FMath::Max(Reach, Lod.Vertices[i].Position.Size());
            Lod.Vertices[i].Position *= Scale;
        }
        return FMath::Abs(Scale - 1.0f) * Reach;
    }

    /**
     * The three-sided stalk and calyx as one flat strip through their rings. The last ring closes the calyx under the
     * petals, and is left out.
     */
    void AppendStalk(const FTelperionMeshLod& Lod, const TArray<uint32>& Tube, TArray<uint32>& Out)
    {
        // Told by the corner's name: its ring times six, and its side (TelperionStalk.ush).
        TMap<int32, uint32> Named;
        TArray<int32> Rings;
        for (const uint32 i : Tube)
        {
            const int32 Name = FMath::RoundToInt32(Lod.Vertices[i].UVs[0].Y);
            Named.Add(Name, i);
            Rings.AddUnique(Name / 6);
        }
        Rings.Sort();
        for (int32 r = 0; r + 2 < Rings.Num(); ++r)
        {
            const uint32* A = Named.Find(6 * Rings[r]);
            const uint32* B = Named.Find(6 * Rings[r] + 2);
            const uint32* C = Named.Find(6 * Rings[r + 1] + 2);
            const uint32* D = Named.Find(6 * Rings[r + 1]);
            if (A && B && C && D)
            {
                Out.Append({ *A, *B, *C, *A, *C, *D });
            }
        }
    }

    /** Only what its triangles name stays. */
    void DropUnused(FTelperionMeshLod& Lod)
    {
        TMap<uint32, uint32> At;
        TArray<FStaticMeshBuildVertex> Used;
        for (uint32& i : Lod.Indices)
        {
            const uint32* Known = At.Find(i);
            i = Known ? *Known : At.Add(i, static_cast<uint32>(Used.Add(Lod.Vertices[i])));
        }
        Lod.Vertices = MoveTemp(Used);
    }
}

float ThinFarFlower(FTelperionMeshLod& Lod)
{
    TArray<uint32> Tube, Fruit, Sheets;
    for (int32 t = 0; t + 2 < Lod.Indices.Num(); t += 3)
    {
        const FStaticMeshBuildVertex& V = Lod.Vertices[Lod.Indices[t]];
        TArray<uint32>& Part = OnStalk(V) ? Tube : OnFruit(V) ? Fruit : Sheets;
        Part.Append(&Lod.Indices[t], 3);
    }
    TArray<FPair> Pairs;
    TArray<uint32> Petals, Stamens;
    float Petalled = 0.0f, Stamened = 0.0f;
    if (Sheets.Num() % 6 != 0)
    {
        return 0.0f;
    }
    for (int32 t = 0; t < Sheets.Num(); t += 6)
    {
        FPair Pair;
        if (!ReadPair(Lod, &Sheets[t], &Sheets[t + 3], Pair))
        {
            return 0.0f;
        }
        (Pair.bStamen ? Stamened : Petalled) += Pair.Area;
        (Pair.bStamen ? Stamens : Petals).Append(&Sheets[t], 6);
        if (!Pair.bStamen)
        {
            Pairs.Add(Pair);
        }
    }
    TArray<uint32> Out;
    const float Cover = CoverOf(Lod, Petals);
    float Off = AppendPetals(Lod, Pairs, Out);
    Off = FMath::Max(Off, GrowTo(Lod, Out, Cover));
    // A cherry's cover a fiftieth of what its petals do. Those of a flower that is mostly stamens stay.
    if (Stamened > 0.05f * Petalled)
    {
        Out.Append(Stamens);
    }
    AppendStalk(Lod, Tube, Out);
    Out.Append(Fruit);
    Lod.Indices = MoveTemp(Out);
    DropUnused(Lod);
    return Off;
}

TArray<FTelperionMeshLod> WithoutPetals(TArray<FTelperionMeshLod> Lods)
{
    for (FTelperionMeshLod& Lod : Lods)
    {
        TArray<uint32> Kept;
        for (int32 t = 0; t + 2 < Lod.Indices.Num(); t += 3)
        {
            if (!OnPetal(Lod.Vertices[Lod.Indices[t]]))
            {
                Kept.Append(&Lod.Indices[t], 3);
            }
        }
        Lod.Indices = MoveTemp(Kept);
    }
    return Lods;
}
