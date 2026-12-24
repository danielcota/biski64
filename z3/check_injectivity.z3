; SMT-LIB script to check the injectivity (bijectivity) of biski64's
; state transition function.
;
; The script sets up two distinct initial states, 'a' and 'b',
; for the variables mix, loopMix, and fast_loop.
; It applies one step of the state transition function to both,
; and asserts that the resulting next internal states are identical.
;
; - If the solver returns 'unsat', no collision exists: the state
;   transition is injective (and, on a finite state space, bijective).
; - If the solver returns 'sat', (get-model) shows a colliding pair.

(set-logic QF_BV)

(define-sort Bv64 () (_ BitVec 64))

; Golden-ratio Weyl constant: floor(2^64 / phi)
(define-const weyl_inc Bv64 #x9e3779b97f4a7c15)

; --- Initial state variables for two instances 'a' and 'b' ---
(declare-const mix_a_curr Bv64)
(declare-const loopMix_a_curr Bv64)
(declare-const fast_loop_a_curr Bv64)

(declare-const mix_b_curr Bv64)
(declare-const loopMix_b_curr Bv64)
(declare-const fast_loop_b_curr Bv64)

; --- Assert initial states 'a' and 'b' are distinct ---
(assert (or (distinct mix_a_curr mix_b_curr)
            (distinct loopMix_a_curr loopMix_b_curr)
            (distinct fast_loop_a_curr fast_loop_b_curr)))

; --- State transition for instance 'a' ---
(define-const loopMix_a_next Bv64 (bvxor fast_loop_a_curr mix_a_curr))
(define-const mix_a_next Bv64 (bvadd ((_ rotate_left 53) mix_a_curr)
                                     ((_ rotate_left 22) loopMix_a_curr)))
(define-const fast_loop_a_next Bv64 (bvadd fast_loop_a_curr weyl_inc))

; --- State transition for instance 'b' ---
(define-const loopMix_b_next Bv64 (bvxor fast_loop_b_curr mix_b_curr))
(define-const mix_b_next Bv64 (bvadd ((_ rotate_left 53) mix_b_curr)
                                     ((_ rotate_left 22) loopMix_b_curr)))
(define-const fast_loop_b_next Bv64 (bvadd fast_loop_b_curr weyl_inc))

; --- Assert next states collide ---
(assert (and (= loopMix_a_next loopMix_b_next)
             (= mix_a_next mix_b_next)
             (= fast_loop_a_next fast_loop_b_next)))

(check-sat)
(get-model)
