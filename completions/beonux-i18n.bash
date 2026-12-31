# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
_beonux_i18n() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W 'check compare city --except --version' -- "$word")
}
complete -o default -F _beonux_i18n beonux-i18n
