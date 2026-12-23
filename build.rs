fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/icons/bootswitch.ico");
        println!("cargo:rerun-if-changed=packaging/windows/bootswitch.exe.manifest");
        winresource::WindowsResource::new()
            .set_icon("assets/icons/bootswitch.ico")
            .set_manifest_file("packaging/windows/bootswitch.exe.manifest")
            .compile()
            .expect("failed to compile Windows resources");
    }
}
