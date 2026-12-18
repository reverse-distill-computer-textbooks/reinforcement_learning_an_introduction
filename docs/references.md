# Sources and edition

- Sutton and Barto, *Reinforcement Learning: An Introduction*, MIT Press, 1998, hardcover ISBN 9780262193986. [Publisher record](https://mitpress.mit.edu/9780262193986/reinforcement-learning/).
- [Archived author HTML](https://www.cems.uwe.ac.uk/~apipe/Int%20and%20Adapt%20Sys/Revision%20material%20CD%20image/www-anw.cs.umass.edu/the-book.html), preserved at UWE. Cross-check: [1998 print front matter transcription](https://dokumen.pub/reinforcement-learning-an-introduction-1st-edition-9780262193986-0-262-19398-1.html), contents pp. vii–xi. The HTML lists four numbered subtopics within §8.3 that the print TOC groups under §8.3; the guide includes them as nested notes. The print title expands Chapter 10 to specify dimensions of reinforcement learning and expands §10.2, both abbreviated online.
- This guide does not follow the expanded 2018 second edition. Chapter and section IDs are navigation aids; all explanations, worked examples, diagrams and code are original companion material.

## Notation convention

$S_t,A_t$ are the state and action before a transition; $R_{t+1},S_{t+1}$ are its reward and successor. $G_t$ is return, $V$ values states and $Q$ values state-action pairs. $\gamma$ discounts future rewards, $\alpha$ is an update step size and $\lambda$ sets the eligibility-trace mixture. At termination there is no successor continuation.
