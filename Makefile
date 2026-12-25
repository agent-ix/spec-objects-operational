# =============================================================================
# spec-objects-operational
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus.
# Node is used only to run the emitter.
# =============================================================================

CARGO ?= cargo

# The Quire CLI the tests run: quire-cli with its engine replaced by the
# quire-rs commit that has the checks this manifest declares (FR-105, FR-107,
# FR-108, FR-109). No published quire-cli carries them. The engine is named by
# an ssh URL because Cargo only patches a source with a different one.
QUIRE_CLI_REV := 95af40576a3233f95c4f56dfe9889ecb8ca9c1ff
QUIRE_RS_REV := dab1c83347a76fd9d09c95ad637f8cde9949d5da
QUIRE_PATCH := patch."https://github.com/agent-ix/quire-rs".quire-rs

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
		--root target/quire-cli \
		--config '$(QUIRE_PATCH).git="ssh://git@github.com/agent-ix/quire-rs.git"' \
		--config '$(QUIRE_PATCH).rev="$(QUIRE_RS_REV)"' quire-cli

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: test-governance
test-governance:
	@test -d "$(MODULES_DIR)/spec-objects-governance" || { echo "set MODULES_DIR to a directory holding spec-objects-governance 0.2.1 or later and the modules it depends on"; exit 1; }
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
