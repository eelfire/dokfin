.PHONY: build test fmt lint web-install web-build serve serve-api dev dash clean

build:
	cargo build

test:
	cargo test

fmt:
	cargo fmt

lint:
	cargo clippy

web-install:
	cd web && bun install

web-build: web-install
	cd web && bun run build

# Build the frontend, then serve API + static site from one binary on :5000.
serve: build web-build
	cargo run -- serve --static-dir web/dist

# Backend only, for use alongside `make dev` (which proxies /api to :5000).
serve-api: build
	cargo run -- serve

# Frontend dev server with hot reload. Run `make serve-api` in another terminal first.
dev: web-install
	cd web && bun run dev

dash:
	cd dash && uv run main.py

demo-db:
	cargo run -- config seed-demo --force

clean:
	cargo clean
	rm -rf web/dist web/node_modules
