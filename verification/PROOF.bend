import Base
import ./LAWS.bend as L

# Proofs of the laws in LAWS.bend; see docs/FORMAL-VERIFICATION.md. Each
# deletion law follows by induction on the graph's node or link list. The laws
# on what the helpers mean follow by induction on IDs or lists, or from a Bool
# identity. The Bool lemmas below do the propositional steps; none of them
# mentions a graph.

# Bool algebra
# ------------

law and_false:
  for a: Bool
  {Bool.and(a, False{}) == False{} : Bool}

def and_false(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_false2:
  for p: Bool
  for q: Bool
  {False{} == Bool.and(p, Bool.and(q, False{})) : Bool}

def and_false2(p, q):
  match p q:
    case False{} _:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

law dist:
  for a: Bool
  for -d: Bool
  for -e: Bool
  {Bool.or(Bool.and(a, d), Bool.and(a, e)) == Bool.and(a, Bool.or(d, e)) : Bool}

def dist(a, d, e):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law shuffle:
  for p: Bool
  for q: Bool
  for r: Bool
  for -s: Bool
  {Bool.and(Bool.and(p, q), Bool.and(r, s)) == Bool.and(Bool.and(p, r), Bool.and(q, s)) : Bool}

def shuffle(p, q, r, s):
  match p q r:
    case False{} _ _:
      {==}
    case True{} False{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} True{} _:
      {==}

law shuffle2:
  for p: Bool
  for q: Bool
  for r: Bool
  for -s: Bool
  {Bool.and(Bool.and(p, q), Bool.and(r, s)) == Bool.and(p, Bool.and(r, Bool.and(q, s))) : Bool}

def shuffle2(p, q, r, s):
  match p q r:
    case False{} _ _:
      {==}
    case True{} False{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} True{} _:
      {==}

law within_step:
  for hs: Bool
  for hd: Bool
  for a: Bool
  for b: Bool
  for -w: Bool
  for -w2: Bool
  {Bool.and(Bool.and(Bool.and(hs, hd), w),
      Bool.and(Bool.or(Bool.not(Bool.and(a, b)), Bool.and(Bool.and(a, hs), Bool.and(b, hd))), w2))
    == Bool.and(Bool.and(hs, hd), Bool.and(w, w2)) : Bool}

def within_step(hs, hd, a, b, w, w2):
  match hs hd a b:
    case False{} _ _ _:
      {==}
    case True{} False{} _ _:
      {==}
    case True{} True{} False{} _:
      {==}
    case True{} True{} True{} False{}:
      {==}
    case True{} True{} True{} True{}:
      {==}

# ID equality
# -----------

def clash.motive(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def clash(e: {False{} == True{} : Bool}) -> Empty:
  %e : clash.motive(_)
  Unit{}

def L.same_refl(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      L.same_refl(p)

def L.same_eq(a, b, e):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, clash(e))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, clash(e))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, L.same_eq(p, q, e))

# When h is y, h's equality with x is y's.
law swap:
  for +h: Nat
  for +x: Nat
  for +y: Nat
  {Bool.and(Bool.not(L.same(h, x)), L.same(h, y))
    == Bool.and(Bool.not(L.same(y, x)), L.same(h, y)) : Bool}

def swap(h, x, y):
  match h x y:
    case 0n 0n 0n:
      {==}
    case 0n 1n+r 0n:
      {==}
    case 0n 0n 1n+q:
      {==}
    case 0n 1n+r 1n+q:
      Equal.sym(Bool, Bool.and(Bool.not(L.same(q, r)), False{}), False{},
        and_false(Bool.not(L.same(q, r))))
    case 1n+p 0n 0n:
      {==}
    case 1n+p 1n+r 0n:
      and_false(Bool.not(L.same(p, r)))
    case 1n+p 0n 1n+q:
      {==}
    case 1n+p 1n+r 1n+q:
      swap(p, r, q)

law link_swap:
  for +s: Nat
  for +d: Nat
  for +x: Nat
  for +a: Nat
  for +b: Nat
  {Bool.and(Bool.and(Bool.not(L.same(s, x)), Bool.not(L.same(d, x))), Bool.and(L.same(s, a), L.same(d, b)))
    == Bool.and(Bool.not(L.same(a, x)),
      Bool.and(Bool.not(L.same(b, x)), Bool.and(L.same(s, a), L.same(d, b)))) : Bool}

def link_swap(s, d, x, a, b):
  +nsx = Bool.not(L.same(s, x))
  +ndx = Bool.not(L.same(d, x))
  +sa = L.same(s, a)
  +db = L.same(d, b)
  +lhs = Bool.and(Bool.and(nsx, ndx), Bool.and(sa, db))
  %shuffle2(Bool.not(L.same(a, x)), sa, Bool.not(L.same(b, x)), db) : {lhs == _ : Bool}
  %swap(d, x, b) : {lhs == Bool.and(Bool.and(Bool.not(L.same(a, x)), sa), _) : Bool}
  %swap(s, x, a) : {lhs == Bool.and(_, Bool.and(ndx, db)) : Bool}
  shuffle(nsx, ndx, sa, db)

