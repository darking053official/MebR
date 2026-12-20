// build.rs
fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("logo.ico");              // ← ana dizindeki logo
        res.set_manifest_file("app.manifest");
        res.set("ProductName", "MEBR");
        res.set("FileDescription", "MEBR — Engelsiz Erişim");
        res.set("CompanyName", "MEBR");
        res.set("LegalCopyright", "MIT");
        res.compile().unwrap();
    }
}
