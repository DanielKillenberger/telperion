using System;
using System.IO;
using UnrealBuildTool;

public class TelperionRuntime : ModuleRules
{
    public TelperionRuntime(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;

        PublicDependencyModuleNames.AddRange(new string[]
        {
            "Core",
            "CoreUObject",
            "Engine",
            "ProceduralMeshComponent",
            "PhysicsCore",
            "Landscape",
            "MeshDescription",
            "StaticMeshDescription"
        });

        PrivateDependencyModuleNames.AddRange(new string[]
        {
            "Projects",
            "RenderCore",
            "RHI"
        });

        // Support both in-repo development (crates/telperion-ffi/include) and
        // standalone packaged plugin layout (ThirdParty/Telperion/include).
        string PluginRoot = Path.GetFullPath(Path.Combine(ModuleDirectory, "..", ".."));
        string EnvRepoRoot = Environment.GetEnvironmentVariable("TELPERION_REPO_ROOT");
        string RepoRoot = !string.IsNullOrEmpty(EnvRepoRoot)
            ? Path.GetFullPath(EnvRepoRoot)
            : Path.GetFullPath(Path.Combine(PluginRoot, "..", "..", ".."));
        string ThirdPartyInclude = Path.Combine(PluginRoot, "ThirdParty", "Telperion", "include");
        string RepoInclude = Path.Combine(RepoRoot, "crates", "telperion-ffi", "include");

        if (Directory.Exists(ThirdPartyInclude))
        {
            PublicIncludePaths.Add(ThirdPartyInclude);
        }
        else if (Directory.Exists(RepoInclude))
        {
            PublicIncludePaths.Add(RepoInclude);
        }

        string BinRoot = Path.Combine(PluginRoot, "ThirdParty", "Telperion", "lib");
        string CargoRelease = Path.Combine(RepoRoot, "target", "release");

        if (Target.Platform == UnrealTargetPlatform.Linux)
        {
            string LibPath = Path.Combine(BinRoot, "Linux", "libtelperion_ffi.so");
            if (!File.Exists(LibPath))
            {
                LibPath = Path.Combine(CargoRelease, "libtelperion_ffi.so");
            }
            PublicAdditionalLibraries.Add(LibPath);
            PublicRuntimeLibraryPaths.Add(Path.GetDirectoryName(LibPath));
            RuntimeDependencies.Add("$(BinaryOutputDir)/libtelperion_ffi.so", LibPath);
        }
        else if (Target.Platform == UnrealTargetPlatform.Win64)
        {
            string ImportLib = Path.Combine(BinRoot, "Win64", "telperion_ffi.dll.lib");
            string RuntimeDll = Path.Combine(BinRoot, "Win64", "telperion_ffi.dll");
            if (!File.Exists(ImportLib))
            {
                ImportLib = Path.Combine(CargoRelease, "telperion_ffi.dll.lib");
                RuntimeDll = Path.Combine(CargoRelease, "telperion_ffi.dll");
            }
            PublicAdditionalLibraries.Add(ImportLib);
            PublicDelayLoadDLLs.Add("telperion_ffi.dll");
            RuntimeDependencies.Add("$(BinaryOutputDir)/telperion_ffi.dll", RuntimeDll);
        }
        else if (Target.Platform == UnrealTargetPlatform.Mac)
        {
            string DylibPath = Path.Combine(BinRoot, "Mac", "libtelperion_ffi.dylib");
            if (!File.Exists(DylibPath))
            {
                DylibPath = Path.Combine(CargoRelease, "libtelperion_ffi.dylib");
            }
            PublicAdditionalLibraries.Add(DylibPath);
            PublicRuntimeLibraryPaths.Add(Path.GetDirectoryName(DylibPath));
            RuntimeDependencies.Add("$(BinaryOutputDir)/libtelperion_ffi.dylib", DylibPath);
        }
    }
}
