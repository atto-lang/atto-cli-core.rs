# Verification boundary

The dispatch test exhausts the 2 × 3 × 2 decision domain and the fallback test covers representative error kinds. The exit test enumerates integers from -1024 through 1024 plus extreme endpoints. These are finite host reference checks, not a proof of subprocess behavior, installer integrity, or all operating systems. Future proof work must refine the actual integrated launcher and preserve exact-head execution evidence.

## Check verdict algebra

The three-element carrier is Accepted < Rejected < NoVerdict. Combination equals maximum on this order; exhaustive tests cover all 9 ordered pairs and 27 ordered triples, proving commutativity and associativity for this finite operation, as well as identity, idempotence and absorption. Therefore a nonempty finite batch is independent of grouping and ordering, and any NoVerdict dominates. Empty input is explicitly rejected by the adapter. Classification tests sample signed codes, including extreme endpoints, and missing status; the match partitions all codes into 0, 1, other, and absent. These are host contract properties, not proof of compiler correctness.

## SMT reference qualification

Run `z3 -smt2 formal/check-verdict-v1.smt2 | diff - formal/check-verdict-v1.expected` with a trusted Z3 installation. Eleven violation queries must be UNSAT, four reachability controls SAT. The classification model quantifies over every signed i32 status, presence bit and error bit; the finite join algebra covers grouping, ordering, identity, idempotence and failure dominance. Empty batches remain covered by the Rust adapter test. A reference proof is not proof of actual compiler diagnostic integrity or integrated process behavior. Each compiler must separately qualify real acceptance, rejection and absent/abnormal verdict inputs; the shared core is not yet a launcher dependency.

Local reference run: 11 UNSAT, 4 SAT; changing zero-exit error handling to unconditional acceptance or changing maximum to minimum each produced a SAT violation. Rust tests and candidate CI not executed locally.

The exact-head Rust core workflow now runs the solver and both negative mutation controls using `bash formal/qualify-check-verdict.sh`. The solver must exit normally, all 15 baseline results must match, and each mutation must produce at least one SAT violation in the first 11 queries. Solver errors do not count as counterexamples. The model was independently rerun locally using libz3, confirming 11 UNSAT, 4 SAT and both mutations detected. The checked-in shell harness and Rust candidate require hosted CI.
