#!/bin/sh
# Installs Typhon, or brings it up to date:
#
#     curl -fsSL https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.sh | sh
#
# It puts one file, `typhon`, into `~/.local/bin`, and changes nothing else. Two variables in the
# environment change that: `TYPHON_VERSION=0.1.1` selects a version, and `TYPHON_INSTALL_DIR` a
# folder.
#
# `typhon update` has this file inside of it and runs it too. It sets `TYPHON_INSTALLED` to its own
# version, so that nothing happens if that is the newest one.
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
        MINGW* | MSYS* | CYGWIN*) fail "on Windows, PowerShell installs Typhon:

    irm https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.ps1 | iex" ;;
        *) fail "Typhon doesn't run on $system with a processor of the kind $processor. It runs on Linux and Windows (x86-64 and ARM64) and on Macs with Apple silicon." ;;
    esac
    if [ "$system" = Linux ] && ldd --version 2>&1 | grep -qi musl; then
        fail "Typhon needs a Linux with glibc, such as Ubuntu, Debian or Fedora. This one has musl, like Alpine."
    fi
}

# Downloads a file. Returns 1 if there is none at this address.
download() {
    # Only the tests download without encryption, and from this computer.
    case $1 in http://127.0.0.1:*) allowed="=http" ;; *) allowed="=https" ;; esac
    # `~/.curlrc` may set a proxy, but not switch off the check of who answers.
    # With `--retry`, some versions of curl succeed even if the file isn't there.
    if status=$(curl --no-insecure --no-include --proto "$allowed" --connect-timeout 20 --speed-limit 1 --speed-time 30 \
        --retry 3 --retry-max-time 60 -fsSL -w '%{http_code}' -o "$2" "$1" 2>"$temporary/problem") &&
        [ "$status" = 200 ]; then
        return 0
    fi
    [ "$status" = 404 ] || fail "can't download $1
$(head -n 1 "$temporary/problem")"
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
    for tool in curl tar; do
        command -v "$tool" >/dev/null || fail "\`$tool\` is missing; your system's packages have it."
    done
    folder=${TYPHON_INSTALL_DIR:-${HOME:?"has to be set, or TYPHON_INSTALL_DIR"}/.local/bin}
    wanted=${TYPHON_VERSION:-}
    wanted=${wanted#v}
    installed=${TYPHON_INSTALLED:-}
    case $wanted in *[!0-9A-Za-z.+-]*) fail "\`$wanted\` is no version. All versions are at $PROJECT/releases" ;; esac
    find_target

    temporary=$(mktemp -d) || fail "can't make a temporary folder"
    new=''
    trap 'rm -rf "$temporary" ${new:+"$new"}' EXIT
    trap 'exit 1' HUP INT TERM

    # The list of checksums also says which version is the latest.
    if [ -n "$wanted" ]; then from=$RELEASES/download/v$wanted; else from=$RELEASES/latest/download; fi
    download "$from/SHA256SUMS" "$temporary/sums" || no_release
    expected='' archive=''
    while read -r sum name; do
        case $name in typhon-[0-9]*-"$target".tar.gz) expected=$sum archive=$name ;; esac
    done <"$temporary/sums"
    [ -n "$archive" ] || fail "this release has nothing for $target."
    version=${archive#typhon-}
    version=${version%-"$target".tar.gz}

    if [ "$version" = "$installed" ]; then
        if [ -n "$wanted" ]; then
            echo "Typhon $version is installed already"
        else
            echo "Typhon $version is the newest version"
        fi
        return
    fi
    if [ -n "$installed" ] && [ -z "$wanted" ]; then
        older=$(printf '%s\n' "$installed" "$version" | sort -t . -k 1,1n -k 2,2n -k 3,3n | head -n 1)
        # A version like 0.2.0-rc.1 comes before 0.2.0.
        if [ "$older" = "$version" ] && [ "$version" != "${installed%%-*}" ]; then
            echo "Typhon $installed stays, because the newest release is $version"
            return
        fi
    fi
    if [ -e "$folder" ] && [ ! -w "$folder" ]; then
        fail "can't write into $folder${installed:+. Run this again with \`sudo\`}"
    fi

    echo "Downloading Typhon $version for $target"
    download "$RELEASES/download/v$version/$archive" "$temporary/$archive" || fail "$archive is missing in the release."
    found=$(checksum "$temporary/$archive")
    if [ "$found" != "$expected" ]; then
        fail "the download is damaged, so nothing was installed. Its SHA-256 is
    $found
and should be
    $expected"
    fi
    tar -xzf "$temporary/$archive" -C "$temporary" || fail "can't unpack the download"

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
    mv -f "$new" "$folder/typhon" || fail "can't replace $folder/typhon"
    new=''

    if [ -n "$installed" ]; then
        echo "Updated Typhon $installed to $version"
        return
    fi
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
