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
        string PluginBinaries = Path.Combine(PluginRoot, "Binaries");
        string CargoRelease = Path.Combine(RepoRoot, "target", "release");

        if (Target.Platform == UnrealTargetPlatform.Linux)
        {
            string PluginLinuxBin = Path.Combine(PluginBinaries, "Linux");
            string LibPath = Path.Combine(PluginLinuxBin, "libtelperion_ffi.so");
            if (!File.Exists(LibPath))
            {
                LibPath = Path.Combine(BinRoot, "Linux", "libtelperion_ffi.so");
            }
            if (!File.Exists(LibPath))
            {
                LibPath = Path.Combine(CargoRelease, "libtelperion_ffi.so");
            }
            PublicAdditionalLibraries.Add(LibPath);
            bool InPluginBinaries = string.Equals(Path.GetDirectoryName(LibPath), PluginLinuxBin, StringComparison.Ordinal);
            if (!InPluginBinaries)
            {
                PublicRuntimeLibraryPaths.Add(Path.GetDirectoryName(LibPath));
            }
            if (InPluginBinaries && Target.LinkType == TargetLinkType.Modular)
            {
                RuntimeDependencies.Add(LibPath);
            }
            else
            {
                RuntimeDependencies.Add("$(BinaryOutputDir)/libtelperion_ffi.so", LibPath);
            }
        }
        else if (Target.Platform == UnrealTargetPlatform.Win64)
        {
            string PluginWin64Bin = Path.Combine(PluginBinaries, "Win64");
            string ImportLib = Path.Combine(BinRoot, "Win64", "telperion_ffi.dll.lib");
            string RuntimeDll = Path.Combine(PluginWin64Bin, "telperion_ffi.dll");
            if (!File.Exists(RuntimeDll))
            {
                RuntimeDll = Path.Combine(BinRoot, "Win64", "telperion_ffi.dll");
            }
            if (!File.Exists(ImportLib))
            {
                ImportLib = Path.Combine(CargoRelease, "telperion_ffi.dll.lib");
            }
            if (!File.Exists(RuntimeDll))
            {
                RuntimeDll = Path.Combine(CargoRelease, "telperion_ffi.dll");
            }
            PublicAdditionalLibraries.Add(ImportLib);
            PublicDelayLoadDLLs.Add("telperion_ffi.dll");
            bool InPluginBinaries = string.Equals(Path.GetDirectoryName(RuntimeDll), PluginWin64Bin, StringComparison.Ordinal);
            if (InPluginBinaries && Target.LinkType == TargetLinkType.Modular)
            {
                RuntimeDependencies.Add(RuntimeDll);
            }
            else
            {
                RuntimeDependencies.Add("$(BinaryOutputDir)/telperion_ffi.dll", RuntimeDll);
            }
        }
        else if (Target.Platform == UnrealTargetPlatform.Mac)
        {
            string PluginMacBin = Path.Combine(PluginBinaries, "Mac");
            string DylibPath = Path.Combine(PluginMacBin, "libtelperion_ffi.dylib");
            if (!File.Exists(DylibPath))
            {
                DylibPath = Path.Combine(BinRoot, "Mac", "libtelperion_ffi.dylib");
            }
            if (!File.Exists(DylibPath))
            {
                DylibPath = Path.Combine(CargoRelease, "libtelperion_ffi.dylib");
            }
            PublicAdditionalLibraries.Add(DylibPath);
            bool InPluginBinaries = string.Equals(Path.GetDirectoryName(DylibPath), PluginMacBin, StringComparison.Ordinal);
            if (!InPluginBinaries)
            {
                PublicRuntimeLibraryPaths.Add(Path.GetDirectoryName(DylibPath));
            }
            if (InPluginBinaries && Target.LinkType == TargetLinkType.Modular)
            {
                RuntimeDependencies.Add(DylibPath);
            }
            else
            {
                RuntimeDependencies.Add("$(BinaryOutputDir)/libtelperion_ffi.dylib", DylibPath);
            }
        }
    }
}
