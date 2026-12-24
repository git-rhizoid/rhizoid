# The checks every change passes, declared once (one-research's backlog item checks-declared-once): what land's local
# route runs on the merged tree in a fresh worktree before main moves (`land --route local`), and all CI runs. In order,
# the run steps ci.yml had: mold, format, clippy, tests (follow's conformance among them, docs/slice.md), docs, and the
# build with the minimum supported Rust. mold and the MSRV toolchain are kept under the cache, one
# folder per pin - never the user's ~/.local/bin; cargo runs --locked, so a check that rewrites Cargo.lock is refused.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/rhizoid/tools/$(shell cat bin/install-mold.sh bin/install-msrv.sh | sha256sum | cut -c1-16)
export PATH := $(TOOLS)/mold:$(PATH)

.PHONY: land-check
land-check: $(TOOLS)/mold/ld.mold $(TOOLS)/msrv/bin/cargo
	command -v ld.mold
	cargo fmt --all -- --check
	cargo clippy --workspace --all-features --all-targets --locked -- -D warnings
	# the tests get an empty temp folder of their own; rmdir fails the check if anything is left in it, pass or fail
	T=$$(mktemp -d) && { TMPDIR="$$T" cargo test --workspace --all-features --locked; s=$$?; rmdir "$$T" && exit $$s; }
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
	PATH="$(TOOLS)/msrv/bin:$$PATH" CARGO_TARGET_DIR="$${CARGO_TARGET_DIR:-target}/msrv" cargo build --workspace --all-features --locked

$(TOOLS)/mold/ld.mold:
	MOLD_DEST=$(TOOLS)/mold sh bin/install-mold.sh
$(TOOLS)/msrv/bin/cargo:
	MSRV_DEST=$(TOOLS)/msrv sh bin/install-msrv.sh
