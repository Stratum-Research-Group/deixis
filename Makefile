.PHONY: build test lint fixtures oracle gates gate-render claims bench lean-gate pins all all-offline clean

build:
	cargo build --release

test:
	cargo test --workspace

lint:
	cargo fmt --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo run -p xtask -- lint

fixtures:
	cargo run -p xtask -- fixtures

oracle:
	python3 tools/oracle/run_all.py

gate-1 gate-2 gate-3 gate-4 gate-5 gate-6 gate-7 gate-8 gate-9:
	cargo run -p xtask -- gate-report $(subst gate-,,$@)

gate-A1 gate-A2 gate-A3 gate-A4 gate-A5 gate-A6 gate-A7 gate-A8:
	cargo run -p xtask -- gate-report $(subst gate-,,$@)

gate-render:
	cargo run -p xtask -- gate-report render

gate-1 gate-3 gate-9: oracle

gates: oracle gate-1 gate-2 gate-3 gate-4 gate-5 gate-6 gate-7 gate-8 gate-9 gate-render lint

claims:
	cargo run -p xtask -- claims

bench:
	cargo run -p xtask -- bench

lean-gate:
	cargo run -p xtask -- gate-report A8b

pins:
	cargo run -p xtask -- pins

all: lint fixtures oracle gates claims bench lean-gate

all-offline: lint fixtures oracle gates claims bench
	@echo "GATE A8b: SKIP (offline)"

clean:
	cargo clean
	rm -rf target/oracle fixtures/generated
