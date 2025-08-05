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

    @classmethod
    def default(cls) -> "State":
        return cls(
            opts=[[2 ** 10 - 2 for _ in range(9)] for _ in range(9)],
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
        return State(opts=[[*row] for row in self.opts])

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

    def set(self, p: tuple[int, int], n: int) -> "None | State":
        state = self.clone()
        state.opts[p[0]][p[1]] = 2 ** n
        queue = [p]
        seen = {}
        while queue:
            y1, x1 = queue.pop()
            seen.setdefault((y1, x1), 0)
            seen[(y1, x1)] += 1
            n_mask = 2 ** 10 - 1 - state.opts[y1][x1]
            for (y, x) in neighbours((y1, x1)):
                if state.opts[y][x] & n_mask == state.opts[y][x]:
                    continue
                state.opts[y][x] &= n_mask
                if state.opts[y][x].bit_count() == 0:
                    return None
                if state.opts[y][x].bit_count() == 1:
                    queue.append((y, x))
        num = len(seen)
        total = sum(seen.values())
        if num > 1:
            print(f"{num=} avg={num/total}")
        return state

    def children(self):
        opts = {
            (y, x): self.opts[y][x].bit_count()
            for (y, x) in product(range(9), range(9))
            if self.opts[y][x].bit_count() > 1
        }
        for (y, x) in sorted(opts, key=opts.__getitem__):
            yx_opts = self.opts[y][x]
            while yx_opts.bit_count() > 0:
                n = yx_opts.bit_length() - 1
                yx_opts &= 2 ** 10 - 1 - (2 ** n)
                if child := self.set((y, x), n):
                    yield child

    def solution(self) -> "None | State":
        if all(opt.bit_count() == 1 for row in self.opts for opt in row):
            return self
        for child in self.children():
            if state := child.solution():
                return state
        return None


puzzles = list(Path("puzzles.txt").read_text().splitlines())
for i, line in enumerate(puzzles):
    init = State.from_string(line)
    print(init)
    start = time.time()
    solution = init.solution()
    duration = time.time() - start
    print(f"{i:<2}: {duration:.3} secs")
    print(solution)
    break
