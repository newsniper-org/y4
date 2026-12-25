(* SPDX-License-Identifier: Apache-2.0 *)
(* SPDX-FileCopyrightText: 2026 Y4 contributors *)

(** Use Rocq's inductive [runs] relation to compose seL4 call traces
    beyond the single-step contracts in Verus. One boot-time frame,
    with no aliases outside the bootstrap path.
    Model the seL4 wrapper calls in kernel/src/main.rs after Retype succeeds.
    The syscall results are inputs. This does not verify the FFI or the MMU. *)
From Ltac2 Require Import Ltac2.
Set Default Proof Mode "Ltac2".

(** Linearize entry attempts at the locked bit-test-and-set before the
    first stack access. Count admissions, including after an earlier
    caller failed. BootInfo is a snapshot, so there is no reset step. *)
Inductive admissions : bool -> nat -> Prop :=
| initial : admissions false 0
| claim : forall n, admissions false n -> admissions true (S n)
| reject : forall n, admissions true n -> admissions true n.

Theorem exclusive_boot (claimed : bool) (n : nat) :
  admissions claimed n -> n = (if claimed then 1 else 0).
Proof.
  intro h. induction h; simpl in *.
  - reflexivity.
  - now f_equal.
  - assumption.
Qed.

Inductive slot := Empty | Frame | Mapped.
Inductive action := Map (ok : bool) | CheckWord | Unmap (ok : bool) | Delete (ok : bool).

(** A missing transition means the caller violated the protocol.
    Deleting the sole frame cap also finalises a remaining mapping. *)
Inductive step : slot -> action -> slot -> Prop :=
| map_frame : forall ok : bool, step Frame (Map ok) (if ok then Mapped else Frame)
| check_word : step Mapped CheckWord Mapped
| unmap_frame : forall ok : bool, step Mapped (Unmap ok) (if ok then Frame else Mapped)
| delete_frame : forall s (ok : bool), s <> Empty ->
    step s (Delete ok) (if ok then Empty else s).

Inductive runs : slot -> list action -> slot -> Prop :=
| done : forall s, runs s nil s
| next : forall s a t rest u, step s a t -> runs t rest u -> runs s (a :: rest) u.

Definition probe (mapped unmapped deleted : bool) : list action :=
  if mapped then Map true :: CheckWord :: Unmap unmapped :: Delete deleted :: nil
  else Map false :: Delete deleted :: nil.

(** A failed readback follows the same cleanup path as a matching one.
    The probe only touches mapped memory and frees its slot iff Delete succeeds. *)
Theorem probe_cleanup (mapped unmapped deleted : bool) :
  exists final, runs Frame (probe mapped unmapped deleted) final /\
                (final = Empty <-> deleted = true).
Proof.
  destruct mapped; destruct unmapped; destruct deleted; simpl; eexists; split.
  all: try (repeat (eapply next > [ constructor; try discriminate | simpl ]); apply done).
  all: simpl; split; intros; first [ reflexivity | discriminate ].
Qed.
