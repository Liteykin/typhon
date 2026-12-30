# Install Typhon

```sh
curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | sh
```

This puts one file, `typhon`, into `~/.local/bin`. You don't need Python, Rust or administrator
rights for it.

> There is no release yet, so this command has nothing to download. Until then, build Typhon
> [from source](#from-source).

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

Run the first command again. To get a certain version:

```sh
curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | TYPHON_VERSION=0.1.0 sh
```

`TYPHON_INSTALL_DIR` picks another folder in the same way.

## Uninstall

```sh
rm -rf ~/.local/bin/typhon ~/.cache/typhon
```

The second one is where Typhon keeps compiled programs, so that they start faster the next time.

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

The installer compares every download with its SHA-256 in the release. If you have GitHub's `gh`,
you can also see that an archive was really built from this project:

```sh
gh attestation verify typhon-*.tar.gz --repo Liteykin/typhon
```
