DIST_DIR := dist
BIN_NAME := feather

.PHONY: all release release-all linux-amd64 linux-arm64 darwin-amd64 darwin-arm64 windows-amd64 checksums clean test

all: linux-amd64

$(DIST_DIR):
	mkdir -p $(DIST_DIR)

linux-amd64: | $(DIST_DIR)
	cargo build --release --target x86_64-unknown-linux-gnu
	cp target/x86_64-unknown-linux-gnu/release/$(BIN_NAME) $(DIST_DIR)/$(BIN_NAME)-linux-amd64

linux-arm64: | $(DIST_DIR)
	PKG_CONFIG_ALLOW_CROSS=1 \
	PKG_CONFIG_PATH=$${PKG_CONFIG_PATH:-/usr/lib/aarch64-linux-gnu/pkgconfig} \
	cargo zigbuild --release --target aarch64-unknown-linux-gnu
	cp target/aarch64-unknown-linux-gnu/release/$(BIN_NAME) $(DIST_DIR)/$(BIN_NAME)-linux-arm64

darwin-amd64: | $(DIST_DIR)
	cargo build --release --target x86_64-apple-darwin
	cp target/x86_64-apple-darwin/release/$(BIN_NAME) $(DIST_DIR)/$(BIN_NAME)-darwin-amd64

darwin-arm64: | $(DIST_DIR)
	cargo build --release --target aarch64-apple-darwin
	cp target/aarch64-apple-darwin/release/$(BIN_NAME) $(DIST_DIR)/$(BIN_NAME)-darwin-arm64

windows-amd64: | $(DIST_DIR)
	cargo build --release --target x86_64-pc-windows-gnu
	cp target/x86_64-pc-windows-gnu/release/$(BIN_NAME).exe $(DIST_DIR)/$(BIN_NAME)-windows-amd64.exe

checksums: | $(DIST_DIR)
	cd $(DIST_DIR) && rm -f SHA256SUMS && sha256sum $(BIN_NAME)-* > SHA256SUMS

# Builds all targets supported on the current host toolchain.
release: | $(DIST_DIR)
ifeq ($(shell uname -s),Darwin)
	$(MAKE) darwin-amd64 darwin-arm64
else
	$(MAKE) linux-amd64 windows-amd64
	@if [ -d /usr/lib/aarch64-linux-gnu/pkgconfig ]; then $(MAKE) linux-arm64; fi
endif
	$(MAKE) checksums

release-all: linux-amd64 linux-arm64 darwin-amd64 darwin-arm64 windows-amd64 checksums

test:
	cargo test --release

clean:
	rm -rf $(DIST_DIR)
