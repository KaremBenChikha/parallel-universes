"""Laws of matter. Joining two materials is the operation of a finite group of order 6.

Z6 is abelian: a*b == b*a, as in our universe. S3 is not. Both have 6 materials, and in any group each
product is reached by exactly 6 of the 36 ordered pairs, so a blind experiment is equally likely to work
in both. The only thing that differs is whether order matters.
"""
from itertools import permutations

MATERIALS = ("salt", "iron", "ash", "clay", "amber", "glass")


def z6():
    return [[(a + b) % 6 for b in range(6)] for a in range(6)]


def s3():
    p = list(permutations(range(3)))
    return [[p.index(tuple(x[y[i]] for i in range(3))) for y in p] for x in p]


LAWS = {"abelian": z6(), "ordered": s3()}


def is_group(t):
    n = range(len(t))
    e = [x for x in n if all(t[x][y] == y == t[y][x] for y in n)]
    return (len(e) == 1
            and all(t[t[a][b]][c] == t[a][t[b][c]] for a in n for b in n for c in n)
            and all(any(t[a][b] == e[0] for b in n) for a in n))


def commuting_fraction(t):
    n = range(len(t))
    return sum(t[a][b] == t[b][a] for a in n for b in n) / len(t) ** 2
