fn main() {
    println!("cargo:rerun-if-changed=assets/what.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/what.ico");
        res.set("FileDescription", "what");
        res.set("ProductName", "what");
        res.set("CompanyName", "d4rp");
        res.set("LegalCopyright", "d4rp");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icone de l'exe non integree ({e}), l'appli marche quand meme");
        }
    }
}
