//! Compares the behavior of programs with CPython.

use std::fs::File;
use std::process::Stdio;

use super::*;

#[test]
fn programs_match_python() {
    // Python can be built without its fast `decimal`. The slow one says some things in other words.
    let has_decimal = run(python().args(["-c", "import _decimal"])).code == Some(0);
    let mut files = files("tests/programs");
    files.retain(|file| has_decimal || !file.ends_with("library/decimals.py"));
    each(files, |file| {
        let (ours, theirs) = (run_typhon("run", file), run_python(file));
        assert_eq!(theirs.code, Some(0), "{} fails on Python: {}", file.display(), theirs.err);
        assert_eq!(ours.out, theirs.out, "{} prints something else\n{}", file.display(), ours.err);
        assert_eq!(ours.code, theirs.code, "{}: {}", file.display(), ours.err);
    });
}

/// Programs that use only one thing of a module. More of it in the same program could hide that something is missing.
const ALONE: &[&str] = &[
    r#"import bz2; print(bz2.compress(b"a"))"#,
    r#"import bz2; print(bz2.decompress(bytes.fromhex("425a683917724538509000000000")))"#,
    r#"import bz2; print(bz2.open("/dev/null", "wb").close())"#,
    r#"import bz2; print(bz2.BZ2File("/dev/null", "w").close())"#,
    r#"import bz2; print(bz2.BZ2Compressor().compress(b""))"#,
    r#"import bz2; print(bz2.BZ2Decompressor().eof)"#,
    r#"import gzip; print(gzip.compress(b"a")[:3])"#,
    r#"import gzip; print(gzip.decompress(bytes.fromhex("1f8b08000000000000ff4b040043beb7e801000000")))"#,
    r#"import gzip; print(gzip.open("/dev/null", "wb").close())"#,
    r#"import gzip; print(gzip.GzipFile("/dev/null").read())"#,
    r#"import gzip; print(gzip.FNAME)"#,
    r#"import lzma; print(lzma.compress(b"a")[:6])"#,
    r#"import lzma; print(lzma.decompress(bytes.fromhex("5d00008000ffffffffffffffff0030c1fbffffffe0000000")))"#,
    r#"import lzma; print(lzma.open("/dev/null", "wb").close())"#,
    r#"import lzma; print(lzma.LZMAFile("/dev/null", "w").close())"#,
    r#"import lzma; print(lzma.LZMACompressor().compress(b""))"#,
    r#"import lzma; print(lzma.LZMADecompressor().eof)"#,
    r#"import lzma; print(lzma.is_check_supported(lzma.CHECK_CRC32))"#,
    r#"import lzma; print(lzma.FORMAT_XZ)"#,
    r#"import tarfile; print(tarfile.is_tarfile("/dev/null"))"#,
    r#"import tarfile; print(tarfile.open("/dev/null", "w:bz2").close())"#,
    r#"import tarfile; print(tarfile.TarInfo("a").tobuf()[:9])"#,
    r#"import zipfile; print(zipfile.is_zipfile("/dev/null"))"#,
    r#"import zipfile; print(zipfile.ZipFile("/dev/null", "w").close())"#,
    r#"import zipfile; print(zipfile.ZipInfo("a").filename)"#,
    r#"import zipfile; print(zipfile.sizeEndCentDir)"#,
    r#"import zlib; print(zlib.compress(b"a")[:1])"#,
    r#"import zlib; print(zlib.decompress(bytes.fromhex("789c4b040000620062")))"#,
    r#"import zlib; print(zlib.compressobj().compress(b"a")[:1])"#,
    r#"import zlib; print(zlib.decompressobj().eof)"#,
    r#"import zlib; print(zlib.crc32(b"a"), zlib.adler32(b"a"))"#,
    r#"from compression import zstd; print(zstd.compress(b"a")[:4])"#,
    r#"from compression import zstd; print(zstd.decompress(bytes.fromhex("28b52ffd200109000061")))"#,
    r#"from compression import zstd; print(zstd.open("/dev/null", "wb").close())"#,
    r#"from compression import zstd; print(zstd.ZstdFile("/dev/null", "w").close())"#,
    r#"from compression import zstd; print(zstd.ZstdCompressor().compress(b""))"#,
    r#"from compression import zstd; print(zstd.ZstdDecompressor().eof)"#,
    r#"from compression import zstd; print(zstd.get_frame_info(bytes.fromhex("28b52ffd200109000061")))"#,
    r#"from compression import zstd; print(zstd.get_frame_size(bytes.fromhex("28b52ffd200109000061")))"#,
];

#[test]
fn one_part_of_a_module_is_enough() {
    let files: Vec<Temporary> = (0..ALONE.len()).map(|at| Temporary::new(&format!("alone-{at}.py"))).collect();
    for (file, program) in files.iter().zip(ALONE) {
        file.write(&if cfg!(windows) { program.replace("/dev/null", "NUL") } else { program.to_string() });
    }
    each(files.iter().map(|file| file.0.clone()).collect(), |file| {
        let (ours, theirs) = (run_typhon("run", file), run_python(file));
        let program = std::fs::read_to_string(file).expect("the file is there");
        assert_eq!(theirs.code, Some(0), "{program}\n{}", theirs.err);
        assert_eq!((ours.out, ours.code), (theirs.out, theirs.code), "{program}\n{}", ours.err);
    });
}

