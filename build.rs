use std::path::Path;

fn main() {
    let upstream = Path::new("vendor/omuraisu-library");
    println!("cargo:rerun-if-changed={}", upstream.display());
    println!("cargo:rerun-if-changed=src/joy_frame.c");

    cc::Build::new()
        .include(upstream.join("include/omuraisu/c"))
        .file(upstream.join("src/controller/controller_transport.c"))
        .file(upstream.join("src/cobs/cobs.c"))
        .file("src/joy_frame.c")
        .std("c11")
        .compile("joy_frame");
}
