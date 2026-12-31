# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-i18n
Version:        0.0.1
Release:        1%{?dist}
Summary:        Check the French texts of a program
License:        (MIT OR Apache-2.0) AND Unicode-3.0
URL:            https://github.com/beonux/beonux-i18n
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.85
BuildRequires:  gcc
BuildRequires:  make

%description
The program reads files with English texts and their French, and says where a
text breaks a rule of French typography or uses another word than the rest of
Beonux.

%prep
%setup -q

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make build PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-i18n
%{_datadir}/bash-completion/completions/beonux-i18n
%{_datadir}/fish/vendor_completions.d/beonux-i18n.fish
%{_mandir}/man1/beonux-i18n.1*
%{_datadir}/zsh/site-functions/_beonux-i18n

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
