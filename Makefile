.PHONY: help run test lint build release

help:
	@echo "make run      play the game"
	@echo "make test     run the tests"
	@echo "make lint     run clippy, failing on warnings"
	@echo "make build    build the optimized game"
	@echo "make release  tag the Cargo.toml version and push it; GitHub publishes it"

run:
	cargo run --release

test:
	cargo test --locked

lint:
	cargo clippy --locked --all-targets -- -D warnings

build:
	cargo build --release --locked

# Refuses uncommitted work, because the tag would leave it out.
release:
	@test -z "$$(git status --porcelain)" || { echo "Commit your changes first."; exit 1; }
	$(MAKE) test
	version=$$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | tr -d '\r') && git tag "v$$version" && git push origin "v$$version"
