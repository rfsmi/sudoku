from dataclasses import dataclass
from functools import cache
from itertools import product
from pathlib import Path
import re
import time


def bits(num: int) -> list[int]:
    idxs = []
    while num.bit_count() > 0:
        idxs.append(n := num.bit_length() - 1)
        num &= 2 ** 10 - 1 - (2 ** n)
    return idxs


@cache
def row(y: int, x: int) -> list[tuple[int, int]]:
    return list({(y, x) for x in range(9)} - {(y, x)})


@cache
def col(y: int, x: int) -> list[tuple[int, int]]:
    return list({(y, x) for y in range(9)} - {(y, x)})


@cache
def box(y: int, x: int) -> list[tuple[int, int]]:
    return list({*product(range(y1 := y // 3 * 3, y1 + 3),
                          range(x1 := x // 3 * 3, x1 + 3))} - {(y, x)})


@cache
def neighbours(y: int, x: int) -> list[tuple[int, int]]:
    return list({*row(y, x), *col(y, x), *box(y, x)})


@dataclass
class State:
    opts: list[list[int]]
    row_opt_counts: list[list[int]]
    col_opt_counts: list[list[int]]
    box_opt_counts: list[list[list[int]]]
    total_opts: int

    def clone(self) -> "State":
        return State(
            opts=[[*row] for row in self.opts],
            row_opt_counts=[[*row] for row in self.row_opt_counts],
            col_opt_counts=[[*col] for col in self.col_opt_counts],
            box_opt_counts=[[[*col] for col in row]
                            for row in self.box_opt_counts],
            total_opts=self.total_opts,
        )

    @classmethod
    def default(cls) -> "State":
        return cls(
            opts=[[2 ** 10 - 2 for _ in range(9)] for _ in range(9)],
            row_opt_counts=[[9] * 10 for _ in range(9)],
            col_opt_counts=[[9] * 10 for _ in range(9)],
            box_opt_counts=[[[9] * 10 for _ in range(3)] for _ in range(3)],
            total_opts=9**3,
        )

    @classmethod
    def from_string(cls, string: str) -> "State":
        state = cls.default()
        for i, c in enumerate(re.sub(r"[^0-9.]", "", string)):
            if c != ".":
                p, n = (i // 9, i % 9), int(c)
                assert state.set(p, n), "Inconsistent problem string"
        return state

    def disallow(self, p: tuple[int, int], n: int) -> bool:
        stack = [(p, n)]
        while stack:
            (y, x), n = stack.pop()
            # If n is already disallowed, then nothing to do.
            if self.opts[y][x] & 2 ** n == 0:
                continue
            # Remove n as an option from this cell.
            self.opts[y][x] &= 2 ** 10 - 1 - 2 ** n
            self.total_opts -= 1
            if self.opts[y][x].bit_count() == 0:
                return False
            if self.opts[y][x].bit_count() == 1:
                n1 = self.opts[y][x].bit_length() - 1
                stack.extend((p, n1)for p in neighbours(y, x))
            # And reduce its count in the cell's row, col, and box.
            for opt_counts, group in [
                (self.col_opt_counts[x], col),
                (self.row_opt_counts[y], row),
                (self.box_opt_counts[y//3][x//3], box),
            ]:
                opt_counts[n] -= 1
                if opt_counts[n] > 1:
                    continue
                if opt_counts[n] < 1:
                    return False
                for y1, x1 in group(y, x):
                    if self.opts[y1][x1] & 2 ** n:
                        break
                stack.extend((p, n) for p in neighbours(y1, x1))
        return True

    def set(self, p: tuple[int, int], n: int) -> bool:
        y, x = p
        return self.opts[y][x] == 2 ** n or all(
            # Disallow all the other options in this cell.
            self.disallow((y, x), n1) for n1 in bits(self.opts[y][x])
            if n1 != n
        )

    def children(self) -> "dict[tuple[tuple[int, int], int], None | State]":
        return {
            ((y, x), n): child if (child := self.clone()).set((y, x), n) else None
            for (y, x) in product(range(9), range(9))
            if self.opts[y][x].bit_count() > 1
            for n in bits(self.opts[y][x])
        }

    def solution(self) -> "None | State":
        for _ in range(3):
            for (p, n), child in self.children().items():
                if not child and not self.disallow(p, n):
                    return None
        if self.total_opts == 81:
            return self
        children = [child for child in self.children().values() if child]
        children = sorted(children, key=lambda c: c.total_opts)
        for child in children:
            if state := child.solution():
                return state
        return None

    def check(self) -> bool:
        return all(
            self.opts[y][x] != self.opts[y1][x1]
            and self.opts[y][x].bit_count() == 1
            for y, x in product(range(9), range(9))
            for y1, x1 in neighbours(y, x)
        )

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
    assert solution.check()
    print(f"{i:<2}: {duration:.3} secs")
