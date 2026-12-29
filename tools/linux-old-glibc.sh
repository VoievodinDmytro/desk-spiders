#!/bin/sh
# Builds the Linux program against the glibc of Ubuntu 22.04, so that it starts on older systems than the one it is built on.
# Usage, from anywhere, on Ubuntu with Rust, gcc and dpkg (no root needed):  sh tools/linux-old-glibc.sh
# The program is put into target/old-glibc/release/desk-spiders; the old libraries are unpacked beside it, the system is not touched.
# RELEASE=noble (or another) picks a different base.
set -eu
cd "$(dirname "$0")/.."
release=${RELEASE:-jammy}
target=${CARGO_TARGET_DIR:-$PWD/target}/old-glibc
old=$target/sysroot-$release
apt=$target/apt-$release
if [ ! -e "$old/usr/lib/x86_64-linux-gnu/libc.so" ]; then
    mkdir -p "$apt/lists/partial" "$apt/cache/archives/partial" "$apt/debs" "$old"
    printf 'deb http://archive.ubuntu.com/ubuntu %s main\ndeb http://archive.ubuntu.com/ubuntu %s-updates main\n' "$release" "$release" > "$apt/sources.list"
    : > "$apt/status"
    # apt with lists, cache and a package database of its own: the signatures are checked as usual
    fetch() {
        apt-get -o Dir::State::Lists="$apt/lists" -o Dir::Cache="$apt/cache" -o Dir::State::status="$apt/status" \
            -o Dir::Etc::sourcelist="$apt/sources.list" -o Dir::Etc::sourceparts=- -o APT::Sandbox::User="$(id -un)" "$@"
    }
    fetch update
    (cd "$apt/debs" && fetch download libc6 libc6-dev libgcc-s1)
    for f in "$apt"/debs/*.deb; do dpkg -x "$f" "$old"; done
    # the loader is linked by an absolute path, which would lead to the one of this system
    if [ -L "$old/lib64/ld-linux-x86-64.so.2" ]; then
        ln -sfn ../lib/x86_64-linux-gnu/ld-linux-x86-64.so.2 "$old/lib64/ld-linux-x86-64.so.2"
    fi
fi
flags="-C link-arg=--sysroot=$old -C link-arg=-B$old/usr/lib/x86_64-linux-gnu/ -C link-arg=-L$old/usr/lib/x86_64-linux-gnu -C link-arg=-L$old/lib/x86_64-linux-gnu"
CARGO_TARGET_DIR=$target RUSTFLAGS="$flags" cargo build --release
echo "$target/release/desk-spiders needs at least:"
grep -ao 'GLIBC_2\.[0-9]*' "$target/release/desk-spiders" | sort -uV | tail -n 1
