"""R1, #95: python3 -IB adversary.py PATH_TO_2026-12-14-i95-contact (BEND_HOME set)."""
from collections import Counter
from fractions import Fraction as Q
from hashlib import sha256
from itertools import pairwise, product
import os
from pathlib import Path
from random import Random
import sys

kit = Path(sys.argv[1])
sys.path.insert(0, str(kit / 'tests'))
import parity  # reuse only the outbound driver + comparison, not its case conversion

# Eliminate the leg parameter from six strict affine inequalities for each box.
# This looks at the original body faces and unexpanded solid, including flat slabs.
def answer(h, H, boxes, route, stand=False):
    candidates = []
    for j, (p, q) in enumerate(pairwise(route + route if stand else route)):
        velocity = [b - a for a, b in zip(p, q)]
        for rank, (tag, low, high) in enumerate(boxes):
            left, right = Q(0), Q(1)
            limits = []
            for k, (a, u, v, s, t) in enumerate(zip(p, (-h, 0, -h), (h, H, h), low, high)):
                limits.extend([(a + u - t, velocity[k]), (s - a - v, -velocity[k])])
            for alpha, beta in limits:  # alpha + beta * t < 0
                if beta > 0:
                    right = min(right, Q(-alpha, beta))
                elif beta < 0:
                    left = max(left, Q(-alpha, beta))
                elif alpha >= 0:
                    break
            else:
                if left < right:
                    distance = max(map(abs, velocity)) * left
                    assert distance.denominator == 1
                    candidates.append((j, int(distance), rank, tag))
    return min(candidates, default=None)

def values(ns):
    return ','.join(f'{n}n' for n in ns)

def point(p):
    return 'M.Point{' + values(p) + '}'

def seq(items):
    return ' <> '.join([*items, 'Nil{}'])

def literal(h, H, boxes, route, stand=False):
    solids = []
    for tag, lo, hi in boxes:
        dims = [b-a-u for a,b,u in zip(lo,hi,(1,0,1))]
        assert all(n >= 0 for n in (*lo,*dims,tag))
        solids.append(f'M.Solid{{{tag}n,{point(lo)},{values(dims)}}}')
    if stand:
        assert len(route)==1
        query = 'M.Stand{' + point(route[0]) + '}'
    elif route:
        steps = []
        for j,(a,b) in enumerate(pairwise(route)):
            axes = [i for i in range(3) if a[i]!=b[i]]
            assert len(axes) <= 1
            axis = axes[0] if axes else j%3
            steps.append('M.'+'XYZ'[axis]+'{'+values([b[axis]])+'}')
        query = 'M.Route{' + point(route[0]) + ',' + seq(steps) + '}'
    else:
        query = 'M.EmptyRoute{}'
    body = 'M.Body{' + values([h-1,H-1]) + '}'
    return f'    IO.write(row({body},{seq(solids)},{query}))\n'

rows = []
counts = Counter()
def check(h, H, boxes, route, stand=False):
    hit = answer(h,H,boxes,route,stand)
    counts['clear' if hit is None else 'blocked'] += 1
    if hit is not None:
        j,d,r,t = hit
        counts['nonfirst leg'] += j > 0
        counts['nonfirst box'] += r > 0
        counts['positive entry'] += d > 0
        counts['zero tag'] += t == 0
    expected = '.' if hit is None else ':'.join(map(str,hit))
    rows.append((literal(h,H,boxes,route,stand),expected))

# Families with near/far in both orders, face, departure, full and partial penetration.
for axis,(h,H),extent,start,stop,lower in product(range(3), [(1,1),(2,3)], [0,2], [1,4,7], [1,4,7], range(8)):
    def at(x):
        p = [3,3,3]
        p[axis] = x
        return tuple(p)
    def box(l,tag):
        a,b = [2,3,2], [5,5,5]
        a[axis],b[axis] = l,l+extent+int(axis != 1)
        return (tag,tuple(a),tuple(b))
    # Opposite tags on coincident boxes; smaller tag loses. Duplicate before a later winner.
    x = box(lower,91)
    check(h,H,[x,x,box(lower,0),box(7-lower,0)], [at(start),at(stop)])

# Deterministic turns with stationary legs, real blocked starts and contact tie beside overlap.
rng = Random(10295)
for i in range(90):
    h,H = rng.randint(1,3),rng.randint(1,5)
    p = tuple(rng.randrange(8) for _ in range(3))
    route = [p]
    for j in range(i%7+3):
        q = list(route[-1])
        if j % 3:
            q[rng.randrange(3)] = rng.randrange(8)
        route.append(tuple(q))
    boxes = []
    for j in range(i%5+1):
        lo = tuple(rng.randrange(8) for _ in range(3))
        hi = tuple(n + rng.randrange(int(k!=1),4) for k,n in enumerate(lo))
        boxes.append(([317,0,317,2,1][j],lo,hi))
    check(h,H,boxes,route)
    check(h,H,boxes,route[::-1])
    check(h,H,boxes,[p],True)
    check(h,H,boxes,route[:i%2])

# Try valid large encoded fields without billions of midpoint samples.
big = (1<<32) - 1
for m in (0,1,2):
    low = (big-4,big-5,big-9)
    hi = (big-3,big-5+m,big-6)
    scene = [(big,low,hi),(0,low,hi)]
    check(1,1,scene, [(big-8,big-6,big-7),(big-2,big-6,big-7)])
    check(1,2,scene, [(big-8,big-6,big-7),(big-2,big-6,big-7)])
    check(big,big,[(big,(0,1,0),(big,big,big))],[(big-1,0,big-1)],True)

print(len(rows), sorted(counts.items()), flush=True)
print('input and expected digest:',sha256(repr(rows).encode()).hexdigest(),flush=True)
parity.replay(kit/'unsigned', Path(os.environ['BEND_HOME']), rows,batch=12)
print('both full answers match',flush=True)

# Challenge the separate bounded adapter with invalid sizes, poses and out-of-lane numbers.
good = [(0,0,0),(1,0,0)]
bad = [
    ([],good,0,1), ([],good,1,-1), ([],[(1,),(2,)],1,1),
    ([],[(1,0,0),(0,1,0)],1,1), ([],[(1.25,0,0)],1,1),
    ([(0, ((0,0),(0,1),(0,1)))],good,1,1),
    ([(0, ((0,1),(2,1),(0,1)))],good,1,1),
    ([(0, ((0,1),(0,1),(1,1)))],good,1,1),
    ([],[(0,0,0),(2**44,0,0)],1,1),
]
for entry in bad:
    try:
        parity.case(*entry)
    except (ValueError,AssertionError):
        continue
    raise ValueError('invalid input accepted',entry)
print('adapter rejected',len(bad),'malformed / out-of-lane representations')
