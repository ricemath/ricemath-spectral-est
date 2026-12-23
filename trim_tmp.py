import re
import sys

p = sys.argv[1]
names = set(sys.argv[2:])
L = open(p).read().split("\n")


def start_of(i):
    j = i
    while j > 0 and (L[j - 1].startswith("///") or L[j - 1].startswith("#[")):
        j -= 1
    return j


dead = set()
for i, l in enumerate(L):
    m = re.match(r"(?:pub\(crate\) )?(fn|struct|enum) (\w+)", l)
    if m and m.group(2) in names:
        e = i
        while not (L[e] == "}" or (L[e].endswith(";") and e == i)):
            e += 1
        dead.update(range(start_of(i), e + 1))
open(p, "w").write("\n".join(l for k, l in enumerate(L) if k not in dead))
