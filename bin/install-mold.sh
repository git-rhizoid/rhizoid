#!/bin/sh
# Installs mold, the linker .cargo/config.toml names, from its pinned release (rui314/mold) - the version shell.nix's
# pinned nixpkgs gives, so `make land-check`, CI and the dev shell link alike - checked against the sha256 written
# here (taken from the release's tarball when the pin was set; the release publishes no checksums of its own).
# It is laid out beside DIR and moved into place whole, so DIR is either complete or absent: a run cut short, or two
# at once, never leave half of it for the next run to take as installed.
#   MOLD_DEST=DIR sh bin/install-mold.sh    puts ld.mold and mold in DIR, never ~/.local/bin unless asked
set -eu
version=2.31.0
want=f0b28cc2aa39be1384e4d82693ba3e65150865514939e333b7252d50d0f4a46a
[ "$(uname -m)" = x86_64 ] || { echo "install-mold: the pinned build is x86_64 only, not $(uname -m)" >&2; exit 1; }
name="mold-$version-x86_64-linux"
dest="${MOLD_DEST:?MOLD_DEST names the folder mold goes in}"
work="$dest.part.$$"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin"
curl -fsSL -o "$work/$name.tar.gz" "https://github.com/rui314/mold/releases/download/v$version/$name.tar.gz"
have=$(sha256sum "$work/$name.tar.gz" | cut -d' ' -f1)
[ "$want" = "$have" ] || { echo "install-mold: the download does not match the pinned sha256" >&2; exit 1; }
tar -xzf "$work/$name.tar.gz" -C "$work"
install -m 755 "$work/$name/bin/mold" "$work/bin/mold"
ln -s mold "$work/bin/ld.mold"
# another run that finished first has put the same mold there: this one's copy goes with the trap
mv -T "$work/bin" "$dest" 2>/dev/null || test -x "$dest/ld.mold"
echo "mold $version installed in $dest"
