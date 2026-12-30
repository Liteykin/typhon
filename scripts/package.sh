#!/bin/sh
# Makes the archive of a release from a compiled program, and prints its path:
#
#     scripts/package.sh target/release/typhon aarch64-apple-darwin dist
#
# `install.sh` relies on the names in here. They can't change, because every released Typhon has that
# script inside of it for `typhon update`.

set -eu

program=$1 target=$2 folder=$3
notices=docs/third-party.md
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
name=typhon-$version-$target

for crate in $(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.lock | grep -v '^typhon'); do
    grep -q "\`$crate\`" "$notices" || { echo "error: $notices doesn't name $crate" >&2; exit 1; }
done

mkdir -p "$folder/$name"
cp "$program" "$folder/$name/typhon"
cp README.md LICENSE-MIT LICENSE-APACHE "$notices" "$folder/$name"
# Without this variable, `tar` on a Mac adds files with metadata.
COPYFILE_DISABLE=1 tar -czf "$folder/$name.tar.gz" -C "$folder" "$name"
rm -r "${folder:?}/$name"
echo "$folder/$name.tar.gz"
