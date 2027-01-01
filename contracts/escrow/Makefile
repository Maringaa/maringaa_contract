default: build

all: test

test:
	cargo test

clippy:
	cargo clippy --all-targets -- -D warnings

build:
	stellar contract build
	@ls -l target/wasm32v1-none/release/*.wasm

fmt:
	cargo fmt --all

clean:
	cargo clean
