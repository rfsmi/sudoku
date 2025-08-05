from dataclasses import dataclass
from functools import cache
from itertools import product
from pathlib import Path
import re
import time


@cache
def neighbours(p: tuple[int, int]) -> list[tuple[int, int]]:
    row = [(p[0], x) for x in range(9)]
    col = [(y, p[1]) for y in range(9)]
    unit = product(range(y := p[0] // 3 * 3, y + 3),
                   range(x := p[1] // 3 * 3, x + 3))
    return list({*row, *col, *unit} - {p})


@dataclass
class State:
    opts: list[list[int]]
    total_opts: int
    fixed: int

    @classmethod
    def default(cls) -> "State":
        return cls(
            opts=[[2 ** 10 - 2 for _ in range(9)] for _ in range(9)],
            total_opts=9**3,
            fixed=0,
        )

    @classmethod
    def from_string(cls, string: str) -> "State":
        state = cls.default()
        for i, c in enumerate(re.sub(r"[^0-9.]", "", string)):
            if c != ".":
                state = state.set((i // 9, i % 9), int(c))
                assert state, "Inconsistent problem string"
        return state

    def clone(self) -> "State":
        return State(
            opts=[[*row] for row in self.opts],
            total_opts=self.total_opts,
            fixed=self.fixed,
        )

    def disallow(self, p: tuple[int, int], n: int) -> "None | State":
        state = self.clone()
        queue = [(p, 2 ** 10 - 1 - 2 ** n)]
        while queue:
            (y, x), n_mask = queue.pop()
            if state.opts[y][x] & n_mask == state.opts[y][x]:
                continue
            state.opts[y][x] &= n_mask
            state.total_opts -= 1
            if state.opts[y][x].bit_count() == 0:
                return None
            if state.opts[y][x].bit_count() != 1:
                continue
            state.fixed += 1
            for p in neighbours((y, x)):
                queue.append((p, 2 ** 10 - 1 - state.opts[y][x]))
        return state

    def set(self, p: tuple[int, int], n: int) -> "None | State":
        y, x = p
        if self.opts[y][x] == 2 ** n:
            return self
        state = self.clone()
        state.fixed += 1
        state.total_opts -= state.opts[y][x].bit_count() - 1
        state.opts[y][x] = 2 ** n
        for p in neighbours(p):
            if not (state := state.disallow(p, n)):
                return None
        return state

    def children(self) -> "dict[tuple[tuple[int, int], int], State]":
        def get_opts(y: int, x: int):
            yx_opts = self.opts[y][x]
            while yx_opts.bit_count() > 0:
                n = yx_opts.bit_length() - 1
                yx_opts &= 2 ** 10 - 1 - (2 ** n)
                yield n
        return {
            ((y, x), n): self.set((y, x), n)
            for (y, x) in product(range(9), range(9))
            if self.opts[y][x].bit_count() > 1
            for n in get_opts(y, x)
        }

    def solution(self) -> "None | State":
        state = self.clone()
        # Do some supposition
        for _ in range(2):
            for (p, n), child in state.children().items():
                if not child and not (state := state.disallow(p, n)):
                    return None
        if state.fixed == 81:
            return state
        children = [child for child in state.children().values() if child]
        children = sorted(children, key=lambda c: c.total_opts)
        for child in children:
            if state := child.solution():
                return state
        return None

    def __str__(self) -> str:
        result = ""
        for y in range(9):
            if y > 0 and y % 3 == 0:
                result += "---+---+---\n"
            for x in range(9):
                if x > 0 and x % 3 == 0:
                    result += "|"
                if self.opts[y][x].bit_count() == 1:
                    result += str(self.opts[y][x].bit_length() - 1)
                else:
                    result += "."
            result += "\n"
        return result


puzzles = list(Path("puzzles.txt").read_text().splitlines())
# puzzles = list(Path("easy.txt").read_text().splitlines())
for i, line in enumerate(puzzles):
    init = State.from_string(line)
    start = time.time()
    solution = init.solution()
    duration = time.time() - start
    print(f"{i:<2}: {duration:.3} secs")
    print(solution)
