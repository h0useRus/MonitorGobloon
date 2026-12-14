fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/MonitorGobloon.ico");
    println!("cargo:rerun-if-env-changed=MONITOR_GOBLOON_VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icon/MonitorGobloon.ico");
        // Shown by Explorer and Task Manager: the product name, never the crate name.
        res.set("ProductName", "Monitor Gobloon")
            .set("FileDescription", "Monitor Gobloon panel")
            .set("InternalName", "MonitorGobloonPanel")
            .set("OriginalFilename", "MonitorGobloonPanel.exe")
            .set("CompanyName", "Denis Ibragimov")
            .set(
                "LegalCopyright",
                "Copyright (c) 2026 Denis Ibragimov. MIT License.",
            )
            .set("ProductVersion", &version());
        res.compile().expect("failed to embed Windows resources");
    }
}

include!("../../tools/version.rs");
