"""Definite Horn closure over four Boolean facts."""
def close(facts, rules):
    known = facts
    while True:
        before = known
        for need, adds in rules:
            if known & need == need:
                known |= adds
        if before == known:
            return known

def oracle(facts, rules):
    result = 15
    for model in range(16):
        if model & facts == facts and all(
            model & need != need or model & adds == adds for need, adds in rules
        ):
            result &= model
    return result

def check():
    pool = [(b, 1 << i) for b in range(16) for i in range(4)]
    count = 0
    for i, first in enumerate(pool):
        for second in pool[i:]:
            for facts in range(16):
                rules = [first, second]
                assert close(facts, rules) == oracle(facts, rules)
                count += 1
    return count

if __name__ == "__main__":
    print(f"checked {check()} rule/fact fixtures")
    print(f"garden closure mask: {close(3, [(4, 8), (3, 4)])}")
