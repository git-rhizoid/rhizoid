#!/bin/sh
# Installs Rust 1.75.0, the minimum supported version (Cargo.toml's rust-version, clippy.toml's msrv), from Rust's dist
# server: rustc, cargo and the standard library alone, each checked against the sha256 written here (the dist's own
# .sha256 files when the pin was set). `make land-check` builds the workspace with it, as CI's msrv job did.
# It is laid out beside DIR and moved into place whole, so DIR is either complete or absent: a run cut short, or two
# at once, never leave half a toolchain for the next run to take as installed.
#   MSRV_DEST=DIR sh bin/install-msrv.sh    installs the toolchain under DIR (DIR/bin/cargo), never ~/.local/bin
set -eu
version=1.75.0
target=x86_64-unknown-linux-gnu
[ "$(uname -m)" = x86_64 ] || { echo "install-msrv: the pinned toolchain is $target only, not $(uname -m)" >&2; exit 1; }
dest="${MSRV_DEST:?MSRV_DEST names the folder the toolchain goes in}"
work="$dest.part.$$"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work"
dist=https://static.rust-lang.org/dist
curl -fsSL -o "$work/rustc.tar.xz" "$dist/rustc-$version-$target.tar.xz"
curl -fsSL -o "$work/cargo.tar.xz" "$dist/cargo-$version-$target.tar.xz"
curl -fsSL -o "$work/rust-std.tar.xz" "$dist/rust-std-$version-$target.tar.xz"
cat > "$work/SHA256SUMS" <<SUMS
2824ba4045acdddfa436da4f0bb72807b64a089aa2e7c9a66ca1a3a571114ce7  $work/rustc.tar.xz
6ac164e7da969a1d524f747f22792e9aa08bc7446f058314445a4f3c1d31a6bd  $work/cargo.tar.xz
136b132199f7bbda2aa0bbff6d1e6ae7d5fca2994a2f2a432a5e99de224b6314  $work/rust-std.tar.xz
SUMS
sha256sum --quiet -c "$work/SHA256SUMS" || { echo "install-msrv: a download does not match its pinned sha256" >&2; exit 1; }
tar -xJf "$work/rustc.tar.xz" -C "$work"
tar -xJf "$work/cargo.tar.xz" -C "$work"
tar -xJf "$work/rust-std.tar.xz" -C "$work"
sh "$work/rustc-$version-$target/install.sh" --prefix="$work/rust" --disable-ldconfig >/dev/null
sh "$work/cargo-$version-$target/install.sh" --prefix="$work/rust" --disable-ldconfig >/dev/null
sh "$work/rust-std-$version-$target/install.sh" --prefix="$work/rust" --disable-ldconfig >/dev/null
# another run that finished first has put the same toolchain there: this one's copy goes with the trap
mv -T "$work/rust" "$dest" 2>/dev/null || test -x "$dest/bin/cargo"
echo "Rust $version installed in $dest"
