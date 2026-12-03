# Technical casebook

[Back to the project](../README.md) · [Présentation en français](../README.fr.md)

**Design rule:** define the service, identify the intervention, and name the failure that would invalidate the result. A successful final reading is not a certificate for the path that led to it.

## 1. Diagnose a hidden difference with a better experiment

| | Fixed port | Switched bridge |
| --- | ---: | ---: |
| Lower orientation | 0.135335283 | 0.167347620 |
| Upper orientation | 0.135335283 | 0.223130160 |

The normalized release model is `D dx/dt = -x`. The two candidates are a triangular matrix and its transpose, with the same diagonal. They both start at `(1,0)` and the readout is the first coordinate, after two unit intervals. The switched experiment adds a passive bridge to `D` during the second interval, with no reset. Its predicted gap is `exp(-1.5)/4`; the Rust integrator checks it separately against an analytic solution.

**What can fail:** if the bridge may not be switched, these fixed readouts cannot identify the orientation. More precision does not distinguish identical predictions. This is a result for the specified instrument, not for every possible sensor.

**Replay:** `cargo run --quiet --locked --offline -- duel`. See [the implementation](../src/lib.rs).

## 2. Maintain a load during a failed handoff

Let `d` be the normalized load displacement, `v` its velocity, and `g` the parent's contact gap. The safety envelope includes `d <= 1` and `v <= 3(1-d)`. On the sloping face, the worst inward margin is

```text
min(K_min, 9) * (1 - g_max) - F_max
```

under the assumptions of the damped model, including an intact parent and no disengagement impulse. We explicitly allow the new support to lose all stiffness **before** the irreversible detach step. An axial route reaches a gap where the parent alone cannot hold the load. A lateral route limits the gap even after the bounded stopping overrun. The Rust check uses integer millionths for both margins, not sampled integration.

**What can fail:** a larger stopping distance, a weaker parent, an impulse, or loss of the successor **after** the detach step is outside this certificate. A physical implementation needs both an independent latch and a measured load path.

**Replay:** `cargo run --quiet --locked --offline -- guard`. The source experiment was the November 27, 2026 interrupted-withdrawal study.

## 3. Record completion in the part being transformed

The counter writes by moving the boundary of an occupied interval on a ring. Neutral symbols in a fixed charge sector record how far the write proceeded, so the travelling charge donor is not the only copy of that information. Two histories can have the same current charge despite needing different recovery, so a phase stored only at a single site is fragile. A small parity word supplies a second distinction when that site is missing.

For logical span `R` and a batch of `L` scheduled transfers, this representation needs `min(R,L)+1` status labels. A cyclic phase is sufficient: the current charge eliminates collisions with phases from far enough back. The public verifier exhausts **432** translated histories on a small ring and checks that removing any one whole block still leaves distinct histories. **That is a separability check**, not a claim about the recovery rate for losing a whole block. The constructive rate `1 - R/(3m)`, for `m` triplets, refers to **one located physical bit** in addition to the loss of the complete donor rail. It follows by balancing the weights of the two lost-bit outcomes over the logical inputs; the code checks those weights on explicit small histories.

For 334 triplets, a logical span of 100 and a planned batch of 106 transfers, the finite model gives `451/501 ≈ 90.0200%` exact heralded recovery. A rejected trial is counted as a failure, not an approximate success. The result assumes an identified batch and a coherent joint decoder; it does not compile that decoder into native gates or validate hardware.

**Replay:** `python -B -m experiments.clock`. See [the independent checks](../experiments/test_clock.py).

## One finding not reproduced by this repository

In the November 18 loaded-memory simulation, the initial model's end-of-recharge observation looked correct in **99.93%** of trials, while requiring the whole write–hold–rewrite path reduced success to **23.25%**. Those historical values were floating-point finite-model results, not physical measurements. The original simulation, traces and archives are deliberately not included here. Its lesson is reflected in the public mechanical exhibit: a quick endpoint check should not be allowed to stand in for continuity of service.

## What would change the verdict

Start with one force-limited link, instrument both ends and preregister the load threshold and the induced failure. Check service during the interruption, record flow of work and stored energy, and retest after removing the old tool. A later experiment must also show that the successor can qualify a replacement without using its predecessor's test rig. The public models specify questions for those experiments, not results from them.

### Context

[Willems on dissipative dynamical systems](https://doi.org/10.1007/BF00276493) gives the framework for distinguishing stored work and dissipation. [Knill and Laflamme on exact quantum error correction](https://arxiv.org/abs/quant-ph/9604034) gives the context for checking whether lost information prevents coherent recovery. The fixtures here are local constructions, not claims of priority over those literatures.
