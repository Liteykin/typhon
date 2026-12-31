//! Runs the scripts that install Typhon, and `typhon update`, against releases on a local server.
//!
//! The archive of a release comes from `scripts/package.sh`, like that of a real one. Each test has a
//! server and a home folder.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The root folder of the project.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Place {
    folder: PathBuf,
    address: String,
    /// The number of files that were requested.
    asked: Arc<AtomicUsize>,
}

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("typhon-install-{}-{name}", std::process::id()));
        for part in ["home", "releases", "commands", "project/docs"] {
            fs::create_dir_all(folder.join(part)).expect("it can be made");
        }
        for file in ["Cargo.lock", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "docs/third-party.md"] {
            fs::copy(Path::new(ROOT).join(file), folder.join("project").join(file)).expect("it can be copied");
        }
        // Windows writes a whole path in a way that few programs understand.
        let folder = if cfg!(windows) { folder } else { folder.canonicalize().expect("it exists") };
        let (address, asked) = serve(folder.join("releases"));
        Place { folder, address, asked }
    }

    /// Where the scripts install the program by default.
    fn typhon(&self) -> PathBuf {
        self.folder.join("home").join(".local").join("bin").join(format!("typhon{EXE_SUFFIX}"))
    }

    /// Makes a release, which then counts as the newest one. Returns its archive.
    fn publish_file(&self, version: &str, program: &Path, target: &str) -> PathBuf {
        let folder = self.folder.join("releases").join("download").join(format!("v{version}"));
        let project = self.folder.join("project");
        let manifest = include_str!("../../../../Cargo.toml").replacen(VERSION, version, 1);
        fs::write(project.join("Cargo.toml"), manifest).expect("it can be written");
        let mut package = Command::new("sh");
        package.arg(format!("{ROOT}/scripts/package.sh")).arg(program).arg(target).arg(&folder).current_dir(project);
        let made = package.output().expect("it starts");
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let mut sum = Command::new("sh");
        sum.args([
            "-c",
            "{ sha256sum *.tar.gz 2>/dev/null || shasum -a 256 *.tar.gz; } > SHA256SUMS && \
             mkdir -p ../../latest && cp -R . ../../latest/download",
        ]);
        assert!(sum.current_dir(&folder).status().expect("it starts").success());
        PathBuf::from(String::from_utf8(made.stdout).expect("a path is text").trim_end())
    }

    /// Expects a failure that leaves everything as it was.
    fn fails(&self, status: i32, reason: &str, run: impl FnOnce() -> (Option<i32>, String)) {
        let before = (self.files(), fs::read(self.typhon()).ok());
        let (code, text) = run();
        assert_eq!(code, Some(status), "{text}");
        assert!(text.contains("error: ") && text.contains(reason), "{text}");
        assert!(before == (self.files(), fs::read(self.typhon()).ok()), "{text}");
    }

    /// All files in the home folder.
    fn files(&self) -> Vec<PathBuf> {
        let (mut files, mut folders) = (vec![], vec![self.folder.join("home")]);
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).expect("it exists") {
                let path = entry.expect("it is readable").path();
                if path.is_dir() { folders.push(path) } else { files.push(path) }
            }
        }
        files
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Serves a folder until the tests end.
fn serve(folder: PathBuf) -> (String, Arc<AtomicUsize>) {
    let server = TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let address = format!("http://{}", server.local_addr().expect("it has one"));
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            count.fetch_add(1, Ordering::Relaxed);
            let lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let request: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
            let path = request.first().and_then(|line| line.split(' ').nth(1)).unwrap_or("/");
            let file = fs::read(folder.join(&path[1..]));
            let status = if file.is_ok() { "200 OK" } else { "404 Not Found" };
            let body = file.unwrap_or_default();
            let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(&[head.as_bytes(), &body].concat());
        }
    });
    (address, asked)
}

/// The system and the processor that run this test.
fn target() -> String {
    let system = match std::env::consts::OS {
        "macos" => "apple-darwin",
        "windows" => "pc-windows-msvc",
        _ => "unknown-linux-gnu",
    };
    format!("{}-{system}", std::env::consts::ARCH)
}
