# Start here

Nilsson uses a small set of ideas across many tasks: encode a state, define the moves or inferences that can change what is known, then decide what to try next. The recurring question is whether the problem calls for finding a path, proving a consequence, or assembling a plan with interacting steps.

![State, rules and control](images/production-system.svg)

## Graph search lab

An admissible heuristic may still make a later path to an expanded state cheaper. Run the [A* reopening experiment](examples/graph_search.md) to see where a permanent closed list would lose the optimum.

[Python graph search](examples/graph_search.py) · [Rust graph search](examples/graph_search.rs)

## Rule closure lab

A set of positive ground rules can be applied until no new facts appear. The [rule closure experiment](examples/rule_closure.md) compares this fixed point with direct logical entailment in a small model.

[Python rule closure](examples/rule_closure.py) · [Rust rule closure](examples/rule_closure.rs)

## Where to start

- [Chapter 2](chapters/02.md) for search and the difference between estimating effort and knowing the cost so far.
- [Chapter 6](chapters/06.md) for choosing between forward derivation and query-directed work.
- [Chapters 7](chapters/07.md) and [8](chapters/08.md) for constructing and repairing plans.
