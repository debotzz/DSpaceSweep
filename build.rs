#[cfg(windows)]
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=SpaceSweep.ico");
    let mut res = winres::WindowsResource::new();
    res.set_icon("SpaceSweep.ico");

    // UAC hanya untuk build release, supaya `cargo run` biasa tetap jalan.
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        res.set_manifest(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>
"#,
        );
    }

    if let Err(err) = res.compile() {
        eprintln!("Gagal menyematkan ikon/manifest: {err}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {}