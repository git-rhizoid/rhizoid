# The checks every change passes, declared once (one-research's backlog item checks-declared-once): what land's local
# route runs on the merged tree in a fresh worktree before main moves (`land --route local`), and all CI runs. In order,
# the run steps ci.yml had: licences, mold, format, clippy, tests, follow against idealkb's follow.sh, docs, and the
# build with the minimum supported Rust. mold, the MSRV toolchain and the pinned idealkb are kept under the cache, one
# folder per pin - never the user's ~/.local/bin; cargo runs --locked, so a check that rewrites Cargo.lock is refused.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/rhizoid/tools/$(shell cat bin/install-mold.sh bin/install-msrv.sh | sha256sum | cut -c1-16)
export PATH := $(TOOLS)/mold:$(PATH)
# rhizoid follow is compared with ideal-knowledge-base's bin/follow.sh at a release, not main: this line is the pin,
# moved by rhizoid-bump as a [[tool]] edge (decision 2026-12-03-ci-pins-idealkb)
IDEALKB_VERSION := 0.36.2
IDEALKB := $(TOOLS)/idealkb-v$(IDEALKB_VERSION)

.PHONY: land-check
land-check: $(TOOLS)/mold/ld.mold $(TOOLS)/msrv/bin/cargo $(IDEALKB)
	sh bin/check-licences.sh
	command -v ld.mold
	cargo fmt --all -- --check
	cargo clippy --workspace --all-features --all-targets --locked -- -D warnings
	cargo test --workspace --all-features --locked
	RHIZOID_IDEALKB="$(IDEALKB)" cargo test -p rhizoid-cli --test follow_agrees --locked
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
	PATH="$(TOOLS)/msrv/bin:$$PATH" CARGO_TARGET_DIR="$${CARGO_TARGET_DIR:-target}/msrv" cargo build --workspace --all-features --locked

$(TOOLS)/mold/ld.mold:
	MOLD_DEST=$(TOOLS)/mold sh bin/install-mold.sh
$(TOOLS)/msrv/bin/cargo:
	MSRV_DEST=$(TOOLS)/msrv sh bin/install-msrv.sh
$(IDEALKB):
	part="$@.part.$$$$" && git -c advice.detachedHead=false clone -q --depth 1 --branch v$(IDEALKB_VERSION) https://github.com/grenudi/ideal-knowledge-base "$$part" && { mv -T "$$part" "$@" 2>/dev/null || rm -rf "$$part"; }
