
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut res = winres::WindowsResource::new();
        res.set("ProductName", "Discord");
        res.set("OriginalFilename", "Discord.exe");
        res.set("FileDescription", "Discord");
        res.set("FileVersion", "1.0.9254.0");
        res.set("ProductVersion", "1.0.9254");

        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
            <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
                <security>
                    <requestedPrivileges>
                        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
                    </requestedPrivileges>
                </security>
            </trustInfo>
            </assembly>"#,
        );
        
        res.compile().unwrap();
    }
}