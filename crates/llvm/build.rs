//! Compiles the runtime again, into the single object file that `typhon build` links into every
//! program. The file is embedded in Typhon, so users only need `clang`.

use std::env::var;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // Tracebacks follow the frames of the runtime, and on Linux only this setting creates them.
    let flags = var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let system = var("CARGO_CFG_TARGET_OS").expect("cargo sets this");
    assert!(
        system != "linux" || flags.contains("force-frame-pointers=yes"),
        "Typhon needs `-Cforce-frame-pointers=yes`. RUSTFLAGS replaced the setting in `.cargo/config.toml`."
    );
    let out = PathBuf::from(var("OUT_DIR").expect("cargo sets this"));
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("it is next to the others").to_path_buf();
    for (name, uses) in [("abi", None), ("runtime", Some("abi"))] {
        let source = crates.join(name).join("src");
        println!("cargo::rerun-if-changed={}", source.display());
        let mut rustc = Command::new(var("RUSTC").expect("cargo sets this"));
        rustc.args([
            "--edition=2024",
            "-Copt-level=3",
            "-Ccodegen-units=1",
            "-Cpanic=abort",
            "-Cembed-bitcode=yes",
            "-Cforce-frame-pointers=yes",
        ]);
        if system == "windows" {
            // The system uses the memory right below the stack.
            rustc.arg("-Cno-redzone=yes");
        }
        rustc.arg(format!("--target={}", var("TARGET").expect("cargo sets this")));
        rustc.arg(format!("--crate-name=typhon_{name}")).arg(source.join("lib.rs")).arg("-L").arg(&out);
        if let Some(uses) = uses {
            rustc.arg(format!("--extern=typhon_{uses}={}", out.join(format!("libtyphon_{uses}.rlib")).display()));
        }
        if name == "runtime" {
            rustc.args(["--crate-type=staticlib", "-Clto=fat", "--cfg=standalone"]);
            // The object only contains the needed parts of Rust's own library if a library is
            // linked, too. Windows needs that library, which also names the functions of the system.
            let (object, library) = (out.join("runtime.o"), out.join("runtime.lib"));
            rustc.arg(format!("--emit=obj={},link={}", object.display(), library.display()));
        } else {
            rustc.arg("--crate-type=rlib").arg("-o").arg(out.join(format!("libtyphon_{name}.rlib")));
        }
        let status = rustc.status().expect("cargo's own compiler can be started");
        assert!(status.success(), "the runtime doesn't compile");
    }
}
