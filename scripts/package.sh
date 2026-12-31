#!/bin/sh
# Makes the archive of a release from a compiled program, and prints its path:
#
#     scripts/package.sh target/release/typhon aarch64-apple-darwin dist
#
# `install.sh` and `install.ps1` rely on the names in here. They can't change, because every released
# Typhon has one of these scripts inside of it for `typhon update`.

set -eu

program=$1 target=$2 folder=$3
notices=docs/third-party.md
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
name=typhon-$version-$target

for crate in $(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.lock | grep -v '^typhon'); do
    grep -q "\`$crate\`" "$notices" || { echo "error: $notices doesn't name $crate" >&2; exit 1; }
done

mkdir -p "$folder/$name"
case $target in *-windows-*) file=typhon.exe ;; *) file=typhon ;; esac
cp "$program" "$folder/$name/$file"
cp README.md LICENSE-MIT LICENSE-APACHE "$notices" "$folder/$name"
# Without this variable, `tar` on a Mac adds files with metadata.
COPYFILE_DISABLE=1 tar -czf - -C "$folder" "$name" >"$folder/$name.tar.gz"
rm -r "${folder:?}/$name"
echo "$folder/$name.tar.gz"
