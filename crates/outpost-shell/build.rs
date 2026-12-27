use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=resources/outpost-shell.gresource.xml");
    println!("cargo:rerun-if-changed=resources/icons");
    println!("cargo:rerun-if-changed=resources/screensavers");

    let output =
        PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("outpost-shell.gresource");
    let status = Command::new("glib-compile-resources")
        .args([
            "--sourcedir=resources",
            "--target",
            output.to_str().expect("UTF-8 resource output path"),
            "resources/outpost-shell.gresource.xml",
        ])
        .status()
        .expect("glib-compile-resources must be installed to build Outpost");
    assert!(
        status.success(),
        "failed to compile Outpost shell resources"
    );
}
