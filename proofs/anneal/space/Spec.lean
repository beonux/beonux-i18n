-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- A `u32` holding `n`. -/
def number (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩

/-- What may stand before a mark: U+00A0, nothing, an opening bracket, `?`
and `!`. -/
def May (before : Nat) : Prop :=
  before = 0xA0 ∨ before = 0 ∨ before = 0x28 ∨ before = 0x3F ∨ before = 0x21

/-- For every `u32`, `may_precede` answers yes exactly for those five. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::may_precede" id ∧
    ∀ before : Nat, before < 2 ^ 32 →
      ∃ yes : Bool, Returns program id [number before] (.bool yes) ∧ (yes = true ↔ May before)

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
