import Base
import ./connections.bend as C
import ./heading_spec.bend as S

def absurd_type(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def absurd(e: {False{} == True{} : Bool}) -> Empty:
  %e : absurd_type(_)
  Unit{}

def add_zero(n: Nat) -> {Nat.add(n, 0n) == n : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def add_succ(a: Nat, -b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %add_succ(p, b) : {1n+Nat.add(p, 1n+b) == 1n+_ : Nat}
      {==}

def swap(+a: Nat, +b: Nat, -c: Nat) ->
    {Nat.add(a, Nat.add(b, c)) == Nat.add(b, Nat.add(a, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+Nat.add(p, c)), 1n+Nat.add(b, Nat.add(p, c)),
        add_succ(b, Nat.add(p, c))) : {1n+Nat.add(p, Nat.add(b, c)) == _ : Nat}
      %swap(p, b, c) : {1n+Nat.add(p, Nat.add(b, c)) == 1n+_ : Nat}
      {==}

# divmod.go counts down m to the wrap. Its invariant is m + r = 31.
def rem(n: Nat, m: Nat, d: Nat, r: Nat) -> Nat:
  Pair.snd(Nat, Nat, Nat.divmod.go(n, m, d, r))

def wrap(n: Nat) -> Nat:
  Nat.mod(n, 32n)

def quotient_irrelevant(n: Nat, m: Nat, d: Nat, e: Nat, r: Nat) ->
    {rem(n, m, d, r) == rem(n, m, e, r) : Nat}:
  match n m:
    case 0n _:
      {==}
    case 1n+p 0n:
      quotient_irrelevant(p, r, 1n+d, 1n+e, 0n)
    case 1n+p 1n+k:
      quotient_irrelevant(p, k, d, e, 1n+r)

def period(n: Nat) -> {wrap(32n+n) == wrap(n) : Nat}:
  quotient_irrelevant(n, 31n, 1n, 0n, 0n)

def drop_cycle(+h: Nat, +n: Nat) -> {wrap(Nat.add(h, 32n+n)) == wrap(Nat.add(h, n)) : Nat}:
  %period(Nat.add(h, n)) : {wrap(Nat.add(h, 32n+n)) == _ : Nat}
  %swap(h, 32n, n) : {wrap(Nat.add(h, 32n+n)) == wrap(_) : Nat}
  {==}

def advance(m: Nat, -r: Nat, balance: {1n+Nat.add(m, r) == 31n : Nat}) ->
    {Nat.add(m, 1n+r) == 31n : Nat}:
  Equal.trans(Nat, Nat.add(m, 1n+r), 1n+Nat.add(m, r), 31n, add_succ(m, r), balance)

def restart(r: Nat, balance: {r == 31n : Nat}) -> {Nat.add(r, 0n) == 31n : Nat}:
  Equal.trans(Nat, Nat.add(r, 0n), r, 31n, add_zero(r), balance)

def reduce_turn(+n: Nat, +m: Nat, +d: Nat, +r: Nat, +h: Nat,
    balance: {Nat.add(m, r) == 31n : Nat}) ->
    {wrap(Nat.add(h, Nat.add(r, n))) == wrap(Nat.add(h, rem(n, m, d, r))) : Nat}:
  match n m:
    case 0n _:
      %add_zero(r) : {wrap(Nat.add(h, Nat.add(r, 0n))) == wrap(Nat.add(h, _)) : Nat}
      {==}
    case 1n+p 0n:
      %Equal.sym(Nat, r, 31n, balance) : {wrap(Nat.add(h, Nat.add(_, 1n+p)))
        == wrap(Nat.add(h, rem(p, _, 1n+d, 0n))) : Nat}
      %reduce_turn(p, 31n, 1n+d, 0n, h, {==}) : {wrap(Nat.add(h, 32n+p)) == _ : Nat}
      drop_cycle(h, p)
    case 1n+p 1n+k:
      -lhs = wrap(Nat.add(h, Nat.add(r, 1n+p)))
      %reduce_turn(p, k, d, 1n+r, h, advance(k, r, balance)) : {lhs == _ : Nat}
      %add_succ(r, p) : {lhs == wrap(Nat.add(h, _)) : Nat}
      {==}

# The negative encodings differ by one whole cycle precisely at a wrap.
def negative(+n: Nat, +m: Nat, +d: Nat, +r: Nat, +h: Nat,
    balance: {Nat.add(m, r) == 31n : Nat}) ->
    {wrap(Nat.add(h, Nat.sub(32n, rem(1n+n, m, d, r))))
      == wrap(Nat.add(h, Nat.sub(31n, rem(n, m, d, r)))) : Nat}:
  match n m:
    case 0n 0n:
      %Equal.sym(Nat, r, 31n, balance) : {wrap(Nat.add(h, 32n)) == wrap(Nat.add(h, Nat.sub(31n, _))) : Nat}
      drop_cycle(h, 0n)
    case 0n 1n+k:
      {==}
    case 1n+p 0n:
      negative(p, r, 1n+d, 0n, h, restart(r, balance))
    case 1n+p 1n+k:
      negative(p, k, d, 1n+r, h, advance(k, r, balance))

def turn(h: Nat, t: C.Int) -> {C.turn(h, t) == wrap(Nat.add(h, S.residue(t))) : Nat}:
  match t:
    case C.Pos{n}:
      reduce_turn(n, 31n, 0n, 0n, h, {==})
    case C.Neg{n}:
      negative(n, 31n, 0n, 0n, h, {==})

def zero_le(n: Nat) -> {Nat.is_le(0n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      {==}

def le_sum(+r: Nat, +m: Nat) -> {Nat.is_le(r, Nat.add(m, r)) == True{} : Bool}:
  match r:
    case 0n:
      zero_le(Nat.add(m, 0n))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(m, 1n+p), 1n+Nat.add(m, p), add_succ(m, p)) : {Nat.is_le(1n+p, _) == True{} : Bool}
      le_sum(p, m)

def bound(n: Nat, +m: Nat, d: Nat, +r: Nat, balance: {Nat.add(m, r) == 31n : Nat}) ->
    {Nat.is_le(rem(n, m, d, r), 31n) == True{} : Bool}:
  match n m:
    case 0n _:
      %balance : {Nat.is_le(r, _) == True{} : Bool}
      le_sum(r, m)
    case 1n+p 0n:
      bound(p, r, 1n+d, 0n, restart(r, balance))
    case 1n+p 1n+k:
      bound(p, k, d, 1n+r, advance(k, r, balance))

def wrap_bound(n: Nat) -> {Nat.is_le(wrap(n), 31n) == True{} : Bool}:
  bound(n, 31n, 0n, 0n, {==})

def partial_cycle(+n: Nat, m: Nat, d: Nat, +r: Nat, ok: {Nat.is_le(n, m) == True{} : Bool}) ->
    {rem(n, m, d, r) == Nat.add(r, n) : Nat}:
  match n m:
    case 0n _:
      Equal.sym(Nat, Nat.add(r, 0n), r, add_zero(r))
    case 1n+p 0n:
      Empty.absurd({rem(1n+p, 0n, d, r) == Nat.add(r, 1n+p) : Nat}, absurd(ok))
    case 1n+p 1n+k:
      %Equal.sym(Nat, Nat.add(r, 1n+p), 1n+Nat.add(r, p), add_succ(r, p)) : {rem(p, k, d, 1n+r) == _ : Nat}
      partial_cycle(p, k, d, 1n+r, ok)

def wrap_small(n: Nat, ok: {Nat.is_le(n, 31n) == True{} : Bool}) -> {wrap(n) == n : Nat}:
  partial_cycle(n, 31n, 0n, 0n, ok)
