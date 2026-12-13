# Graph search lab: when to reopen A* states

A* prioritizes the cheapest known path to a state plus a lower bound on the remaining cost. An admissible estimate does not necessarily satisfy the triangle inequality on each edge. If an improved path reaches a state that has already been expanded, place it back on the queue. Discard stale queue entries by checking the recorded path cost.

[Python](graph_search.py) · [Rust](graph_search.rs)

```sh
python3 examples/graph_search.py
rustc --edition=2021 examples/graph_search.rs -o /tmp/graph-search
/tmp/graph-search
rustc --edition=2021 --test examples/graph_search.rs -o /tmp/graph-search-test
/tmp/graph-search-test
```

```text
checked 65536 start/goal fixtures
cost 7; expanded [0, 1, 2, 1]
```

The demo starts at 0 and ends at 3. State 1 is first expanded at cost 4. State 2 then offers a route to 1 of total cost 3, so 1 is expanded again. The heuristic for 2 is 5, which is its true remaining cost, but 5 exceeds the cost of edge 2→1 plus the heuristic 0 at state 1. Blocking the reopening would preserve the cost-8 result instead of finding cost 7.

The test enumerates every subset of 12 directed non-loop edges on four states; each present edge has a fixed positive weight. An independent Floyd–Warshall oracle supplies shortest path costs. For the fixture only, selected heuristic values are half the oracle distance rounded down: this deliberately makes the lower bound valid without assuming it is consistent. The search itself only receives a graph and the heuristic vector. All ordered start/goal pairs include unreachable and start-equals-goal cases.
