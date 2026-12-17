fn main() {
    slint_build::compile("ui/app.slint").expect("Slint compilation failed");

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/sparkclip.ico");
        res.set_manifest_file("assets/sparkclip.manifest");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource skipped: {err}");
        }
    }
}
