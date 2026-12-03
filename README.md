# FRÉQUENCE

[Français](README.fr.md) · [Technical casebook](docs/casebook.md) · [Reproduction checks](https://github.com/RaiserEdge22/frequence/actions)

![Keep the function, change the system. Identify, reconfigure, then withdraw and test while service remains available.](docs/figures/guarded-change.svg)

**Can a system change how it works without interrupting what it already does?** FRÉQUENCE is an independent research-engineering project on dependable reconfiguration. A change does not count just because the destination looks right: test the old service during the transition, remove the tool that made the change, then see what the successor can still do.

This repository is a selected work sample, not the complete research archive. It shows how to turn that question into a model, a working implementation, and a test designed to break the claim.

## What to look at

| Exhibit | What the replay shows |
| --- | --- |
| **Identify before acting** · [Rust](src/lib.rs) | Two dissipative models give the same reading at a fixed port. Switching a passive coupling separates them by **0.055782540** in normalized units. A better experiment, not a better fit, reveals the difference. |
| **Withdraw without dropping the load** · [Rust](src/lib.rs) | An axial withdrawal fails when the new support loses stiffness. A lateral path with a bounded stopping overrun has an exact inward guard margin of **+0.518** in the stated mechanical model. |
| **Remember progress after losing the donor** · [Python](experiments/clock.py) | A moving boundary carries an internal record of completed transfers. The exhibit checks small erasure cases and computes **451/501** exact heralded recovery in a larger model with one located counter bit lost and the entire donor rail discarded. |

For systems and research-engineering roles, the best entry point is the [casebook](docs/casebook.md): what each number means, which failure the test catches, and which claim would require hardware.

## Run it

```sh
cargo run --quiet --locked --offline -- demo
python -B -m experiments.clock
cargo test --locked --offline
python -B -m unittest discover -s experiments -v
```

Requires Rust/Cargo and Python 3.10+; the exhibits use only standard libraries. No account, API key, external data, or connected hardware is required.

## Scope

The public exhibits are finite models, mathematical witnesses, and numerical checks, not a demonstrated self-repairing device. The long-term question is whether a system can build and replace the tools that change it without losing service or the ability to qualify its own replacements. The next physical milestone is a single guarded handoff under load, with an induced failure during withdrawal and measurements on both sides of the link.
