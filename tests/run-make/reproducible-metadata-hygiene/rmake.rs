//@ needs-target-std

use run_make_support::{rfs, rustc};

// Verify that crate metadata (`.rmeta`) is byte-for-bit identical regardless of
// warning flags (`-Awarnings` vs `-Wunused`) and parallel front-end threads
// (`-Zthreads=1` vs `-Zthreads=4`), ensuring unused or non-deterministically
// allocated `SyntaxContext` and `LocalExpnId` entries do not leak into metadata.
fn main() {
    let variants: &[&[&str]] = &[
        &["-Awarnings", "-Zthreads=1"],
        &["-Wunused", "-Zthreads=1"],
        &["-Awarnings", "-Zthreads=4"],
        &["-Wunused", "-Zthreads=4"],
    ];

    let mut reference = None;
    for (idx, extra_args) in variants.iter().enumerate() {
        let out = format!("out_{idx}.rmeta");
        let mut cmd = rustc();
        cmd.input("lib.rs")
            .crate_name("reproducible_metadata_hygiene")
            .crate_type("lib")
            .emit("metadata")
            .arg("-Copt-level=3")
            .output(&out);
        for arg in *extra_args {
            cmd.arg(arg);
        }
        cmd.run();

        let bytes = rfs::read(&out);
        match &reference {
            None => reference = Some(bytes),
            Some(ref_bytes) => assert_eq!(&bytes, ref_bytes, "rmeta differed for {extra_args:?}"),
        }
    }
}
