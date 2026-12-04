.PHONY: lint build clean install fmt clippy check-openapi update-openapi test qa release bump-homebrew

CARGO ?= cargo
HOMEBREW_TAP ?= $(abspath ../homebrew-tap)
VERSION ?= $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
TAG ?= v$(VERSION)

lint: fmt clippy check-openapi

fmt:
	$(CARGO) fmt --all -- --check

clippy:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

check-openapi:
	ruby scripts/update-openapi.rb --check

update-openapi:
	ruby scripts/update-openapi.rb

build:
	$(CARGO) build --workspace

clean:
	$(CARGO) clean

test:
	$(CARGO) test --workspace

qa: lint test

install:
	$(CARGO) install --path timely --locked

# After a successful publish, wipe target/ so release and tooling artifacts do not accumulate.
# `cargo run -p release` alone does not clean.
release:
	$(CARGO) run -p release
	$(MAKE) clean

# Requires the GitHub tag to exist. Updates sibling homebrew-tap.
bump-homebrew:
	@test -n "$(VERSION)" || (echo "could not read version from Cargo.toml" >&2; exit 2)
	$(HOMEBREW_TAP)/scripts/bump-formula.sh \
		--formula timely-cli \
		--tag "$(TAG)" \
		--repository amkisko/timely-cli.rs \
		--commit

.PHONY: pressure-bench
pressure-bench:
	ruby benchmarks/pressure.rb --calibrate
	PRESSURE_LOADS=10,50,200 PRESSURE_SAMPLES=3 ruby benchmarks/pressure.rb --gate
