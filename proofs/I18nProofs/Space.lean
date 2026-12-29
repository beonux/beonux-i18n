/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  The rule `space` of src/style.rs, as a model: one walk through the text finds
  exactly the marks that stand wrong.
-/

namespace I18n

/-- `may_precede` of src/space.rs, letters as numbers, 0 for the start. -/
def mayPrecede (before : Nat) : Bool :=
  before == 0xA0 || before == 0 || before == 0x28 || before == 0x3F || before == 0x21

/-- The next letter, 0 at the end. -/
def next : List Nat → Nat
  | [] => 0
  | sign :: _ => sign

/-- How many marks the walk tells of. `asks` is any rule about which marks ask
for a space, given the letters on both sides. -/
def wrong (asks : Nat → Nat → Nat → Bool) (before : Nat) : List Nat → Nat
  | [] => 0
  | sign :: rest =>
    (if asks before sign (next rest) && !mayPrecede before then 1 else 0) + wrong asks sign rest

/-- The last letter of `text`, or `before` when there is none. -/
def last (before : Nat) : List Nat → Nat
  | [] => before
  | sign :: rest => last sign rest

/-- The check passes exactly when each mark that asks for a space, wherever it
stands, has a letter before it that may precede it. -/
theorem passes_iff (asks : Nat → Nat → Nat → Bool) (text : List Nat) (before : Nat) :
    wrong asks before text = 0 ↔
      ∀ start sign rest, text = start ++ sign :: rest →
        asks (last before start) sign (next rest) = true →
        mayPrecede (last before start) = true := by
  induction text generalizing before with
  | nil => simp [wrong]
  | cons head tail ih =>
    constructor
    · intro none start sign rest parts asked
      simp only [wrong, Nat.add_eq_zero_iff] at none
      cases start with
      | nil =>
        simp only [List.nil_append, List.cons.injEq] at parts
        obtain ⟨rfl, rfl⟩ := parts
        simp only [last] at asked ⊢
        have := none.1
        simpa [asked] using this
      | cons first more =>
        simp only [List.cons_append, List.cons.injEq] at parts
        obtain ⟨rfl, parts⟩ := parts
        exact (ih head).mp none.2 more sign rest parts asked
    · intro each
      simp only [wrong, Nat.add_eq_zero_iff]
      refine ⟨?_, (ih head).mpr fun start sign rest parts asked =>
        each (head :: start) sign rest (by rw [parts]; rfl) asked⟩
      have here := each [] head tail rfl
      simp only [last] at here
      cases asked : asks before head (next tail) <;> simp_all

/-- The space that breaks and the narrow one never pass. -/
theorem other_spaces_fail : mayPrecede 0x20 = false ∧ mayPrecede 0x202F = false := by decide

end I18n
