# Architecture of beonux-i18n

The texts of a program stay beside its code, where a test of that program fails when one has no French. This repository holds what the programs share.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    TEXTS["<b>Texts of a program</b><br/>fr.txt or fr.json"]:::ingress
    WORDS["<b>Word list</b><br/>terms/fr.txt"]:::storage
    CHECK["<b>Check</b><br/>style.rs and terms.rs"]:::security
    EXCEPT["<b>Exceptions</b><br/>of that program"]:::ingress
    CI["<b>CI of the program</b><br/>fails when something is to repair"]:::control
    TEXTS --> CHECK
    WORDS --> CHECK
    CHECK --> EXCEPT
    EXCEPT --> CI
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How a text is checked - the rules and the word list look at each
text, the exceptions of the program take out what is meant, and its CI fails
when anything is left.

**Legend:** blue is what the program brings, grey is what is shared, green is
the check, amber is what runs it. A solid line shows the order.

**Terms & units:** CI: continuous integration, the checks GitHub runs. JSON: a
text format for data.

| Part | What it does |
| :--- | :--- |
| `src/catalog.rs`, `src/json.rs` | Read both kinds of files and say where one is broken |
| `src/style.rs`, `src/space.rs` | The rules of French typography |
| `src/terms.rs` | The word list |
| `src/exceptions.rs` | What a program lets pass, and what it no longer needs to |
| `src/cities.rs` | French names of cities for time zones |
| `src/cli.rs`, `src/main.rs` | The command |

## What is proved

| Theorem | What it says | Checked by |
| :--- | :--- | :--- |
| `passes_iff` | The rule for spaces passes exactly when every mark that asks for one has a right letter before it | Lean, on a model |
| `same_places_iff` | Two texts pass exactly when each place to fill in appears as often in both | Lean, on a model |
| `stays_iff`, `of_use_iff` | An exception takes out what it names and nothing else, and is told when it names nothing | Lean, on a model |
| `tells` | `may_precede` answers yes for five letters and for no other `u32`, and always ends | Anneal, on the compiled Rust |

A model is written by hand after the code. The tests hold both together, a proof does not.
