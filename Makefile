# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make install   put the program, its manual page and the licences under DESTDIR
# make coverage  every line, function and region is reached by a test
# make bench     how long each public step takes
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      build the fuzz target and run it for a minute (nightly)
# make lean      what is proved about the rules, checked by Lean
# make anneal    what is proved about the compiled Rust, checked by Anneal
# make licences  every file names its licence (reuse)

.PHONY: uninstall check test fmt lint doc deny complexity dependencies names pages coverage bench seeds fuzz lean anneal licences build install verify-install clean
PREFIX ?= /usr/local
DESTDIR ?=

test: check seeds
	@cargo test --locked

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy --all-targets --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked

deny:
	@cargo deny --locked check

complexity:
	@python3 -I scripts/complexity_check.py

names:
	@python3 -I scripts/check_names.py
	@python3 -I scripts/check_unsafe.py

dependencies:
	@python3 -I scripts/dependency_check.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py

coverage:
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	@cargo bench --locked

seeds:
	@bash scripts/check_seeds.sh

fuzz:
	@for target in read; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=60 -max_len=4000 || exit 1; \
	done

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

anneal:
	@cargo anneal verify --request proofs/anneal/space.json

licences:
	@reuse lint --quiet

build:
	@cargo build --release --locked

install: build
	@install -Dm0755 target/release/beonux-i18n "$(DESTDIR)$(PREFIX)/bin/beonux-i18n"
	@install -Dm0644 man/beonux-i18n.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-i18n.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-i18n" \
		LICENSES/MIT.txt LICENSES/Apache-2.0.txt LICENSES/Unicode-3.0.txt
	@install -Dm0644 completions/beonux-i18n.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-i18n"
	@install -Dm0644 completions/beonux-i18n.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-i18n.fish"
	@install -Dm0644 completions/_beonux-i18n "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-i18n"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-i18n" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-i18n" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-i18n.fish" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-i18n.1" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-i18n"
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-i18n/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-i18n/Apache-2.0.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-i18n/Unicode-3.0.txt"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-i18n" 2>/dev/null || true

verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-i18n.1 target/stage/usr/bin/beonux-i18n
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-i18n
	@touch target/stage/usr/share/licenses/beonux-i18n/of-somebody-else
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@rm target/stage/usr/share/licenses/beonux-i18n/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-i18n

clean:
	@cargo clean
