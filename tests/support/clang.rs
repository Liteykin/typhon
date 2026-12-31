//! Stands in for `clang` in the pipeline, and keeps the machine code that it makes in the folder `$KEPT`.
//!
//! `typhon build` gives a program to `clang` as text, and the same text always becomes the same machine code. So only
//! texts that no earlier run had are compiled, which otherwise takes most of the time of all tests. Every program is
//! still linked, and runs. The variable `CLANG` has the path of the real `clang`, and `KEPT` is another folder for each
//! version of it and of this file.

use std::env::{args_os, var_os};
use std::ffi::OsString;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Write, stdin};
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio, id};
use std::time::SystemTime;
use std::{fs, io};

fn main() -> io::Result<ExitCode> {
    let args: Vec<OsString> = args_os().skip(1).collect();
    let clang = || Command::new(var_os("CLANG").expect("`CLANG` is the path of the real one"));
    // The arguments are those for the program, `-x ir -`, and `-x none` with those for the linker.
    let text = args.windows(5).position(|part| part == ["-x", "ir", "-", "-x", "none"]);
    let Some(text) = text.filter(|text| args[text + 5..].iter().all(only_links)) else {
        return exit(clang().args(args));
    };
    let mut program = vec![];
    stdin().read_to_end(&mut program)?;
    let mut hasher = DefaultHasher::new();
    (&args[..text], &program).hash(&mut hasher);
    let object = PathBuf::from(var_os("KEPT").expect("`KEPT` is a folder")).join(format!("{:x}.o", hasher.finish()));
    if let Ok(kept) = fs::File::options().append(true).open(&object) {
        // The pipeline throws away what a run didn't need.
        kept.set_modified(SystemTime::now())?;
    } else {
        let unfinished = object.with_extension(id().to_string());
        let mut compile = clang();
        compile.args(&args[..text + 3]).arg("-c").arg("-o").arg(&unfinished).stdin(Stdio::piped());
        let mut compile = compile.spawn()?;
        compile.stdin.take().expect("it was just set up").write_all(&program)?;
        if !compile.wait()?.success() {
            return Ok(ExitCode::FAILURE);
        }
        fs::rename(unfinished, &object)?;
    }
    exit(clang().args(&args[..text]).arg(object).args(&args[text + 5..]))
}

/// Whether an argument can't change the machine code of the text. All others, such as `-S`, go to the real `clang`.
fn only_links(arg: &OsString) -> bool {
    let arg = arg.to_string_lossy();
    let starts = ["-l", "-Wl,", "-fuse-ld="].iter().any(|start| arg.starts_with(start));
    starts || !arg.starts_with('-') || ["-o", "-s", "-nostdlib"].contains(&&*arg)
}

fn exit(command: &mut Command) -> io::Result<ExitCode> {
    Ok(if command.status()?.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}
