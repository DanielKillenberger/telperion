#pragma once

#include "TelperionCoords.h"
#include "TelperionCut.h"
#include "TelperionFFIWrappers.h"
#include "TelperionRuntimeModule.h"

/** A cut as the component keeps it, in centimetres, and as the core makes it. */
namespace TelperionCuts
{
    inline void AddPlane(FTelperionCutRecord& Record, const float Point[3], const float Normal[3])
    {
        Record.Points.Add(TelperionCoords::PositionToUE(Point));
        Record.Normals.Add(TelperionCoords::VectorToUE(Normal));
    }

    inline FTelperionCutRecord RecordOf(const TelperionCutRegion& Region, ETelperionCutTool Tool, uint32 Age)
    {
        FTelperionCutRecord Out;
        Out.AgeYears = static_cast<int32>(Age);
        Out.Tool = Tool;
        if (Region.kind == TELPERION_CUT_HALF_SPACE)
        {
            AddPlane(Out, Region.origin, Region.normal);
        }
        for (uint32 i = 0u; Region.kind == TELPERION_CUT_PLANES && i < Region.plane_count; ++i)
        {
            AddPlane(Out, Region.plane_points[i], Region.plane_normals[i]);
        }
        return Out;
    }

    /** False for a record without a plane, or with more than the core takes, or none it can read. */
    inline bool RegionOf(const FTelperionCutRecord& Record, TelperionCutRegion& Out)
    {
        const int32 Planes = Record.Points.Num();
        if (Planes < 1 || Planes > static_cast<int32>(TELPERION_CUT_MAX_PLANES) || Record.Normals.Num() != Planes)
        {
            return false;
        }
        Out = TelperionCutRegion{};
        Out.kind = TELPERION_CUT_PLANES;
        Out.plane_count = static_cast<uint32>(Planes);
        for (int32 i = 0; i < Planes; ++i)
        {
            const FVector Normal = Record.Normals[i].GetSafeNormal();
            if (Record.Points[i].ContainsNaN() || Record.Normals[i].ContainsNaN() || Normal.IsZero())
            {
                return false;
            }
            TelperionCoords::PositionToTelperion(Record.Points[i], Out.plane_points[i]);
            TelperionCoords::VectorToTelperion(Normal, Out.plane_normals[i]);
        }
        return true;
    }

    /** Grows a new session through its cuts, each made in its year. It is left at the year of the last. */
    inline bool Grow(TelperionSession* Session, const TArray<FTelperionCutRecord>& Cuts, int32 LastAge)
    {
        TArray<FTelperionCutRecord> InOrder = Cuts;
        InOrder.StableSort([](const FTelperionCutRecord& A, const FTelperionCutRecord& B) { return A.AgeYears < B.AgeYears; });
        for (const FTelperionCutRecord& Cut : InOrder)
        {
            TelperionCutRegion Region{};
            TelperionCutTool Tool{};
            uint32 Age = telperion_session_age(Session);
            if (Cut.AgeYears < 1 || Cut.AgeYears > LastAge || !RegionOf(Cut, Region))
            {
                UE_LOG(LogTelperion, Error, TEXT("A cut at age %d with %d planes does not fit a tree of %d years"),
                    Cut.AgeYears, Cut.Points.Num(), LastAge);
                return false;
            }
            const uint32 Years = static_cast<uint32>(Cut.AgeYears) - Age;
            if ((Years > 0u && telperion_session_step_year(Session, Years, &Age) != TELPERION_OK) ||
                telperion_cut_tool(static_cast<uint32>(Cut.Tool), &Tool) != TELPERION_OK ||
                telperion_session_cut(Session, &Region, &Tool, nullptr) != TELPERION_OK)
            {
                UE_LOG(LogTelperion, Error, TEXT("Growing the tree with its cuts failed: %s"), *FTelperionSession::LastError());
                return false;
            }
        }
        return true;
    }
}
