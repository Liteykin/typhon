# Install Typhon

```sh
curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | sh
```

This puts one file, `typhon`, into `~/.local/bin`. You don't need Python, Rust or administrator
rights for it.

You can also [build it from source](#from-source).

Check that it works:

```sh
typhon --version
```

If your shell says `command not found`, run the line that the installer showed at its end, and open
a new terminal.

Now write a program and run it:

```sh
echo 'print("Hello from Typhon")' > hello.py
typhon run hello.py
```

`typhon help` lists all commands, and `typhon why` has all rules on one page.

## Where it runs

| System | |
|---|---|
| Mac with Apple silicon (M1 or newer), macOS 11 or newer | ✓ |
| Linux on x86-64 or ARM64, with glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora 36, and what came after them | ✓ |
| Mac with an Intel processor | no |
| Windows | no |
| Alpine, and other Linux systems with musl | no |

## Update

```sh
typhon update
```

This replaces `typhon` with the newest version. `typhon update 0.2.0` gets a certain one, which can
also be an older one. If anything goes wrong, the version that you have stays.

Typhon 0.1.1 and older don't have this command. There, run the first command of this page again. It
takes a certain version too:

```sh
curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | TYPHON_VERSION=0.1.1 sh
```

`TYPHON_INSTALL_DIR` picks another folder in the same way.

If you built Typhon [from source](#from-source), run `git pull` and then
`cargo install --locked --path crates/typhon` in its folder.

## Uninstall

```sh
typhon clean --all
rm ~/.local/bin/typhon
```

The first one deletes [what Typhon has compiled](#where-compiled-programs-are), except in your other
projects: there, it is in `.typhon_cache`.

## Where compiled programs are

`typhon run` keeps what it has compiled, so that a program starts faster the next time:

| | |
|---|---|
| In a project | `.typhon_cache`, next to the nearest `pyproject.toml`, or at the top of the Git repository |
| Outside of projects, or if nothing can be written there | `~/.cache/typhon`, or `typhon` in `XDG_CACHE_HOME` |
| With `TYPHON_CACHE_DIR` | `typhon` in that folder, for everything |

Both variables need a full path. A relative one is ignored.

You can delete these folders at any time, and don't have to: each one keeps up to 100 MB, and the oldest
results go first. Git leaves them out, and so do programs for backups that look for a `CACHEDIR.TAG`.

```sh
typhon clean         # the project around the current folder
typhon clean app/    # the project around another folder
typhon clean --all   # also what is kept outside of projects
```

Typhon only runs what it has compiled for you. A `.typhon_cache` that came with a download, or that
somebody else has written, is ignored. A key in `~/.cache/typhon` makes that certain, so keep this folder
out of images and archives for others. If you choose another folder, the key is there: never take one that
came with a project. `typhon clean --all` deletes the key too, so all your projects compile anew after it.

## Programs to give away

`typhon run` needs nothing else. `typhon build` makes one fast file that runs without Typhon, and
for that it needs `clang` 18 or newer:

| System | Command |
|---|---|
| Mac | `xcode-select --install` |
| Ubuntu 24.04, Debian 13, and newer | `sudo apt install clang` |
| Fedora | `sudo dnf install clang` |
| Arch | `sudo pacman -S clang` |

On a Mac, `clang --version` has to say 17 or more, because Apple counts differently. The `clang` of
Ubuntu 22.04 and Debian 12 is too old. [apt.llvm.org](https://apt.llvm.org) has a newer one for them.

```sh
typhon build hello.py -o hello
./hello
```

## From source

You need [Rust](https://rustup.rs) 1.101 or newer, `git`, and a C compiler, which is `clang` from
above or `gcc`. If you have never used Rust, the first command installs it. Open a new terminal
after it.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
git clone https://github.com/Liteykin/typhon
cd typhon
cargo install --locked --path crates/typhon
```

This takes a few minutes and puts `typhon` into `~/.cargo/bin`. Please don't use
`cargo install --git`: it leaves out a setting in `.cargo/config.toml` that Typhon needs on Linux.

`cargo test` runs all tests. They compare Typhon with CPython 3.15, so `python3` has to be that
version, or `TYPHON_PYTHON` has to say where it is. They also need `clang`.

## Check a download

The installer compares every download with its SHA-256 in the release. That finds a damaged file, but
not one that somebody has exchanged together with its SHA-256. GitHub's `gh` finds that too: it says
whether an archive was really built from this project.

```sh
gh attestation verify typhon-*.tar.gz --repo Liteykin/typhon
```
