fn main() {
    #[cfg(windows)]
    {
        // 任务栏/资源管理器图标来自 exe 资源；WindowOptions.icon 在 Windows 上不生效。
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Elytra");
        res.set("FileDescription", "Elytra Launcher");
        if let Err(error) = res.compile() {
            println!("cargo:warning=failed to embed windows resources: {error}");
        }
    }
}
