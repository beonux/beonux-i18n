-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Expected
import Anneal.MirWp
import Anneal.MirSymExec
import Init.Data.BitVec.Bootstrap
import Init.Data.BitVec.Lemmas
import Init.Omega
import Init.SimpLemmas
import Init.Tactics

namespace Proof

open Trusted.MirAst Trusted.MirSemantics
open Anneal.MirWp Anneal.MirTotal Anneal.MirSymExec Spec

/-! ## What the compiled function computes -/

noncomputable def v : SymScalar := .var 0 .i32 false
noncomputable def lit (n : Nat) : SymScalar := .lit ⟨.i32, false, BitVec.ofNat 128 n⟩
noncomputable def is (n : Nat) : SymBool := .cmp .eq v (lit n)
noncomputable def any : SymBool :=
  .bin .bitOr (.bin .bitOr (.bin .bitOr (.bin .bitOr (is 0xA0) (is 0)) (is 0x28)) (is 0x3F)) (is 0x21)

theorem run :
    symRunSteps Captured.body_0 80 (symEntry Captured.body_0 [.scalar v]) = .ret (.bool any) := rfl

/-! ## What that is worth -/

theorem toNat_small {n : Nat} (h : n < 4294967296) : (BitVec.ofNat 128 n).toNat = n := by
  rw [BitVec.toNat_ofNat]; exact Nat.mod_eq_of_lt (Nat.lt_trans h (by decide))

theorem fits {n : Nat} (h : n < 4294967296) : checkVal (number n) (.int .i32 false) = true := by
  have := checkVal_scalar_truncateBits .i32 false (BitVec.ofNat 128 n)
  rw [truncateBits_of_toNat_lt (by rw [toNat_small h]; exact h)] at this
  exact this

theorem decode {n : Nat} (h : n < 4294967296) :
    decodeScalar ⟨.i32, false, BitVec.ofNat 128 n⟩ = Int.ofNat n := by
  rw [decodeScalar_unsigned_of_lt (by rw [toNat_small h]; exact h), toNat_small h]

noncomputable def envOf (n : Nat) : SymEnv := fun _ => number n

theorem v_eval {n : Nat} (h : n < 4294967296) :
    v.eval (envOf n) = ⟨.i32, false, BitVec.ofNat 128 n⟩ :=
  Val.scalar.inj (symScalar_var_eval (env := envOf n) (id := 0) (w := .i32) (s := false) (fits h))

theorem is_eval {n m : Nat} (h : n < 4294967296) (hm : m < 4294967296)
    (hl : (lit m).eval (envOf n) = ⟨.i32, false, BitVec.ofNat 128 m⟩) :
    (is m).eval (envOf n) = decide (n = m) := by
  rw [is, SymBool.eval, v_eval h, hl, evalBinOpComp_eq, (evalBinOp_cmp_eq _ _ _ _).1,
    decode h, decode hm]
  exact decide_eq_decide.mpr Int.ofNat_inj

theorem or_eval {env : SymEnv} (a b : SymBool) :
    (SymBool.bin .bitOr a b).eval env = (a.eval env || b.eval env) := by
  rw [SymBool.eval, evalBinOpComp_eq]
  cases a.eval env <;> cases b.eval env <;> rfl

/-! ## The claim -/

theorem all : tells Captured.program := by
  refine ⟨0, ⟨_, rfl, by decide⟩, fun n h => ⟨any.eval (envOf n), ?_, ?_⟩⟩
  · have e : [SymVal.scalar v].map (SymVal.eval (envOf n)) = [number n] := by
      dsimp only [List.map, SymVal.eval]
      rw [v_eval h]; rfl
    have ok : ValidEntryArgs Captured.body_0 ([SymVal.scalar v].map (SymVal.eval (envOf n))) := by
      rw [e]
      exact checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits h, rfl⟩
    have r := (symRunSteps_entry_behavior (p := Captured.program) (defId := 0)
      rfl rfl (envOf n) ok run).2.2.1
    rw [e] at r
    exact r
  · rw [any, or_eval, or_eval, or_eval, or_eval, is_eval (m := 0xA0) h (by decide) rfl,
      is_eval (m := 0) h (by decide) rfl, is_eval (m := 0x28) h (by decide) rfl,
      is_eval (m := 0x3F) h (by decide) rfl, is_eval (m := 0x21) h (by decide) rfl]
    simp only [Bool.or_eq_true, decide_eq_true_eq, May, or_assoc]

/-! ## No input at all makes it panic or run for ever -/

theorem safe : BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) := by
  refine symRun_bodyVerified rfl rfl (symRunSteps_ret_symRun run) ?_
  intro xs valid _
  obtain ⟨a, _, rfl, ha, r⟩ := checkArgsMatch_cons_iff.mp valid
  cases checkArgsMatch_nil_iff.mp r
  let env : SymEnv := fun _ => a
  refine ⟨env, ?_⟩
  dsimp only [List.map, SymVal.eval, v]
  rw [symScalar_var_eval (env := env) (id := 0) ha]

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, all⟩
  intro id body found
  match id with
  | 0 =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst body
    exact safe
  | _ + 1 => cases found

end Proof
