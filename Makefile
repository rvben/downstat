.PHONY: build release test test-network lint msrv lint-actions fmt check conformance clean install release-patch release-minor release-major update-deps

build:
	cargo build --locked

release:
	cargo build --release --locked

test:
	cargo nextest run --locked

# Tests that query live registries (marked #[ignore]); they depend on current
# upstream data, so they stay out of `make test` and the dependency gates.
test-network:
	cargo nextest run --locked --run-ignored ignored-only

lint-actions:
	uvx zizmor@1.33.1 --min-severity=medium .github/workflows/

lint:
	cargo fmt -- --check
	cargo clippy --locked --all-targets -- -D warnings

# The rust-version Cargo.toml declares, checked with that exact toolchain.
MSRV := $(shell sed -n 's/^rust-version *= *"\(.*\)"/\1/p' Cargo.toml)

msrv:
	cargo +$(MSRV) check --locked --all-targets

fmt:
	cargo fmt

check: lint test

# Score the binary against The CLI Spec (clispec.dev). Requires `clispec`
# (cargo install clispec). The schema's conformance to clispec v0.3 is also
# verified hermetically by `make test`.
conformance: release
	clispec score ./target/release/downstat

clean:
	cargo clean

install: release
	mkdir -p ~/.local/bin
	cp target/release/downstat ~/.local/bin/downstat

update-deps:
	upd --apply --max-bump minor --lang rust,actions

release-patch:
	vership bump patch

release-minor:
	vership bump minor

release-major:
	vership bump major
