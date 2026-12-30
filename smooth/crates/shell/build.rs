//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "SmoothPet")
        .set("ProductVersion", "5.3.3")
        .set("FileVersion", "5.3.3")
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, 0x0005000300030000)
        .set_version_info(winresource::VersionInfo::FILEVERSION, 0x0005000300030000)
        .set("FileDescription", "SmoothPet V5.3.3")
        .set("CompanyName", "Smooth contributors")
        .set("OriginalFilename", "smooth.exe")
        .set("InternalName", "smooth")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
