fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,--no-as-needed");
        println!("cargo:rustc-link-arg-cdylib=-lc++_shared");
        println!("cargo:rustc-link-arg-cdylib=-Wl,--as-needed");
    }
}
