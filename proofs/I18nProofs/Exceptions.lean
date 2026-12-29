/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  src/exceptions.rs: an exception takes out what it names and nothing else, and
  one that takes out nothing is told.
-/

namespace I18n

/-- One exception: what stays, and whether it was of use. -/
def apply {α : Type} (names : α → Bool) (found : List α) : List α × Bool :=
  let left := found.filter fun one => !names one
  (left, left.length != found.length)

/-- What stays is what the exception does not name. -/
theorem stays_iff {α : Type} (names : α → Bool) (found : List α) (one : α) :
    one ∈ (apply names found).1 ↔ one ∈ found ∧ names one = false := by
  simp [apply]

/-- An exception was of use exactly when it names something that was found. -/
theorem of_use_iff {α : Type} (names : α → Bool) (found : List α) :
    (apply names found).2 = true ↔ ∃ one ∈ found, names one = true := by
  simp [apply, List.length_filter_eq_length_iff]

end I18n
