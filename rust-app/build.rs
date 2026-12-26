fn main() {
    #[cfg(windows)]
    {
        let icon_path = std::path::Path::new("../assets/icon.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(icon_path.to_str().unwrap_or("../assets/icon.ico"));
            res.set("ProductName", "Stealth Clicker Pro");
            res.set("FileDescription", "Stealth Clicker Pro - Native Rust Auto Clicker");
            let _ = res.compile();
        }
    }
}
