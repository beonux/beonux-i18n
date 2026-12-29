# Beonux i18n Agent Instructions

Until the January 1, 2027 launch merge to `origin/main`, keep all release work on `feat/v0.0.1`. Do not increment the release version or merge the launch PR before then.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Verification:** Run `make test`, `make coverage`, `make lean` and `make anneal`, and name what you did not run.
- **Words:** A new word in `terms/fr.txt` needs the owner's yes. Never copy texts of other projects without checking their licence.
- **Scope:** The texts of a program stay beside its code. This repository holds the words, the rules and the check.
- **Dependencies:** None. A new one needs the owner's yes by name.
- **Proofs:** `sorry`, `admit`, `axiom` and `native_decide` stay out. Say "proved" only for what a theorem in `proofs/` states.
