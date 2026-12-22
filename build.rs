fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/app.ico").set("FileDescription", "Cartlift").set("ProductName", "Cartlift");
    resource.compile().expect("the icon can be built into the exe");
}
