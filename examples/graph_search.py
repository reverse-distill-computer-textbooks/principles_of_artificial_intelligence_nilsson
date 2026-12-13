"""A* with state reopening on small weighted directed graphs."""
from heapq import heappop, heappush

INF = 1_000_000


def astar(graph, start, goal, h):
    best = [INF] * len(graph)
    best[start] = 0
    queue = [(h[start], 0, start)]
    expanded = []
    while queue:
        _, cost, node = heappop(queue)
        if cost != best[node]:
            continue
        if node == goal:
            return cost, expanded
        expanded.append(node)
        for dest, weight in graph[node]:
            alt = cost + weight
            if alt < best[dest]:
                best[dest] = alt
                heappush(queue, (alt + h[dest], alt, dest))
    return None, expanded


def check():
    edges = [(u, v) for u in range(4) for v in range(4) if u != v]
    count = 0
    for mask in range(1 << len(edges)):
        graph = [[] for _ in range(4)]
        d = [[0 if u == v else INF for v in range(4)] for u in range(4)]
        for i, (u, v) in enumerate(edges):
            if mask >> i & 1:
                w = 1 + i % 5
                graph[u].append((v, w))
                d[u][v] = w
        for k in range(4):
            for u in range(4):
                for v in range(4):
                    d[u][v] = min(d[u][v], d[u][k] + d[k][v])
        for goal in range(4):
            h = [d[u][goal] // 2 if u % 2 and d[u][goal] < INF else 0
                 for u in range(4)]
            for start in range(4):
                target = d[start][goal]
                assert astar(graph, start, goal, h)[0] == (None if target == INF else target)
                count += 1
    return count


def demo():
    g = [[(1, 4), (2, 2)], [(3, 4)], [(1, 1), (3, 12)], []]
    cost, expanded = astar(g, 0, 3, [0, 0, 5, 0])
    assert (cost, expanded) == (7, [0, 1, 2, 1])
    return cost, expanded


if __name__ == "__main__":
    print(f"checked {check()} start/goal fixtures")
    cost, expanded = demo()
    print(f"cost {cost}; expanded {expanded}")
