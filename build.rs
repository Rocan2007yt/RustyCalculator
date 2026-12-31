#[cfg(windows)]
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    // cfg(windows) mira el host que compila el build script; TARGET
    // mira el destino. Sin esto, compilar para Android desde Windows
    // intentaría incrustar el recurso y fallaría.
    let destino = std::env::var("TARGET").unwrap_or_default();
    if !destino.contains("windows") {
        return;
    }
    let mut resource = winres::WindowsResource::new();
    resource.set_icon("assets/icon.ico");
    resource.set("ProductName", "RustyCalculator");
    resource.set("FileDescription", "RustyCalculator");
    resource.set("CompanyName", "ROCANSTUDIO");
    resource
        .compile()
        .expect("no se pudo incrustar assets/icon.ico en el .exe");
}

#[cfg(not(windows))]
fn main() {}
