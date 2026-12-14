#pragma once

#include "CoreMinimal.h"

/**
 * Exact invertible coordinate conversion between Telperion (right-handed, Y-up,
 * metres: +X right, +Y up, +Z forward) and Unreal Engine 5 (left-handed, Z-up,
 * centimetres: +X forward, +Y right, +Z up).
 *
 * Orthogonal reflection matrix M = [[0, 0, 1], [-1, 0, 0], [0, 1, 0]] (det = -1):
 *   UE_Pos  = (T.z, -T.x, T.y) * 100.0
 *   T_Pos   = (-UE.Y, UE.Z, UE.X) * 0.01
 *   UE_Vec  = (T.z, -T.x, T.y)          (directions, normals, linear accel)
 *   T_Vec   = (-UE.Y, UE.Z, UE.X)
 *   UE_Axial = (-T.z, T.x, -T.y)        (angular velocity/accel: pseudovector sign flip)
 *   T_Axial  = (UE.Y, -UE.Z, -UE.X)
 *   UE_Quat = (-T.z, T.x, -T.y, T.w)    (R_UE = M * R_T * M^T)
 *   T_Quat  = (UE.Y, -UE.Z, -UE.X, UE.W)
 */
namespace TelperionCoords
{
    constexpr float MetersToCm = 100.0f;
    constexpr float CmToMeters = 0.01f;

    FORCEINLINE FVector PositionToUE(const float T[3])
    {
        return FVector(T[2] * MetersToCm, -T[0] * MetersToCm, T[1] * MetersToCm);
    }

    FORCEINLINE void PositionToTelperion(const FVector& UE, float OutT[3])
    {
        OutT[0] = static_cast<float>(-UE.Y * CmToMeters);
        OutT[1] = static_cast<float>(UE.Z * CmToMeters);
        OutT[2] = static_cast<float>(UE.X * CmToMeters);
    }

    FORCEINLINE FVector VectorToUE(const float T[3])
    {
        return FVector(T[2], -T[0], T[1]);
    }

    FORCEINLINE void VectorToTelperion(const FVector& UE, float OutT[3])
    {
        OutT[0] = static_cast<float>(-UE.Y);
        OutT[1] = static_cast<float>(UE.Z);
        OutT[2] = static_cast<float>(UE.X);
    }

    /** Linear acceleration in cm/s^2 (UE) -> m/s^2 (Telperion). */
    FORCEINLINE void AccelToTelperion(const FVector& UEAccelCmPerS2, float OutT[3])
    {
        OutT[0] = static_cast<float>(-UEAccelCmPerS2.Y * CmToMeters);
        OutT[1] = static_cast<float>(UEAccelCmPerS2.Z * CmToMeters);
        OutT[2] = static_cast<float>(UEAccelCmPerS2.X * CmToMeters);
    }

    /** Pseudovector (rotvec, angular velocity/accel) Telperion -> UE. */
    FORCEINLINE FVector AxialToUE(const float T[3])
    {
        return FVector(-T[2], T[0], -T[1]);
    }

    /** Pseudovector (angular velocity/accel in rad/s or rad/s^2) UE -> Telperion. */
    FORCEINLINE void AxialToTelperion(const FVector& UEAxialRad, float OutT[3])
    {
        OutT[0] = static_cast<float>(UEAxialRad.Y);
        OutT[1] = static_cast<float>(-UEAxialRad.Z);
        OutT[2] = static_cast<float>(-UEAxialRad.X);
    }

    FORCEINLINE FQuat QuatToUE(const float T[4])
    {
        return FQuat(-T[2], T[0], -T[1], T[3]).GetNormalized();
    }

    FORCEINLINE void QuatToTelperion(const FQuat& UE, float OutT[4])
    {
        const FQuat Q = UE.GetNormalized();
        OutT[0] = static_cast<float>(Q.Y);
        OutT[1] = static_cast<float>(-Q.Z);
        OutT[2] = static_cast<float>(-Q.X);
        OutT[3] = static_cast<float>(Q.W);
    }

    /** Converts a column-major 4x4 Telperion affine transform (metres) to UE5 FTransform (cm). */
    FORCEINLINE FTransform MatrixToUETransform(const float M[16])
    {
        const float Col0[3] = { M[0], M[1], M[2] };
        const float Col1[3] = { M[4], M[5], M[6] };
        const float Col2[3] = { M[8], M[9], M[10] };
        const float Trans[3] = { M[12], M[13], M[14] };

        // Conjugated basis columns under M: X_ue = M*Col2, Y_ue = -M*Col0, Z_ue = M*Col1.
        const FVector BasisX = VectorToUE(Col2);
        const FVector BasisY = -VectorToUE(Col0);
        const FVector BasisZ = VectorToUE(Col1);
        const FVector Origin = PositionToUE(Trans);

        FMatrix UEMat = FMatrix::Identity;
        UEMat.SetAxes(&BasisX, &BasisY, &BasisZ, &Origin);
        return FTransform(UEMat);
    }
}
