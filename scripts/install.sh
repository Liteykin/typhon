#!/bin/sh
# Installs Typhon, or brings it up to date:
#
#     curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | sh
#
# It puts one file, `typhon`, into `~/.local/bin`, and changes nothing else. Two variables in the
# environment change that: `TYPHON_VERSION=0.1.1` selects a version, and `TYPHON_INSTALL_DIR` a
# folder.
#
# Everything is in functions, and the last line calls them. So nothing happens if the download of
# this file is cut off.

set -eu

PROJECT=https://github.com/Liteykin/typhon
# The tests set this to a folder of their own.
RELEASES=${TYPHON_RELEASES:-$PROJECT/releases}

fail() {
    printf 'error: %s\n' "$1" >&2
    exit 1
}

# Finds the archive for this computer.
find_target() {
    system=$(uname -s)
    processor=$(uname -m)
    # Under Rosetta, a Mac with Apple silicon says that it has an Intel processor.
    if [ "$system" = Darwin ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
        processor=arm64
    fi
    case "$system $processor" in
        "Darwin arm64") target=aarch64-apple-darwin ;;
        "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-gnu ;;
        "Linux x86_64" | "Linux amd64") target=x86_64-unknown-linux-gnu ;;
        Darwin*) fail "Typhon needs a Mac with Apple silicon (M1 or newer), and this one has an Intel processor." ;;
        MINGW* | MSYS* | CYGWIN*) fail "Typhon doesn't run on Windows. It runs on Linux and on Macs with Apple silicon." ;;
        *) fail "Typhon doesn't run on $system with a processor of the kind $processor. It runs on Linux (x86-64 and ARM64) and on Macs with Apple silicon." ;;
    esac
    if [ "$system" = Linux ] && ldd --version 2>&1 | grep -qi musl; then
        fail "Typhon needs a Linux with glibc, such as Ubuntu, Debian or Fedora. This one has musl, like Alpine."
    fi
}

# Downloads a file. Returns 1 if there is none at this address.
download() {
    # Only the tests download without encryption.
    case $1 in https:*) allowed="=https" ;; *) allowed="=http,https" ;; esac
    # With `--retry`, some versions of curl succeed even if the file isn't there.
    if status=$(curl --proto "$allowed" --retry 3 -fsSL -w '%{http_code}' -o "$2" "$1" 2>"$temporary/problem") &&
        [ "$status" = 200 ]; then
        return 0
    fi
    [ "$status" = 404 ] || fail "can't download $1
$(cat "$temporary/problem")"
    return 1
}

checksum() {
    if command -v sha256sum >/dev/null; then
        sha256sum <"$1" | cut -d ' ' -f 1
    elif command -v shasum >/dev/null; then
        shasum -a 256 <"$1" | cut -d ' ' -f 1
    else
        fail "can't check the download, because neither \`sha256sum\` nor \`shasum\` is here."
    fi
}

no_release() {
    if [ -n "$wanted" ]; then
        fail "there is no Typhon $wanted. All versions are at $PROJECT/releases"
    fi
    fail "there is no release of Typhon yet. With Rust (https://rustup.rs), you can build it yourself:

    git clone $PROJECT
    cd typhon
    cargo install --locked --path crates/typhon"
}

# Prints the command that adds the folder to `PATH` permanently, which depends on the shell.
path_line() {
    case ${SHELL:-} in
        */zsh) echo "echo 'export PATH=\"$folder:\$PATH\"' >> ~/.zshrc" ;;
        */bash)
            # On a Mac, a new terminal window doesn't read `.bashrc`.
            if [ "$system" = Darwin ]; then file=.bash_profile; else file=.bashrc; fi
            echo "echo 'export PATH=\"$folder:\$PATH\"' >> ~/$file"
            ;;
        */fish) echo "fish_add_path \"$folder\"" ;;
        *) echo "echo 'export PATH=\"$folder:\$PATH\"' >> ~/.profile" ;;
    esac
}

main() {
    command -v curl >/dev/null || fail "\`curl\` is missing."
    command -v tar >/dev/null || fail "\`tar\` is missing."
    folder=${TYPHON_INSTALL_DIR:-${HOME:?"has to be set, or TYPHON_INSTALL_DIR"}/.local/bin}
    wanted=${TYPHON_VERSION:-}
    wanted=${wanted#v}
    find_target

    temporary=$(mktemp -d)
    new=''
    trap 'rm -rf "$temporary" ${new:+"$new"}' EXIT
    trap 'exit 1' HUP INT TERM

    # The list of checksums also says which version is the latest.
    if [ -n "$wanted" ]; then from=$RELEASES/download/v$wanted; else from=$RELEASES/latest/download; fi
    download "$from/SHA256SUMS" "$temporary/sums" || no_release
    expected='' archive=''
    while read -r sum name; do
        case $name in typhon-*-"$target".tar.gz) expected=$sum archive=$name ;; esac
    done <"$temporary/sums"
    [ -n "$archive" ] || fail "this release has nothing for $target."
    version=${archive#typhon-}
    version=${version%-"$target".tar.gz}

    echo "Downloading Typhon $version for $target"
    download "$RELEASES/download/v$version/$archive" "$temporary/$archive" || fail "$archive is missing in the release."
    found=$(checksum "$temporary/$archive")
    if [ "$found" != "$expected" ]; then
        fail "the download is damaged, so nothing was installed. Its SHA-256 is
    $found
and should be
    $expected"
    fi
    tar -xzf "$temporary/$archive" -C "$temporary"

    # The new program is put next to the old one, and has to start there. Then it replaces the old
    # one in a single step, which doesn't disturb a Typhon that is running.
    mkdir -p "$folder" || fail "can't make the folder $folder"
    folder=$(cd "$folder" && pwd)
    new=$folder/.typhon-$$
    cp "$temporary/${archive%.tar.gz}/typhon" "$new" || fail "can't write into $folder"
    chmod 755 "$new"
    if ! problem=$("$new" --version 2>&1 </dev/null); then
        fail "Typhon doesn't start on this system, so nothing was installed. On Linux it needs glibc 2.35 or newer.
$problem"
    fi
    mv -f "$new" "$folder/typhon"
    new=''

    echo "Installed $folder/typhon"
    echo
    case ":${PATH:-}:" in
        *":$folder:"*)
            first=$(command -v typhon || true)
            if [ "$first" != "$folder/typhon" ]; then
                echo "There is another one at $first, which comes first. Remove it to use the new one."
                echo
            fi
            ;;
        *)
            echo "Your shell doesn't look into this folder yet. Run this line once, and open a new terminal:"
            echo
            echo "    $(path_line)"
            echo
            ;;
    esac
    echo "Try it:"
    echo
    echo "    echo 'print(\"Hello from Typhon\")' > hello.py"
    echo "    typhon run hello.py"
}

main "$@"
