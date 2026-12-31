# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation below /usr: the files that belong there, and that the program runs. `--gone` checks that none is left."""

import subprocess
import sys
from pathlib import Path

stage = Path(sys.argv[1])
WANTED = {
    "usr/bin/beonux-i18n",
    "usr/share/bash-completion/completions/beonux-i18n",
    "usr/share/fish/vendor_completions.d/beonux-i18n.fish",
    "usr/share/licenses/beonux-i18n/Apache-2.0.txt",
    "usr/share/licenses/beonux-i18n/MIT.txt",
    "usr/share/licenses/beonux-i18n/Unicode-3.0.txt",
    "usr/share/man/man1/beonux-i18n.1",
    "usr/share/zsh/site-functions/_beonux-i18n",
}
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
if not wanted:
    print("installation: nothing is left of it")
    raise SystemExit
program = stage / "usr/bin/beonux-i18n"
said = subprocess.run([program, "city", "Europe/London"], capture_output=True, text=True, check=True).stdout
if said != "Londres\n":
    raise SystemExit(f"the installed program calls London {said!r}")
print(f"installation: {len(found)} files, and the program knows its cities")
