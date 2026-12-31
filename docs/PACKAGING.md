<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Packaging beonux-i18n

For people who make a package for a distribution. Nothing is released yet; the addresses below are those that a release will have. [`pkg/`](../pkg/) has recipes for Arch Linux, Fedora, and Debian and Ubuntu. Before each release, CI builds the package on Debian, Ubuntu, Fedora and Arch Linux, installs it, uses it and takes it away.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `beonux-i18n-VERSION.tar.gz` | The source, as Git has it at the tag. It needs no crates, so there is nothing else to fetch |
| `beonux-i18n-VERSION-x86_64-linux.tar.gz`, `-aarch64-linux.tar.gz` | The built files, laid out as below |
| `beonux-i18n-VERSION.spdx.json`, `beonux-i18n-VERSION.cdx.json` | The list of parts, as SPDX and as CycloneDX |
| `PKGBUILD` | The recipe for Arch, with the checksum of this release |

There is no static program for musl: the built files need the C library of glibc. On Alpine Linux and other systems with musl, build it from the source.

## Check where it comes from

The tag is signed with the owner's key. The keys that count are those of [the owner's account on GitHub](https://github.com/sebastienrousseau.keys).

```sh
git tag -v v0.0.1
sha256sum -c SHA256SUMS
gh attestation verify beonux-i18n-0.0.1.tar.gz --repo beonux/beonux-i18n
```

The last line asks GitHub whether our release workflow built the file.

## Licence

`(MIT OR Apache-2.0) AND Unicode-3.0`. The French names of cities in `zones/fr.txt` come from the Unicode CLDR and are built into the program, so the Unicode licence belongs into the package too. All three texts are in `LICENSES/`.

## What it needs

Rust 1.85 or later, that of Debian Stable, and make. To run it needs the C library only. The oldest Rust goes up only when a release says so in the changelog.

## Build and test without a network

```sh
tar xf beonux-i18n-0.0.1.tar.gz
cd beonux-i18n-0.0.1
CARGO_NET_OFFLINE=true make build
cargo test --frozen
make install PREFIX=/usr DESTDIR=/the/folder/of/your/package
```

## Where the files go

| File below the prefix | What it is |
| :--- | :--- |
| `bin/beonux-i18n` | The program. It opens no file but those that are named |
| `share/man/man1/beonux-i18n.1` | The manual page |
| `share/bash-completion/completions/`, `share/fish/vendor_completions.d/`, `share/zsh/site-functions/` | What each shell offers on Tab |
| `share/licenses/beonux-i18n/` | The licences |

`make verify-install` compares an installation with this list.
