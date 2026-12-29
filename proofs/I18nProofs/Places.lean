/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  The rule `placeholder` of src/style.rs: both lists of places are sorted and
  then compared.
-/

namespace I18n

/-- Two texts pass exactly when the French has each place as often as the
English, in any order. `sort` is any function that sorts: it keeps the elements
and gives the same list for the same elements. -/
theorem same_places_iff {α : Type} [DecidableEq α] (sort : List α → List α)
    (keeps : ∀ l, (sort l).Perm l) (settles : ∀ a b, a.Perm b → sort a = sort b)
    (english french : List α) :
    sort english = sort french ↔ ∀ place, english.count place = french.count place := by
  rw [← List.perm_iff_count]
  constructor
  · intro same
    exact (keeps english).symm.trans (same ▸ keeps french)
  · exact settles english french

end I18n
