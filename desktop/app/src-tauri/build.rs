fn main() {
    println!("cargo:rerun-if-changed=windows.manifest");
    // WinLibs GCC 16 appends its own manifest even when the application supplies one.
    // Override only this application's endfile spec; never alter the installed toolchain.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        // A wall-clock COFF timestamp makes identical relinks differ.
        println!("cargo:rustc-link-arg-bin=quietdlp-desktop=-Wl,--no-insert-timestamp");
        let output = std::process::Command::new("gcc")
            .arg("-dumpspecs")
            .output()
            .expect("read GCC linker specifications");
        assert!(output.status.success(), "cannot inspect GCC specifications");
        let specs = String::from_utf8(output.stdout)
            .expect("GCC specification text")
            .replace("\r\n", "\n");
        let endfile = specs
            .split("*endfile:\n")
            .nth(1)
            .and_then(|s| s.split("\n\n").next())
            .expect("GCC endfile specification");
        let default_manifest = "%{!shared:%:if-exists(default-manifest.o%s)}";
        if endfile.contains(default_manifest) {
            let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
                .join("quietdlp.specs");
            std::fs::write(
                &path,
                format!("*endfile:\n{}\n\n", endfile.replace(default_manifest, "")),
            )
            .expect("write application linker specification");
            println!(
                "cargo:rustc-link-arg-bin=quietdlp-desktop=-specs={}",
                path.display()
            );
            println!("cargo:rustc-link-arg-tests=-specs={}", path.display());
            println!("cargo:rustc-link-arg-examples=-specs={}", path.display());
        }
    }
    let windows =
        tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("build application resources");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("windows.manifest");
        let rc = out.join("test-manifest.rc");
        let object = out.join("test-manifest.o");
        std::fs::write(
            &rc,
            format!(
                "1 24 \"{}\"\n",
                manifest.to_string_lossy().replace('\\', "/")
            ),
        )
        .expect("test manifest source");
        let status = std::process::Command::new("windres")
            .args(["-O", "coff", "-i"])
            .arg(&rc)
            .arg("-o")
            .arg(&object)
            .status()
            .expect("compile test manifest");
        assert!(status.success(), "test manifest resource compilation");
        println!("cargo:rustc-link-arg-tests={}", object.display());
        println!("cargo:rustc-link-arg-examples={}", object.display());
    }
}
