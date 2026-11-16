# Build and verification

From `desktop/`, run `tools/check.ps1` for formatting, Clippy, Rust tests and UI model/resource tests. `tools/check.ps1 -Shell` also builds the Windows application and inspects the PE resources. Quality components are prepared explicitly by `tools/bootstrap-quality.ps1`, inside the ignored project folder and with official hashes checked.

## GNU application manifest

The installed GCC 16.2 adds `default-manifest.o` through its `endfile` specification. The original executable contained two RT_MANIFEST resources with the same id/language: Tauri's Common Controls resource and GCC's long-path resource. This was confirmed by reading the PE resource tree, not by assuming the linker warning was harmless.

`app/src-tauri/build.rs` generates an application-only GCC specification in Cargo's output folder. It removes only the exact optional default-manifest expression, retaining the rest of the installed compiler's specification. It does not edit the compiler or any Windows setting. Tauri supplies one combined manifest with Common Controls, `asInvoker`, Windows compatibility and `longPathAware`.

The rebuilt executable has one manifest, x64 machine type and Windows GUI subsystem, verified by `tools/inspect-exe.mjs`. The linker warning disappeared. This resource inspection does not substitute for real UI, installation or accessibility tests.

The installed compiler behavior matches the [WinLibs maintainer's report](https://github.com/brechtsanders/winlibs_mingw/issues/299). Our workaround keeps the toolchain untouched. Long paths also depend on the calls and system configuration described in [Microsoft's documentation](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/FileIO/maximum-file-path-limitation.md); no system configuration was changed. Managed engine tests already use extended output paths and a short working directory.
