fn main() {
    // Link against the system C library on macOS
    println!("cargo:rustc-link-lib=System");
    println!("cargo:rustc-link-lib=raylib");
    println!("cargo:rustc-link-search=native=/opt/homebrew/lib");
}
