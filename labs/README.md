# One transition, two TD targets

Run from the repository root:

```sh
python3 labs/td_targets.py
rustc --edition=2021 -D warnings labs/td_targets.rs -o /tmp/td_targets
/tmp/td_targets
```

A delivery robot pays one unit of energy to enter an intersection. There are three possible next moves with estimated returns 6, −2, and 2. Its exploratory policy actually chooses the second move. With discount 1/2, SARSA backs up −1 + (−2)/2 = −2, while Q-learning backs up −1 + 6/2 = 2. If the transition instead terminates the episode, both targets are −1. A time-limit truncation is not necessarily an environment terminal.

The lab holds the reward and successor estimates fixed. It isolates the targets; it neither selects actions nor trains a full policy. To get the one-step tabular update, move the previous estimate a fraction α of the way to the target; the TD error is the target minus the previous estimate. Sampled SARSA uses the next action actually chosen by the behavior policy. Q-learning uses a greedy target even if the behavior explores. The larger target here is not evidence of a better learned policy.

The test sweeps 7⁴ × 3 × 2 = 14,406 combinations. The oracle doubles each target to check integer sums, then checks the greedy target is one of the candidate values and no smaller than any of them. It separately checks that true termination needs no successor estimates.
