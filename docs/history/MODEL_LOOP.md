# The Engine's early local-model loop

Early in the project the Engine included an orchestration loop that let a local model choose among registered analysis tools. It was built for the first release milestone, measured by the Engine's Golden Suite, and never offered to users. On 2026-12-06 the project owner ruled that the Engine has no interaction with models, so the loop and its supporting code were retired from the Engine.

## What it was

- A tool-selection loop and its prompts, with a runtime guardrails file shipped as package data.
- A local-model client (Ollama) and a structured-output layer that layered defenses: the model server's native schema constraint, Pydantic validation, a prompt-based fallback, and a legacy parser as the last resort.
- Reliability limits per run: step, retry and time caps, and a failure classification used by the loop.
- An Ollama mode of the Engine's `evaluate` command that scored how well a model picked the right tool.

## Where the code is

- The Engine commit it was last present in is tagged `model-loop-snapshot` in the Engine repository. It is commit `f2c38aefd8483ebf1d660270da6504f7e8f36967`.
- A reference copy of the loop-only files and their tests is in the Assistant repository under `reference/ian-loop/`. It is labelled as not part of any build, because it imports Engine modules and would need a tool layer rewritten to call the Engine's HTTP API.

## What carries over

- The model client and the structured-output layer suit narrow model jobs such as the ones in the Assistant's inherited plans.
- The loop itself resembles what the planned multi-step work needs, not the narrow jobs of the first Assistant release.
- The Engine's own deterministic Golden Suite stays in the Engine.
