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
            "AssetRegistry",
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
        bool HasStagedHeader = Directory.Exists(ThirdPartyInclude);
        bool PreferCargoSource = !string.IsNullOrEmpty(EnvRepoRoot) || !HasStagedHeader;

        if (Target.Platform == UnrealTargetPlatform.Linux)
        {
            string PluginLinuxBin = Path.Combine(PluginBinaries, "Linux");
            string LibPath = ResolveRuntimeLibrary(
                Path.Combine(BinRoot, "Linux", "libtelperion_ffi.so"),
                Path.Combine(PluginLinuxBin, "libtelperion_ffi.so"),
                Path.Combine(CargoRelease, "libtelperion_ffi.so"),
                PreferCargoSource);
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
            if (!File.Exists(ImportLib))
            {
                ImportLib = Path.Combine(CargoRelease, "telperion_ffi.dll.lib");
            }
            string RuntimeDll = ResolveRuntimeLibrary(
                Path.Combine(BinRoot, "Win64", "telperion_ffi.dll"),
                Path.Combine(PluginWin64Bin, "telperion_ffi.dll"),
                Path.Combine(CargoRelease, "telperion_ffi.dll"),
                PreferCargoSource);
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
            string DylibPath = ResolveRuntimeLibrary(
                Path.Combine(BinRoot, "Mac", "libtelperion_ffi.dylib"),
                Path.Combine(PluginMacBin, "libtelperion_ffi.dylib"),
                Path.Combine(CargoRelease, "libtelperion_ffi.dylib"),
                PreferCargoSource);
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

    private static string ResolveRuntimeLibrary(
        string ThirdPartyPath,
        string PluginBinPath,
        string CargoPath,
        bool PreferCargoSource)
    {
        // Prefer authoritative source copies (ThirdParty, or Cargo release in
        // repo-dev mode) so rebuilding after updating the native library always
        // refreshes deployed Binaries/, while self-contained staged packages
        // resolve directly from Binaries/<Platform>/.
        if (File.Exists(ThirdPartyPath))
        {
            return ThirdPartyPath;
        }
        if (PreferCargoSource && File.Exists(CargoPath))
        {
            return CargoPath;
        }
        if (File.Exists(PluginBinPath))
        {
            return PluginBinPath;
        }
        return CargoPath;
    }
}
