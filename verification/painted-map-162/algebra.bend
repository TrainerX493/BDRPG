import Base

# Equations between sums and products of whole numbers. `same_value` proves one by writing
# both sides as sorted lists of products and letting the checker compare the lists.

def add_zero(a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def add_succ(a: Nat, -b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 1n+b), 1n+Nat.add(p, b), add_succ(p, b))

def add_comm(+a: Nat, +b: Nat) -> {Nat.add(a, b) == Nat.add(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.add(b, 0n), b, add_zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+p), 1n+Nat.add(b, p), add_succ(b, p)) : {1n+Nat.add(p, b) == _ : Nat}
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, b), Nat.add(b, p), add_comm(p, b))

def add_assoc(a: Nat, -b: Nat, -c: Nat) -> {Nat.add(Nat.add(a, b), c) == Nat.add(a, Nat.add(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(Nat.add(p, b), c), Nat.add(p, Nat.add(b, c)), add_assoc(p, b, c))

# a + (b + c) = b + (a + c)
def add_swap(+a: Nat, +b: Nat, -c: Nat) -> {Nat.add(a, Nat.add(b, c)) == Nat.add(b, Nat.add(a, c)) : Nat}:
  %add_assoc(a, b, c) : {_ == Nat.add(b, Nat.add(a, c)) : Nat}
  %add_assoc(b, a, c) : {Nat.add(Nat.add(a, b), c) == _ : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(x, c), Nat.add(a, b), Nat.add(b, a), add_comm(a, b))

def mul_zero(a: Nat) -> {Nat.mul(a, 0n) == 0n : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      mul_zero(p)

def mul_succ(+a: Nat, +b: Nat) -> {Nat.mul(a, 1n+b) == Nat.add(a, Nat.mul(a, b)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(b, Nat.mul(p, 1n+b)), Nat.add(p, Nat.add(b, Nat.mul(p, b))),
        Equal.trans(Nat, Nat.add(b, Nat.mul(p, 1n+b)), Nat.add(b, Nat.add(p, Nat.mul(p, b))),
          Nat.add(p, Nat.add(b, Nat.mul(p, b))),
          Equal.cong(Nat, Nat, x => Nat.add(b, x), Nat.mul(p, 1n+b), Nat.add(p, Nat.mul(p, b)), mul_succ(p, b)),
          add_swap(b, p, Nat.mul(p, b))))

def mul_comm(+a: Nat, +b: Nat) -> {Nat.mul(a, b) == Nat.mul(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.mul(b, 0n), 0n, mul_zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(b, 1n+p), Nat.add(b, Nat.mul(b, p)), mul_succ(b, p)) : {Nat.add(b, Nat.mul(p, b)) == _ : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(b, x), Nat.mul(p, b), Nat.mul(b, p), mul_comm(p, b))

# (a + b) c = a c + b c
def spread(+a: Nat, -b: Nat, +c: Nat) -> {Nat.mul(Nat.add(a, b), c) == Nat.add(Nat.mul(a, c), Nat.mul(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.add(Nat.add(c, Nat.mul(p, c)), Nat.mul(b, c)), Nat.add(c, Nat.add(Nat.mul(p, c), Nat.mul(b, c))),
        add_assoc(c, Nat.mul(p, c), Nat.mul(b, c))) : {Nat.add(c, Nat.mul(Nat.add(p, b), c)) == _ : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(c, x), Nat.mul(Nat.add(p, b), c), Nat.add(Nat.mul(p, c), Nat.mul(b, c)), spread(p, b, c))

def mul_assoc(+a: Nat, +b: Nat, +c: Nat) -> {Nat.mul(Nat.mul(a, b), c) == Nat.mul(a, Nat.mul(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(Nat.add(b, Nat.mul(p, b)), c), Nat.add(Nat.mul(b, c), Nat.mul(Nat.mul(p, b), c)),
        spread(b, Nat.mul(p, b), c)) : {_ == Nat.add(Nat.mul(b, c), Nat.mul(p, Nat.mul(b, c))) : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(Nat.mul(b, c), x), Nat.mul(Nat.mul(p, b), c), Nat.mul(p, Nat.mul(b, c)), mul_assoc(p, b, c))

# a (b c) = b (a c)
def mul_swap(+a: Nat, +b: Nat, +c: Nat) -> {Nat.mul(a, Nat.mul(b, c)) == Nat.mul(b, Nat.mul(a, c)) : Nat}:
  %mul_assoc(a, b, c) : {_ == Nat.mul(b, Nat.mul(a, c)) : Nat}
  %mul_assoc(b, a, c) : {Nat.mul(Nat.mul(a, b), c) == _ : Nat}
  Equal.cong(Nat, Nat, x => Nat.mul(x, c), Nat.mul(a, b), Nat.mul(b, a), mul_comm(a, b))

# ---------------- The solver ----------------

# `V{i}` is the i-th number of a list. `L{n}` is the number n.
type Term is Data:
  V{i: Nat}
  L{n: Nat}
  A{a: Term, b: Term}
  M{a: Term, b: Term}

def nth(xs: List<&2, Nat>, i: Nat) -> Nat:
  match xs i:
    case Nil{} _:
      0n
    case Con{x, _} 0n:
      x
    case Con{_, t} 1n+j:
      nth(t, j)

def value(+xs: List<&2, Nat>, t: Term) -> Nat:
  match t:
    case V{i}:
      nth(xs, i)
    case L{n}:
      n
    case A{a, b}:
      Nat.add(value(xs, a), value(xs, b))
    case M{a, b}:
      Nat.mul(value(xs, a), value(xs, b))

# A product is a sorted list of positions, and a sum is a sorted list of products.
def product(+xs: List<&2, Nat>, m: List<&2, Nat>) -> Nat:
  match m:
    case Nil{}:
      1n
    case Con{i, t}:
      Nat.mul(nth(xs, i), product(xs, t))

def sum(+xs: List<&2, Nat>, p: List<&2, List<&2, Nat>>) -> Nat:
  match p:
    case Nil{}:
      0n
    case Con{m, t}:
      Nat.add(product(xs, m), sum(xs, t))

def put(+i: Nat, m: List<&2, Nat>) -> List<&2, Nat>:
  match m:
    case Nil{}:
      [i]
    case Con{+j, +t}:
      Bool.pick(List<&2, Nat>, Nat.is_le(i, j), i <> j <> t, j <> put(i, t))

def times(m: List<&2, Nat>, +n: List<&2, Nat>) -> List<&2, Nat>:
  match m:
    case Nil{}:
      n
    case Con{+i, t}:
      put(i, times(t, n))

def before(m: List<&2, Nat>, n: List<&2, Nat>) -> Bool:
  match m n:
    case Nil{} _:
      True{}
    case Con{_, _} Nil{}:
      False{}
    case Con{+i, s} Con{+j, t}:
      Nat.is_lt(i, j) || (Nat.is_eq(i, j) && before(s, t))

def insert(+m: List<&2, Nat>, p: List<&2, List<&2, Nat>>) -> List<&2, List<&2, Nat>>:
  match p:
    case Nil{}:
      [m]
    case Con{+n, +t}:
      Bool.pick(List<&2, List<&2, Nat>>, before(m, n), m <> n <> t, n <> insert(m, t))

def merge(p: List<&2, List<&2, Nat>>, +r: List<&2, List<&2, Nat>>) -> List<&2, List<&2, Nat>>:
  match p:
    case Nil{}:
      r
    case Con{+m, t}:
      insert(m, merge(t, r))

def scale(+m: List<&2, Nat>, p: List<&2, List<&2, Nat>>) -> List<&2, List<&2, Nat>>:
  match p:
    case Nil{}:
      Nil{}
    case Con{n, t}:
      insert(times(m, n), scale(m, t))

def cross(p: List<&2, List<&2, Nat>>, +r: List<&2, List<&2, Nat>>) -> List<&2, List<&2, Nat>>:
  match p:
    case Nil{}:
      Nil{}
    case Con{+m, t}:
      merge(scale(m, r), cross(t, r))

def units(n: Nat) -> List<&2, List<&2, Nat>>:
  match n:
    case 0n:
      Nil{}
    case 1n+p:
      Nil{} <> units(p)

def sorted(t: Term) -> List<&2, List<&2, Nat>>:
  match t:
    case V{i}:
      [[i]]
    case L{n}:
      units(n)
    case A{a, b}:
      merge(sorted(a), sorted(b))
    case M{a, b}:
      cross(sorted(a), sorted(b))

# ---------------- Why sorting keeps the value ----------------

def pick_product(-xs: List<&2, Nat>, b: Bool, -m: List<&2, Nat>, -n: List<&2, Nat>, -v: Nat,
    one: {product(xs, m) == v : Nat}, two: {product(xs, n) == v : Nat}) ->
    {product(xs, Bool.pick(List<&2, Nat>, b, m, n)) == v : Nat}:
  match b:
    case True{}:
      one
    case False{}:
      two

def pick_sum(-xs: List<&2, Nat>, b: Bool, -m: List<&2, List<&2, Nat>>, -n: List<&2, List<&2, Nat>>, -v: Nat,
    one: {sum(xs, m) == v : Nat}, two: {sum(xs, n) == v : Nat}) ->
    {sum(xs, Bool.pick(List<&2, List<&2, Nat>>, b, m, n)) == v : Nat}:
  match b:
    case True{}:
      one
    case False{}:
      two

def put_ok(+xs: List<&2, Nat>, +i: Nat, m: List<&2, Nat>) ->
    {product(xs, put(i, m)) == Nat.mul(nth(xs, i), product(xs, m)) : Nat}:
  match m:
    case Nil{}:
      {==}
    case Con{+j, +t}:
      pick_product(xs, Nat.is_le(i, j), i <> j <> t, j <> put(i, t),
        Nat.mul(nth(xs, i), Nat.mul(nth(xs, j), product(xs, t))), {==},
        Equal.trans(Nat, Nat.mul(nth(xs, j), product(xs, put(i, t))),
          Nat.mul(nth(xs, j), Nat.mul(nth(xs, i), product(xs, t))),
          Nat.mul(nth(xs, i), Nat.mul(nth(xs, j), product(xs, t))),
          Equal.cong(Nat, Nat, x => Nat.mul(nth(xs, j), x), product(xs, put(i, t)), Nat.mul(nth(xs, i), product(xs, t)),
            put_ok(xs, i, t)),
          mul_swap(nth(xs, j), nth(xs, i), product(xs, t))))

def times_ok(+xs: List<&2, Nat>, m: List<&2, Nat>, +n: List<&2, Nat>) ->
    {product(xs, times(m, n)) == Nat.mul(product(xs, m), product(xs, n)) : Nat}:
  match m:
    case Nil{}:
      Equal.sym(Nat, Nat.add(product(xs, n), 0n), product(xs, n), add_zero(product(xs, n)))
    case Con{+i, +t}:
      Equal.trans(Nat, product(xs, put(i, times(t, n))), Nat.mul(nth(xs, i), product(xs, times(t, n))),
        Nat.mul(Nat.mul(nth(xs, i), product(xs, t)), product(xs, n)),
        put_ok(xs, i, times(t, n)),
        Equal.trans(Nat, Nat.mul(nth(xs, i), product(xs, times(t, n))),
          Nat.mul(nth(xs, i), Nat.mul(product(xs, t), product(xs, n))),
          Nat.mul(Nat.mul(nth(xs, i), product(xs, t)), product(xs, n)),
          Equal.cong(Nat, Nat, x => Nat.mul(nth(xs, i), x), product(xs, times(t, n)),
            Nat.mul(product(xs, t), product(xs, n)), times_ok(xs, t, n)),
          Equal.sym(Nat, Nat.mul(Nat.mul(nth(xs, i), product(xs, t)), product(xs, n)),
            Nat.mul(nth(xs, i), Nat.mul(product(xs, t), product(xs, n))),
            mul_assoc(nth(xs, i), product(xs, t), product(xs, n)))))

def insert_ok(+xs: List<&2, Nat>, +m: List<&2, Nat>, p: List<&2, List<&2, Nat>>) ->
    {sum(xs, insert(m, p)) == Nat.add(product(xs, m), sum(xs, p)) : Nat}:
  match p:
    case Nil{}:
      {==}
    case Con{+n, +t}:
      pick_sum(xs, before(m, n), m <> n <> t, n <> insert(m, t),
        Nat.add(product(xs, m), Nat.add(product(xs, n), sum(xs, t))), {==},
        Equal.trans(Nat, Nat.add(product(xs, n), sum(xs, insert(m, t))),
          Nat.add(product(xs, n), Nat.add(product(xs, m), sum(xs, t))),
          Nat.add(product(xs, m), Nat.add(product(xs, n), sum(xs, t))),
          Equal.cong(Nat, Nat, x => Nat.add(product(xs, n), x), sum(xs, insert(m, t)),
            Nat.add(product(xs, m), sum(xs, t)), insert_ok(xs, m, t)),
          add_swap(product(xs, n), product(xs, m), sum(xs, t))))

def merge_ok(+xs: List<&2, Nat>, p: List<&2, List<&2, Nat>>, +r: List<&2, List<&2, Nat>>) ->
    {sum(xs, merge(p, r)) == Nat.add(sum(xs, p), sum(xs, r)) : Nat}:
  match p:
    case Nil{}:
      {==}
    case Con{+m, +t}:
      Equal.trans(Nat, sum(xs, insert(m, merge(t, r))), Nat.add(product(xs, m), sum(xs, merge(t, r))),
        Nat.add(Nat.add(product(xs, m), sum(xs, t)), sum(xs, r)),
        insert_ok(xs, m, merge(t, r)),
        Equal.trans(Nat, Nat.add(product(xs, m), sum(xs, merge(t, r))),
          Nat.add(product(xs, m), Nat.add(sum(xs, t), sum(xs, r))),
          Nat.add(Nat.add(product(xs, m), sum(xs, t)), sum(xs, r)),
          Equal.cong(Nat, Nat, x => Nat.add(product(xs, m), x), sum(xs, merge(t, r)),
            Nat.add(sum(xs, t), sum(xs, r)), merge_ok(xs, t, r)),
          Equal.sym(Nat, Nat.add(Nat.add(product(xs, m), sum(xs, t)), sum(xs, r)),
            Nat.add(product(xs, m), Nat.add(sum(xs, t), sum(xs, r))),
            add_assoc(product(xs, m), sum(xs, t), sum(xs, r)))))

# a (b + c) = a b + a c
def spread_left(+a: Nat, +b: Nat, +c: Nat) -> {Nat.mul(a, Nat.add(b, c)) == Nat.add(Nat.mul(a, b), Nat.mul(a, c)) : Nat}:
  %mul_comm(Nat.add(b, c), a) : {_ == Nat.add(Nat.mul(a, b), Nat.mul(a, c)) : Nat}
  %mul_comm(b, a) : {Nat.mul(Nat.add(b, c), a) == Nat.add(_, Nat.mul(a, c)) : Nat}
  %mul_comm(c, a) : {Nat.mul(Nat.add(b, c), a) == Nat.add(Nat.mul(b, a), _) : Nat}
  spread(b, c, a)

def scale_ok(+xs: List<&2, Nat>, +m: List<&2, Nat>, p: List<&2, List<&2, Nat>>) ->
    {sum(xs, scale(m, p)) == Nat.mul(product(xs, m), sum(xs, p)) : Nat}:
  match p:
    case Nil{}:
      Equal.sym(Nat, Nat.mul(product(xs, m), 0n), 0n, mul_zero(product(xs, m)))
    case Con{+n, +t}:
      %Equal.sym(Nat, Nat.mul(product(xs, m), Nat.add(product(xs, n), sum(xs, t))),
        Nat.add(Nat.mul(product(xs, m), product(xs, n)), Nat.mul(product(xs, m), sum(xs, t))),
        spread_left(product(xs, m), product(xs, n), sum(xs, t))) : {sum(xs, insert(times(m, n), scale(m, t))) == _ : Nat}
      %scale_ok(xs, m, t) : {sum(xs, insert(times(m, n), scale(m, t))) == Nat.add(Nat.mul(product(xs, m), product(xs, n)), _) : Nat}
      %times_ok(xs, m, n) : {sum(xs, insert(times(m, n), scale(m, t))) == Nat.add(_, sum(xs, scale(m, t))) : Nat}
      insert_ok(xs, times(m, n), scale(m, t))

def cross_ok(+xs: List<&2, Nat>, p: List<&2, List<&2, Nat>>, +r: List<&2, List<&2, Nat>>) ->
    {sum(xs, cross(p, r)) == Nat.mul(sum(xs, p), sum(xs, r)) : Nat}:
  match p:
    case Nil{}:
      {==}
    case Con{+m, +t}:
      %Equal.sym(Nat, Nat.mul(Nat.add(product(xs, m), sum(xs, t)), sum(xs, r)),
        Nat.add(Nat.mul(product(xs, m), sum(xs, r)), Nat.mul(sum(xs, t), sum(xs, r))),
        spread(product(xs, m), sum(xs, t), sum(xs, r))) : {sum(xs, merge(scale(m, r), cross(t, r))) == _ : Nat}
      %cross_ok(xs, t, r) : {sum(xs, merge(scale(m, r), cross(t, r))) == Nat.add(Nat.mul(product(xs, m), sum(xs, r)), _) : Nat}
      %scale_ok(xs, m, r) : {sum(xs, merge(scale(m, r), cross(t, r))) == Nat.add(_, sum(xs, cross(t, r))) : Nat}
      merge_ok(xs, scale(m, r), cross(t, r))

def units_ok(-xs: List<&2, Nat>, n: Nat) -> {sum(xs, units(n)) == n : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, sum(xs, units(p)), p, units_ok(xs, p))

def sorted_ok(+xs: List<&2, Nat>, t: Term) -> {sum(xs, sorted(t)) == value(xs, t) : Nat}:
  match t:
    case V{+i}:
      Equal.trans(Nat, Nat.add(Nat.mul(nth(xs, i), 1n), 0n), Nat.mul(nth(xs, i), 1n), nth(xs, i),
        add_zero(Nat.mul(nth(xs, i), 1n)),
        Equal.trans(Nat, Nat.mul(nth(xs, i), 1n), Nat.mul(1n, nth(xs, i)), nth(xs, i),
          mul_comm(nth(xs, i), 1n), add_zero(nth(xs, i))))
    case L{n}:
      units_ok(xs, n)
    case A{+a, +b}:
      %sorted_ok(xs, a) : {sum(xs, merge(sorted(a), sorted(b))) == Nat.add(_, value(xs, b)) : Nat}
      %sorted_ok(xs, b) : {sum(xs, merge(sorted(a), sorted(b))) == Nat.add(sum(xs, sorted(a)), _) : Nat}
      merge_ok(xs, sorted(a), sorted(b))
    case M{+a, +b}:
      %sorted_ok(xs, a) : {sum(xs, cross(sorted(a), sorted(b))) == Nat.mul(_, value(xs, b)) : Nat}
      %sorted_ok(xs, b) : {sum(xs, cross(sorted(a), sorted(b))) == Nat.mul(sum(xs, sorted(a)), _) : Nat}
      cross_ok(xs, sorted(a), sorted(b))

# Two terms with the same sorted form have the same value, whatever the numbers are.
def same_value(+xs: List<&2, Nat>, +a: Term, +b: Term,
    form: {sorted(a) == sorted(b) : List<&2, List<&2, Nat>>}) -> {value(xs, a) == value(xs, b) : Nat}:
  %sorted_ok(xs, a) : {_ == value(xs, b) : Nat}
  %sorted_ok(xs, b) : {sum(xs, sorted(a)) == _ : Nat}
  Equal.cong(List<&2, List<&2, Nat>>, Nat, p => sum(xs, p), sorted(a), sorted(b), form)

# Names for the first numbers of a list.
def a() -> Term:
  V{0n}

def b() -> Term:
  V{1n}

def c() -> Term:
  V{2n}

def d() -> Term:
  V{3n}

def e() -> Term:
  V{4n}

def f() -> Term:
  V{5n}

def g() -> Term:
  V{6n}

def h() -> Term:
  V{7n}
