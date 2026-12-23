#!/usr/bin/env bash
# Builds the app for Android: the Rust library first, then the APK around it.
#
#   examples/minimal/android/build.sh             debug APK for arm64 phones and emulators
#   examples/minimal/android/build.sh --release   optimized library, still signed for debugging
set -euo pipefail

target=aarch64-linux-android
abi=arm64-v8a
api=26 # minSdk in build.gradle.kts
package=eayui-minimal

here=$(cd "$(dirname "$0")" && pwd)
export ANDROID_HOME=${ANDROID_HOME:-$HOME/Library/Android/sdk}
if [ -z "${ANDROID_NDK_HOME:-}" ]; then
    ANDROID_NDK_HOME=$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -n 1)
fi
tools=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)
if [ ! -x "$tools/$target$api-clang" ]; then
    echo "No Android NDK found. Install it with Android Studio, or set ANDROID_HOME or ANDROID_NDK_HOME." >&2
    exit 1
fi
export CC_aarch64_linux_android=$tools/$target$api-clang
export CXX_aarch64_linux_android=$tools/$target$api-clang++
export AR_aarch64_linux_android=$tools/llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$tools/$target$api-clang

profile=debug
if [ "${1:-}" = --release ]; then
    profile=release
fi
cd "$here"
cargo rustc -p "$package" --lib --crate-type cdylib --target "$target" "$@"
target_dir=$(cargo metadata --format-version 1 --no-deps | sed 's/.*"target_directory":"\([^"]*\)".*/\1/')

mkdir -p "src/main/jniLibs/$abi"
cp "$target_dir/$target/$profile/lib${package//-/_}.so" "src/main/jniLibs/$abi/"
./gradlew assembleDebug
echo "$here/build/outputs/apk/debug/$package-debug.apk"
