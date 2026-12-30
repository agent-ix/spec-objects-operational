# =============================================================================
# spec-objects-operational
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus.
# Node is used only to run the emitter.
# =============================================================================

CARGO ?= cargo

# The Quire CLI the tests run: the quire-cli commit on main whose engine has the
# checks this manifest declares. No published quire-cli carries them.
QUIRE_CLI_REV := f5f9b50f3e0f814db4739767ada9a7c6d00311c6

.PHONY: help
help:
	@echo "make install        - npm ci: the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_objects_operational/schemas/ from typespec/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - build the pinned Quire CLI into target/quire-cli/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make test-governance - recovery tests against the governance module in MODULES_DIR"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install
install:
	npm ci --no-audit --no-fund

.PHONY: schemas
schemas:
	node scripts/generate-schemas.mjs

.PHONY: schemas-check
schemas-check:
	node scripts/generate-schemas.mjs --check

.PHONY: modules
modules:
	$(CARGO) install --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) \
		--root target/quire-cli --locked quire-cli

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: test-governance
test-governance:
	@test -d "$(MODULES_DIR)/spec-objects-governance" || { echo "set MODULES_DIR to a directory holding a spec-objects-governance later than 0.4.0 and the modules it depends on"; exit 1; }
	MODULES_DIR="$(MODULES_DIR)" $(CARGO) test --locked --test recovery -- --include-ignored --test-threads=4

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

.PHONY: ci
ci: install modules lint test

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules target
