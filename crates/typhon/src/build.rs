//! `typhon build`: writes a file that runs without Typhon.

use crate::usage;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use typhon_base::Source;
use typhon_lower::Program;

pub fn build(source: &Source, program: &Program, output: Option<&str>) -> ExitCode {
    let path = Path::new(source.path());
    // `src/main.py` becomes `main` in the current folder, like with other compilers.
    let output = output.map_or_else(|| PathBuf::from(path.file_stem().unwrap_or_default()), PathBuf::from);
    if output.is_dir() {
        return usage(&format!("`{}` is a folder; choose another name with `-o`", output.display()));
    }
    let is_source = std::fs::canonicalize(&output).is_ok_and(|output| std::fs::canonicalize(path).ok() == Some(output));
    if is_source {
        return usage("this would replace the source file; choose another name with `-o`");
    }
    match typhon_llvm::build(program, source, &output) {
        Ok(()) => {
            say!("{}\n", output.display());
            ExitCode::SUCCESS
        }
        Err(problem) => usage(&problem),
    }
}

/// `typhon build --emit asm`: shows the machine code of the program itself, without the runtime.
pub fn assembly(source: &Source, program: &Program) -> ExitCode {
    match typhon_llvm::assembly(program, source) {
        Ok(text) => {
            say!("{text}");
            ExitCode::SUCCESS
        }
        Err(problem) => usage(&problem),
    }
}
