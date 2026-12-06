.PHONY: build cargo-build clean-build bundle clean package

BASE_URL = https://github.com/yofukashino/kopuz-lastfm/releases/download/$(GITHUB_REF_NAME)

build:
	cargo build --release --target wasm32-wasip2
	mkdir -p dist
	cp kopuz-plugin.toml dist/
	mv target/wasm32-wasip2/release/kopuz_lastfm.wasm dist/plugin.wasm

cargo-build:
	cargo build --release --target wasm32-wasip2

clean-build:
	rm -rf target dist
	make build

bundle:
	rm -rf target dist
	make build
	rm -rf target

clean:
	rm -rf target dist

package:
	make bundle
	sed \
		-e "s|{{VERSION}}|$$(sed -n 's/^version = \"\(.*\)\"/\1/p' kopuz-plugin.toml | head -n1)|g" \
		-e 's|{{BASE_URL}}|https://github.com/yofukashino/kopuz-lastfm/releases/download/|g' \
		-e "s|{{MANIFEST_SHA256}}|$$(sha256sum dist/kopuz-plugin.toml | cut -d' ' -f1)|g" \
		-e "s|{{COMPONENT_SHA256}}|$$(sha256sum dist/plugin.wasm | cut -d' ' -f1)|g" \
		listing.json > dist/listing.json