# One step of erase: put either keeps the head or drops it.
# ------------------------------------------------------------

law put_node:
  for k: Bool
  for -h: Nat
  for -r: List<&2, Nat>
  for -y: Nat
  {L.has_node(L.put(Nat, k, h, r), y)
    == Bool.or(Bool.and(k, L.same(h, y)), L.has_node(r, y)) : Bool}

def put_node(k, h, r, y):
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

law put_link:
  for k: Bool
  for -s: Nat
  for -d: Nat
  for -r: List<&2, L.Link>
  for -a: Nat
  for -b: Nat
  {L.has_link(L.put(L.Link, k, L.Link{s, d}, r), a, b)
    == Bool.or(Bool.and(k, Bool.and(L.same(s, a), L.same(d, b))), L.has_link(r, a, b)) : Bool}

def put_link(k, s, d, r, a, b):
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

law put_within:
  for k: Bool
  for -s: Nat
  for -d: Nat
  for -r: List<&2, L.Link>
  for -ns: List<&2, Nat>
  {L.links_within(L.put(L.Link, k, L.Link{s, d}, r), ns)
    == Bool.and(Bool.or(Bool.not(k), Bool.and(L.has_node(ns, s), L.has_node(ns, d))),
      L.links_within(r, ns)) : Bool}

def put_within(k, s, d, r, ns):
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

# Induction over the lists
# ------------------------

law nodes:
  for ns: List<&2, Nat>
  for +x: Nat
  for +y: Nat
  {L.has_node(L.keep_nodes(ns, x), y)
    == Bool.and(Bool.not(L.same(y, x)), L.has_node(ns, y)) : Bool}

def nodes(ns, x, y):
  match ns:
    case Nil{}:
      Equal.sym(Bool, Bool.and(Bool.not(L.same(y, x)), False{}), False{},
        and_false(Bool.not(L.same(y, x))))
    case Con{+h, +t}:
      +nc = Bool.not(L.same(h, x))
      +ne = Bool.not(L.same(y, x))
      +d = L.same(h, y)
      +kt = L.keep_nodes(t, x)
      +lhs = L.has_node(L.put(Nat, nc, h, kt), y)
      %dist(ne, d, L.has_node(t, y)) : {lhs == _ : Bool}
      %nodes(t, x, y) : {lhs == Bool.or(Bool.and(ne, d), _) : Bool}
      %swap(h, x, y) : {lhs == Bool.or(_, L.has_node(kt, y)) : Bool}
      put_node(nc, h, kt, y)

law links:
  for ls: List<&2, L.Link>
  for +x: Nat
  for +a: Nat
  for +b: Nat
  {L.has_link(L.keep_links(ls, x), a, b)
    == Bool.and(Bool.not(L.same(a, x)), Bool.and(Bool.not(L.same(b, x)), L.has_link(ls, a, b))) : Bool}

def links(ls, x, a, b):
  match ls:
    case Nil{}:
      and_false2(Bool.not(L.same(a, x)), Bool.not(L.same(b, x)))
    case Con{L.Link{+s, +d}, +t}:
      +nax = Bool.not(L.same(a, x))
      +nbx = Bool.not(L.same(b, x))
      +ab = Bool.and(L.same(s, a), L.same(d, b))
      +k = Bool.and(Bool.not(L.same(s, x)), Bool.not(L.same(d, x)))
      +kt = L.keep_links(t, x)
      +lhs = L.has_link(L.put(L.Link, k, L.Link{s, d}, kt), a, b)
      %dist(nbx, ab, L.has_link(t, a, b)) : {lhs == Bool.and(nax, _) : Bool}
      %dist(nax, Bool.and(nbx, ab), Bool.and(nbx, L.has_link(t, a, b))) : {lhs == _ : Bool}
      %links(t, x, a, b) : {lhs == Bool.or(Bool.and(nax, Bool.and(nbx, ab)), _) : Bool}
      %link_swap(s, d, x, a, b) : {lhs == Bool.or(_, L.has_link(kt, a, b)) : Bool}
      put_link(k, s, d, kt, a, b)

# Links that were within ns, once erased, are within ns erased.
law within:
  for ls: List<&2, L.Link>
  for +ns: List<&2, Nat>
  for +x: Nat
  {Bool.and(L.links_within(ls, ns), L.links_within(L.keep_links(ls, x), L.keep_nodes(ns, x)))
    == L.links_within(ls, ns) : Bool}

