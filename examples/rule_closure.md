# Rule closure lab

Bits 0–3 represent moist soil, sunlight, growth, and a new leaf. Start with the first two facts. Growth follows from both; a new leaf follows from growth. Put the leaf rule first to see why one scan does not suffice. The final mask is 15.

A premise mask encodes conjunction. The update never deletes a fact, so there are at most four strictly growing sweeps before a fixed point. Every model containing the seeds must also contain each added fact. At convergence the result is itself such a model, so it equals the intersection of all models. This does not extend to arbitrary rules with negation or retraction.

The ports compare against an independent enumerator that checks every possible interpretation and intersects the satisfying ones. There are 64 possible individual rules on this universe, including empty premises, and 2,080 unordered pairs with repetition. Each pair is tested on all 16 seed masks.

[Python source](rule_closure.py) · [Rust source](rule_closure.rs)

```sh
python3 examples/rule_closure.py
rustc --edition=2021 examples/rule_closure.rs -o /tmp/rule-closure
/tmp/rule-closure
rustc --edition=2021 --test examples/rule_closure.rs -o /tmp/rule-closure-test
/tmp/rule-closure-test
```

Both programs print:

```text
checked 33280 rule/fact fixtures
garden closure mask: 15
```
