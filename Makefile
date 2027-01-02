.DEFAULT_GOAL := help

.PHONY: help build build-release release install check test lint fmt fmt-check run blank demo smoke screenshot screenshot-disconnected hooks clean

help: ## Show available commands
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z_-]+:.*## / {printf "  %-24s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build the debug binary in target/debug
	cargo build --locked

build-release: ## Build the optimized binary in target/release
	cargo build --locked --release

release: ## Prepare a release: TYPE=current, patch, minor, or major
	./scripts/prepare-release "$(TYPE)"

install: ## Build release and install to ~/.local/bin, plus desktop integration
	./scripts/install

check: ## Run formatting, Clippy, Rust tests, and Linux Lua checks
	./scripts/check

test: ## Run all Rust tests and Linux Lua checks
	cargo test --locked --all-targets
	@if [ "$$(uname -s)" = Linux ]; then lua tests/hyprland-dismiss.lua; fi

lint: ## Run Clippy with warnings denied
	cargo clippy --locked --all-targets -- -D warnings

fmt: ## Format Rust source
	cargo fmt --all

fmt-check: ## Check Rust formatting without changing files
	cargo fmt --all -- --check

run: ## Run the app with selected-text capture and the real account
	cargo run --locked

blank: ## Run with an empty title and the real account
	cargo run --locked -- --blank

demo: ## Run with sample data and no account access
	cargo run --locked -- --demo

smoke: ## Briefly render the demo, then exit
	cargo run --locked -- --smoke-test

screenshot: ## Refresh docs/dialog.png using sample data
	cargo run --locked --example screenshot -- docs/dialog.png

screenshot-disconnected: ## Refresh docs/disconnected.png using sample data
	cargo run --locked --example screenshot -- docs/disconnected.png --disconnected

hooks: ## Enable the repository's local Git hooks
	./scripts/setup-hooks

clean: ## Remove Cargo build artifacts
	cargo clean