def within(ls, ns, x):
  match ls:
    case Nil{}:
      {==}
    case Con{L.Link{+s, +d}, +t}:
      +hs = L.has_node(ns, s)
      +hd = L.has_node(ns, d)
      +nsx = Bool.not(L.same(s, x))
      +ndx = Bool.not(L.same(d, x))
      +kn = L.keep_nodes(ns, x)
      +kt = L.keep_links(t, x)
      +wt = L.links_within(t, ns)
      +lhs = Bool.and(Bool.and(Bool.and(hs, hd), wt),
        L.links_within(L.put(L.Link, Bool.and(nsx, ndx), L.Link{s, d}, kt), kn))
      %within(t, ns, x) : {lhs == Bool.and(Bool.and(hs, hd), _) : Bool}
      %within_step(hs, hd, nsx, ndx, wt, L.links_within(kt, kn)) : {lhs == _ : Bool}
      %nodes(ns, x, s) : {lhs == Bool.and(Bool.and(Bool.and(hs, hd), wt),
        Bool.and(Bool.or(Bool.not(Bool.and(nsx, ndx)), Bool.and(_, Bool.and(ndx, hd))),
          L.links_within(kt, kn))) : Bool}
      %nodes(ns, x, d) : {lhs == Bool.and(Bool.and(Bool.and(hs, hd), wt),
        Bool.and(Bool.or(Bool.not(Bool.and(nsx, ndx)), Bool.and(L.has_node(kn, s), _)),
          L.links_within(kt, kn))) : Bool}
      %put_within(Bool.and(nsx, ndx), s, d, kt, kn) : {lhs == Bool.and(Bool.and(Bool.and(hs, hd), wt), _) : Bool}
      {==}

# The laws
# --------

def L.reference_integrity(g, x, ok):
  match g:
    case L.Graph{+ns, +ls}:
      %ok : {Bool.and(_, L.links_within(L.keep_links(ls, x), L.keep_nodes(ns, x))) == _ : Bool}
      within(ls, ns, x)

def L.node_effect(g, x, y):
  match g:
    case L.Graph{ns, ls}:
      nodes(ns, x, y)

def L.link_effect(g, x, a, b):
  match g:
    case L.Graph{ns, ls}:
      links(ls, x, a, b)

# What the helpers mean
# ---------------------

law or_false:
  for a: Bool
  {Bool.or(a, False{}) == a : Bool}

def or_false(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_true:
  for a: Bool
  {Bool.and(a, True{}) == a : Bool}

def and_true(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law or_assoc:
  for a: Bool
  for -b: Bool
  for -c: Bool
  {Bool.or(a, Bool.or(b, c)) == Bool.or(Bool.or(a, b), c) : Bool}

def or_assoc(a, b, c):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_assoc:
  for a: Bool
  for -b: Bool
  for -c: Bool
  {Bool.and(a, Bool.and(b, c)) == Bool.and(Bool.and(a, b), c) : Bool}

def and_assoc(a, b, c):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def L.node_of_one(a, y, ls):
  or_false(L.same(a, y))

def L.link_of_one(ns, a, b, c, d):
  or_false(Bool.and(L.same(a, c), L.same(b, d)))

def L.has_node_nil(y):
  {==}

def L.has_node_append(ns, ms, y):
  match ns:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      +lhs = Bool.or(L.same(h, y), L.has_node(List.append(&2, Nat, t, ms), y))
      %or_assoc(L.same(h, y), L.has_node(t, y), L.has_node(ms, y)) : {lhs == _ : Bool}
      %L.has_node_append(t, ms, y) : {lhs == Bool.or(L.same(h, y), _) : Bool}
      {==}

def L.has_link_nil(a, b):
  {==}

def L.has_link_append(ls, ks, a, b):
  match ls:
    case Nil{}:
      {==}
    case Con{L.Link{+s, +d}, +t}:
      +l = Bool.and(L.same(s, a), L.same(d, b))
      +lhs = Bool.or(l, L.has_link(List.append(&2, L.Link, t, ks), a, b))
      %or_assoc(l, L.has_link(t, a, b), L.has_link(ks, a, b)) : {lhs == _ : Bool}
      %L.has_link_append(t, ks, a, b) : {lhs == Bool.or(l, _) : Bool}
      {==}

def L.links_within_nil(ns):
  {==}

def L.links_within_append(ls, ks, ns):
  match ls:
    case Nil{}:
      {==}
    case Con{L.Link{+s, +d}, +t}:
      +l = Bool.and(L.has_node(ns, s), L.has_node(ns, d))
      +lhs = Bool.and(l, L.links_within(List.append(&2, L.Link, t, ks), ns))
      %and_assoc(l, L.links_within(t, ns), L.links_within(ks, ns)) : {lhs == _ : Bool}
      %L.links_within_append(t, ks, ns) : {lhs == Bool.and(l, _) : Bool}
      {==}

def L.wellformed_one_link(ns, a, b):
  and_true(Bool.and(L.has_node(ns, a), L.has_node(ns, b)))
