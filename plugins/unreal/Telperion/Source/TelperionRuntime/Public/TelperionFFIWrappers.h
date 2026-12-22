#pragma once

#include "CoreMinimal.h"

extern "C" {
#include "telperion.h"
}

/**
 * RAII wrappers over Telperion's opaque C99 FFI handles, move-only but for the mesh.
 */
class TELPERIONRUNTIME_API FTelperionSession
{
public:
    FTelperionSession() = default;
    explicit FTelperionSession(TelperionSession* InHandle) : Handle(InHandle) {}
    ~FTelperionSession() { Reset(); }

    FTelperionSession(const FTelperionSession&) = delete;
    FTelperionSession& operator=(const FTelperionSession&) = delete;

    FTelperionSession(FTelperionSession&& Other) noexcept : Handle(Other.Handle)
    {
        Other.Handle = nullptr;
    }
    FTelperionSession& operator=(FTelperionSession&& Other) noexcept
    {
        if (this != &Other)
        {
            Reset();
            Handle = Other.Handle;
            Other.Handle = nullptr;
        }
        return *this;
    }

    void Reset(TelperionSession* NewHandle = nullptr)
    {
        if (Handle != nullptr)
        {
            telperion_session_free(Handle);
        }
        Handle = NewHandle;
    }

    bool IsValid() const { return Handle != nullptr; }
    TelperionSession* Get() const { return Handle; }

    static FString LastError()
    {
        const char* Err = telperion_last_error();
        return Err ? FString(UTF8_TO_TCHAR(Err)) : FString();
    }

private:
    TelperionSession* Handle = nullptr;
};

/** A built mesh is never written again, so its owners share it, across threads too. */
class TELPERIONRUNTIME_API FTelperionMesh
{
public:
    FTelperionMesh() = default;
    explicit FTelperionMesh(TelperionMesh* InHandle) { Reset(InHandle); }

    void Reset(TelperionMesh* NewHandle = nullptr)
    {
        Shared = NewHandle ? MakeShared<FOwner, ESPMode::ThreadSafe>(NewHandle) : TSharedPtr<FOwner, ESPMode::ThreadSafe>();
    }

    bool IsValid() const { return Shared.IsValid(); }
    TelperionMesh* Get() const { return Shared.IsValid() ? Shared->Handle : nullptr; }

private:
    struct FOwner
    {
        explicit FOwner(TelperionMesh* InHandle) : Handle(InHandle) {}
        ~FOwner() { telperion_mesh_free(Handle); }
        UE_NONCOPYABLE(FOwner)

        TelperionMesh* const Handle;
    };

    TSharedPtr<FOwner, ESPMode::ThreadSafe> Shared;
};

class TELPERIONRUNTIME_API FTelperionWindSolver
{
public:
    FTelperionWindSolver() = default;
    explicit FTelperionWindSolver(TelperionWindSolver* InHandle) : Handle(InHandle) {}
    ~FTelperionWindSolver() { Reset(); }

    FTelperionWindSolver(const FTelperionWindSolver&) = delete;
    FTelperionWindSolver& operator=(const FTelperionWindSolver&) = delete;

    FTelperionWindSolver(FTelperionWindSolver&& Other) noexcept : Handle(Other.Handle)
    {
        Other.Handle = nullptr;
    }
    FTelperionWindSolver& operator=(FTelperionWindSolver&& Other) noexcept
    {
        if (this != &Other)
        {
            Reset();
            Handle = Other.Handle;
            Other.Handle = nullptr;
        }
        return *this;
    }

    void Reset(TelperionWindSolver* NewHandle = nullptr)
    {
        if (Handle != nullptr)
        {
            telperion_wind_free(Handle);
        }
        Handle = NewHandle;
    }

    bool IsValid() const { return Handle != nullptr; }
    TelperionWindSolver* Get() const { return Handle; }

private:
    TelperionWindSolver* Handle = nullptr;
};

class TELPERIONRUNTIME_API FTelperionBakedMaps
{
public:
    FTelperionBakedMaps() = default;
    explicit FTelperionBakedMaps(TelperionBakedMaps* InHandle) : Handle(InHandle) {}
    ~FTelperionBakedMaps() { Reset(); }

    FTelperionBakedMaps(const FTelperionBakedMaps&) = delete;
    FTelperionBakedMaps& operator=(const FTelperionBakedMaps&) = delete;

    FTelperionBakedMaps(FTelperionBakedMaps&& Other) noexcept : Handle(Other.Handle)
    {
        Other.Handle = nullptr;
    }
    FTelperionBakedMaps& operator=(FTelperionBakedMaps&& Other) noexcept
    {
        if (this != &Other)
        {
            Reset();
            Handle = Other.Handle;
            Other.Handle = nullptr;
        }
        return *this;
    }

    void Reset(TelperionBakedMaps* NewHandle = nullptr)
    {
        if (Handle != nullptr)
        {
            telperion_baked_maps_free(Handle);
        }
        Handle = NewHandle;
    }

    bool IsValid() const { return Handle != nullptr; }
    TelperionBakedMaps* Get() const { return Handle; }

private:
    TelperionBakedMaps* Handle = nullptr;
};
