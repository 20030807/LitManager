fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "LitManager");
        res.set("FileDescription", "LitManager - 纯原生 Rust 文献阅读管理");
        res.set("LegalCopyright", "LitManager");
        let _ = res.compile();
    }
}