#[test]
fn failures_match_python() {
    each(files("tests/failures"), |file| {
        let (ours, theirs) = (run_typhon("run", file), run_python(file));
        assert_eq!(ours.out, theirs.out, "{} prints something else\n{}", file.display(), ours.err);
        assert_eq!((ours.code, theirs.code), (Some(1), Some(1)), "{}: {}", file.display(), ours.err);
        if file.to_string_lossy().contains("recursion") {
            // The depth of the stack is one of the allowed differences.
            assert_eq!(ours.err.lines().last(), theirs.err.lines().last(), "{}", file.display());
        } else {
            // Two of them mark another part of the same line.
            let has_other_marks =
                ["map_unpacked", "anything_without_attribute"].iter().any(|name| file.ends_with(format!("{name}.py")));
            let lines = |err| {
                let is_shown = |line: &&str| !has_other_marks || line.contains(char::is_alphabetic);
                traceback(err).into_iter().filter(is_shown).collect::<Vec<&str>>()
            };
            assert_eq!(lines(&ours.err), lines(&theirs.err), "{}", file.display());
        }
    });
}

#[test]
fn files_match_python() {
    // Runs a program in an empty folder. Returns what it did, and the files that it made.
    let outcome = |file: &Path, mode: &str| {
        let (file, folder) = (full(file), Temporary::new(mode));
        let built = Temporary::program(&format!("{mode}-program"));
        std::fs::create_dir(&folder.0).expect("it is new");
        let (mut python, mut typhon) = (python(), typhon());
        let command = match mode {
            "python" => python.arg(&file),
            "run" => typhon.arg("run").arg(&file),
            _ => {
                build(&file, &built.0);
                &mut program(&built.0)
            }
        };
        let input = File::open(file.with_extension("in")).map_or_else(|_| Stdio::null(), Stdio::from);
        command.arg(full("tests/files/data".as_ref())).args(["b c", "--json"]).stdin(input);
        let result = command.current_dir(&folder.0).output().expect("the program starts");
        let mut made: Vec<(PathBuf, Vec<u8>)> = std::fs::read_dir(&folder.0)
            .expect("the folder exists")
            .map(|entry| entry.expect("the entry is readable").path())
            .map(|path| (path.file_name().expect("it has one").into(), std::fs::read(path).expect("it is a file")))
            .collect();
        made.sort();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        ((text(&result.stdout), text(&result.stderr), result.status.code()), made)
    };
    for file in files("tests/files") {
        let theirs = outcome(&file, "python");
        for mode in ["run", "build"] {
            let ours = outcome(&file, mode);
            assert_eq!(ours.0, theirs.0, "{} does something else after `{mode}`", file.display());
            assert!(ours.1 == theirs.1, "{} leaves other files after `{mode}`", file.display());
        }
    }
}

#[test]
fn tests_report_like_python() {
    let ways: [&[&str]; 5] = [&[], &["-v"], &["-q", "-k", "s"], &["-f"], &["-v", "-k", "*_li*"]];
    // The time that it took is the only difference.
    let report = |found: Outcome| {
        let without_time = |line: &str| match line.split_once(" in ") {
            Some((tests, _)) if tests.starts_with("Ran ") => tests.to_string(),
            _ => line.to_string(),
        };
        let lines = found.err.lines().map(without_time);
        (found.out, lines.collect::<Vec<String>>(), found.code)
    };
    each(files("tests/unittest"), |file| {
        // A program that was built only knows the full paths of its files.
        let file = &full(file);
        let built = Temporary::of("unittest", file);
        build(file, &built.0);
        for way in ways {
            let ours = report(run(typhon().arg("run").arg(file).args(way)));
            assert_eq!(ours, report(run(python().arg(file).args(way))), "{} {way:?}", file.display());
            assert_eq!(ours, report(run(program(&built.0).args(way))), "{} {way:?} built", file.display());
        }
    });
}

#[test]
fn options_for_warnings_match_python() {
    let file = "tests/options/warned.py";
    let options = [
        "ignore",
        "error",
        "e::DeprecationWarning,always::ResourceWarning",
        "error,ignore::UserWarning, once::ResourceWarning",
        "ignore:SOME",
        "error:some text:UserWarning:__main__:10",
        "error:some text:UserWarning:__main__:11",
        "error:::deep.file, error::FutureWarning:main",
        "error:::file:8,error:::named:8,nothing,ignore::Nothing,ignore:::a:-3,ignore:::a:x,a:b:c:d:e:f,,",
        "error::UserWarning:__main__,i::UserWarning",
        "module",
        "all",
    ];
    for option in options {
        let outcome = |program: &mut Command| run(program.arg(file).env("PYTHONWARNINGS", option));
        let (ours, theirs) = (outcome(typhon().arg("run")), outcome(&mut python()));
        assert_eq!((ours.out, ours.err, ours.code), (theirs.out, theirs.err, theirs.code), "{option}");
    }
}

#[test]
fn other_folders_have_modules() {
    let file = "tests/folders/app/tools/main.py";
    let outcome = |folders: &[&str], program: &mut Command| {
        run(program.arg(file).env("PYTHONPATH", std::env::join_paths(folders).expect("they are usual names")))
    };
    let folders = ["tests/folders", "tests/folders/other", "tests/folders/shared"];
    for folders in [&folders[..], &folders[..2]] {
        let ours = outcome(folders, typhon().arg("run"));
        let theirs = outcome(folders, &mut python());
        assert_eq!((&ours.out, ours.code == Some(0)), (&theirs.out, theirs.code == Some(0)), "{file}: {}", ours.err);
    }
    let found = outcome(&[], typhon().arg("check"));
    let hint =
        format!("{}`, where Python and Typhon look if `PYTHONPATH` has that", full(folders[0].as_ref()).display());
    assert!(found.err.contains(&hint), "{}", found.err);
}
