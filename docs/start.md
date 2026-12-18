# Start here

Original companion to Richard S. Sutton and Andrew G. Barto’s 1998 first edition of *Reinforcement Learning: An Introduction*. This reader is independent of MIT Press and does not replace the original book.

![A decision is followed by a reward and a new observation](../diagrams/feedback.svg)

## Reading path

Chapters 1–3 build from feedback to state, return, and the decision process. Chapters 4–6 compare planning, complete-episode estimates, and temporal differences. Chapters 7–11 bring those ideas together through traces, representations, planning with learned models, and applications. Start with [the learning loop](01.md) or go directly to [temporal differences](06.md).

## TD target lab

Trace a bootstrapping fork: the behavior picks an action worth −2 and a different action is worth 6. With reward −1 and discount ½, Sarsa targets −2 while Q-learning targets 2. A terminal transition masks both continuation terms. This lab compares targets and scalar updates; it is not a convergence benchmark.

- [Python implementation](../labs/td_targets.py)
- [Rust implementation](../labs/td_targets.rs)

Run from the repository root; see the [lab instructions](../labs/README.md) for test mode and the oracle.
