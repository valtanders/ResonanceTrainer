// Build-time only: embedded Windows icon and version resource.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/resonance.ico");
    if !matches!(std::env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("windows")) {
        return;
    }
    let major: u16 = env!("CARGO_PKG_VERSION_MAJOR").parse().expect("invalid major version");
    let minor: u16 = env!("CARGO_PKG_VERSION_MINOR").parse().expect("invalid minor version");
    let patch: u16 = env!("CARGO_PKG_VERSION_PATCH").parse().expect("invalid patch version");
    let packed = (u64::from(major) << 48) | (u64::from(minor) << 32) | (u64::from(patch) << 16);
    let file_version = format!("{major}.{minor}.{patch}.0");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/resonance.ico")
        .set("ProductName", "Resonance Trainer")
        .set("FileDescription", "Resonance Trainer - Standalone Windows x64 trainer")
        .set("OriginalFilename", "ResonanceTrainer.exe")
        .set("InternalName", "resonance-trainer")
        .set("FileVersion", &file_version)
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        .set_version_info(winresource::VersionInfo::FILEVERSION, packed)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed);
    res.compile().expect("Unable to embed Windows resources. Check the Windows SDK and MSVC Build Tools.");
}
