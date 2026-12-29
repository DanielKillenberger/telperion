#!/usr/bin/env bash
# Build the Unreal plugin's Linux download from one commit.
#
#   scripts/ue-release-zip.sh <commit> <out-dir>
#
# Writes <out-dir>/Telperion-<version>-UE<engine>-Linux.zip and its .sha256.
# Everything is built from `git archive <commit>` in <out-dir>/work, which is
# removed at the end, so uncommitted files never reach the zip. UE_ROOT names
# the installed engine. The zip is refused if it would only run here.
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "Usage: $0 <commit> <out-dir>" >&2
  exit 2
fi

fail() { echo "ue-release-zip: $*" >&2; exit 1; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UE_ROOT="${UE_ROOT:-$HOME/UnrealEngine/UE_5.9}"
COMMIT="$(git -C "$REPO_ROOT" rev-parse --verify "$1^{commit}")"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
WORK="$OUT/work"
SRC="$WORK/src"
STAGE="$WORK/stage/Telperion"
PACKAGE="$WORK/package/Telperion"

command -v bwrap > /dev/null || fail "needs bwrap (the bubblewrap package)"
[[ -x "$UE_ROOT/Engine/Build/BatchFiles/RunUAT.sh" ]] || fail "no Unreal Engine at $UE_ROOT (set UE_ROOT)"
mkdir "$WORK" || fail "$WORK exists: another run is using it, or left it behind"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$SRC" "$STAGE"
git -C "$REPO_ROOT" archive "$COMMIT" | tar -x -C "$SRC"

json() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$@"; }
VERSION="$(json "$SRC/package.json" version)"
PLUGIN_VERSION="$(json "$SRC/plugins/unreal/Telperion/Telperion.uplugin" VersionName)"
[[ "$VERSION" == "$PLUGIN_VERSION" ]] || fail "package.json says $VERSION, Telperion.uplugin says $PLUGIN_VERSION"
BUILD_VERSION="$UE_ROOT/Engine/Build/Build.version"
ENGINE="$(json "$BUILD_VERSION" MajorVersion).$(json "$BUILD_VERSION" MinorVersion)"
NAME="Telperion-$VERSION-UE$ENGINE-Linux"

# The library is linked against the glibc of Unreal's own toolchain. Linked
# against this machine's, it would load only on a distribution as new as this.
TRIPLE=x86_64-unknown-linux-gnu
SYSROOT="$(echo "$UE_ROOT"/Engine/Extras/ThirdPartyNotUE/SDKs/HostLinux/Linux_x64/*/$TRIPLE)"
[[ -x "$SYSROOT/bin/clang" ]] || fail "no single Unreal Linux toolchain at $SYSROOT"
echo "[1/4] libtelperion_ffi.so from $COMMIT"
(cd "$SRC" && CARGO_TARGET_DIR="$WORK/target" RUSTFLAGS="-C linker=$SYSROOT/bin/clang \
  -C link-arg=--sysroot=$SYSROOT -C link-arg=-fuse-ld=lld \
  --remap-path-prefix=$SRC=telperion --remap-path-prefix=$HOME=home" \
  cargo build --locked --release --target "$TRIPLE" -p telperion-ffi)

echo "[2/4] BuildPlugin for Unreal $ENGINE"
cp -a "$SRC/plugins/unreal/Telperion/." "$STAGE/"
mkdir -p "$STAGE/ThirdParty/Telperion/include" "$STAGE/Binaries/Linux"
cp "$SRC/crates/telperion-ffi/include/telperion.h" "$STAGE/ThirdParty/Telperion/include/"
cp "$WORK/target/$TRIPLE/release/libtelperion_ffi.so" "$STAGE/Binaries/Linux/"
# Unreal writes the folders it builds in into the library, in error texts and
# in search paths. So it builds in a private /mnt, which names no machine.
# UBT_EXTRA_ARGS: wait for another Unreal build on this machine, don't fail.
env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH UBT_EXTRA_ARGS=-WaitMutex \
  bwrap --die-with-parent --dev-bind / / --tmpfs /mnt \
  --ro-bind "$UE_ROOT" /mnt/engine-of-the-zip --bind "$WORK" /mnt/build-of-the-zip --chdir /mnt/build-of-the-zip \
  /mnt/engine-of-the-zip/Engine/Build/BatchFiles/RunUAT.sh BuildPlugin \
  -Plugin=/mnt/build-of-the-zip/stage/Telperion/Telperion.uplugin -Package=/mnt/build-of-the-zip/package/Telperion \
  -TargetPlatforms=Linux -Rocket
cp "$SRC/LICENSE" "$PACKAGE/LICENSE"
# BuildPlugin drops EnabledByDefault. A Blueprint project can only be packaged
# with a plugin that is off until the project switches it on.
sed -i 's/^\(\s*\)"Installed": true,/\1"EnabledByDefault": false,\n&/' "$PACKAGE/Telperion.uplugin"
[[ "$(json "$PACKAGE/Telperion.uplugin" EnabledByDefault)" == False ]] \
  || fail "the packaged plugin is not off by default"

echo "[3/4] What the zip must hold, and must not need"
BIN="$PACKAGE/Binaries/Linux"
for file in Telperion.uplugin LICENSE Binaries/Linux/libtelperion_ffi.so \
  Binaries/Linux/libUnrealEditor-TelperionRuntime.so ThirdParty/Telperion/include/telperion.h \
  Shaders/Private/TelperionMaterialMath.ush Shaders/Private/TelperionBark.ush; do
  [[ -f "$PACKAGE/$file" ]] || fail "the package has no $file"
done
(cd "$SRC/plugins/unreal/Telperion/Content" && find . -type f) | while read -r asset; do
  cmp -s "$SRC/plugins/unreal/Telperion/Content/$asset" "$PACKAGE/Content/$asset" \
    || fail "the package's Content/$asset is missing or differs from the commit"
done
for library in "$BIN"/*.so; do
  paths="$(readelf -d "$library" | sed -n 's/.*R\(UN\)\?PATH.*\[\(.*\)\]/\2/p' | tr ':' '\n')"
  if grep -v '^\${\?ORIGIN' <<< "$paths" | grep -q .; then
    fail "$(basename "$library") looks for libraries on this machine: $paths"
  fi
done
newest="$(objdump -T "$BIN/libtelperion_ffi.so" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n1)"
[[ "$(printf '%s\nGLIBC_2.28\n' "$newest" | sort -V | tail -n1)" == GLIBC_2.28 ]] \
  || fail "libtelperion_ffi.so needs $newest; Unreal's own floor is GLIBC_2.28"

echo "[4/4] $NAME.zip"
rm -f "$OUT/$NAME.zip" "$OUT/$NAME.zip.sha256"
# Without what the build leaves behind: a project compiles the plugin from its source when it packages a game.
(cd "$WORK/package" && zip -q -r -X "$WORK/$NAME.zip" Telperion -x '*/Intermediate/*' '*.o' '*.debug' '*.sym')
held="$(unzip -Z1 "$WORK/$NAME.zip")" || fail "cannot read the zip"
leftover="$(grep -E '/Intermediate/|\.(o|debug|sym)$' <<< "$held" || true)"
[[ -z "$leftover" ]] || fail "the zip holds what only the build needs: $leftover"
python3 "$REPO_ROOT/scripts/check-zip-paths.py" "$WORK/$NAME.zip" "$WORK" "$REPO_ROOT" "$UE_ROOT" "$HOME" \
  || fail "the zip names folders of this machine"
mv "$WORK/$NAME.zip" "$OUT/"
(cd "$OUT" && sha256sum "$NAME.zip" | tee "$NAME.zip.sha256")
echo "Built from $COMMIT"
