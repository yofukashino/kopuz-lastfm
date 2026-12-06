.PHONY: build cargo-build clean-build bundle clean

build:
	cargo build --release --target wasm32-wasip2
	mkdir -p dist
	cp kopuz-plugin.toml dist/
	mv target/wasm32-wasip2/release/kopuz_lastfm.wasm dist/plugin.wasm

cargo-build:
	cargo build --release --target wasm32-wasip2

clean-build:
	rm -rf target dist
	build

bundle:
	rm -rf target dist
	make build
	rm -rf target

clean:
	rm -rf target dist
