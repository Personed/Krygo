"""Benchmark the multi-module Vértice terminal with the championship test input."""
import hashlib

# Full 0.9.1 transcript. tests/championship.rs also checks the payouts and
# all eight drivers in the standings after each of the 720 rounds.
TRANSCRIPT = "3c2a412423fbff66af929c1f0b7df78d38ace9988494bf89b446587ebdd7d1ec"


def championship():
    seed = 142

    def choose(limit):
        nonlocal seed
        seed = (seed * 48271 + 1) & 0xffffffff
        return (seed >> 8) % limit

    lines = []
    routes = ((0, 6, 4), (1, 7, 6, 2), (3, 0, 5, 4, 1))
    drivers = ["me"] + [f"bot{i}" for i in range(7)]
    for season in range(180):
        cup = season % 3
        lines.append(f"restart {cup} {season // 3 % 12} {choose(100000)}")
        for index, track in enumerate(routes[cup]):
            grid = list(range(8))
            for i in reversed(range(1, 8)):
                j = choose(i + 1)
                grid[i], grid[j] = grid[j], grid[i]
            player = grid.index(0)
            finishers = player + 1 + choose(8 - player)
            order = ",".join(drivers[k] + (":dnf" if i >= finishers else "")
                             for i, k in enumerate(grid))
            lines.append(f"race {cup} event{season}-{index} {track} 91000 {order}")
    return ("\n".join(lines) + "\nend\n").encode()


def digest(text):
    # The process reader handles platform newlines before this check.
    return hashlib.sha256(text.encode("utf-8")).hexdigest()
