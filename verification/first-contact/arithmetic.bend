import Base

def zero(a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, zero(p))

def succ(a: Nat, -b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %succ(p, b) : {1n+Nat.add(p, 1n+b) == 1n+_ : Nat}
      {==}

def commute(a: Nat, +b: Nat) -> {Nat.add(a, b) == Nat.add(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.add(b, 0n), b, zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+p), 1n+Nat.add(b, p), succ(b, p)) :
        {1n+Nat.add(p, b) == _ : Nat}
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, b), Nat.add(b, p), commute(p, b))

def assoc(a: Nat, -b: Nat, -c: Nat) ->
    {Nat.add(Nat.add(a, b), c) == Nat.add(a, Nat.add(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %assoc(p, b, c) : {1n+Nat.add(Nat.add(p, b), c) == 1n+_ : Nat}
      {==}

def twice(+a: Nat) -> {Nat.add(a, a) == Nat.double(a) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %twice(p) : {1n+Nat.add(p, 1n+p) == 2n+_ : Nat}
      %succ(p, p) : {1n+Nat.add(p, 1n+p) == 1n+_ : Nat}
      {==}

def distribute(a: Nat, -b: Nat) ->
    {Nat.double(Nat.add(a, b)) == Nat.add(Nat.double(a), Nat.double(b)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %distribute(p, b) : {2n+Nat.double(Nat.add(p, b)) == 2n+_ : Nat}
      {==}

def cancel(a: Nat, -b: Nat, -c: Nat) ->
    {Nat.cmp(Nat.add(a, b), Nat.add(a, c)) == Nat.cmp(b, c) : Cmp}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      cancel(p, b, c)

def min_zero(a: Nat) -> {Nat.min(a, 0n) == 0n : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+_:
      {==}

def min_right(a: Nat, b: Nat) -> {Nat.min(Nat.add(a, b), a) == a : Nat}:
  match a:
    case 0n:
      min_zero(b)
    case 1n+p:
      %min_right(p, b) : {1n+Nat.min(Nat.add(p, b), p) == 1n+_ : Nat}
      {==}

# Use an exact natural difference in the two strict cases.
def order(a: Nat, b: Nat, -P: Nat -> Nat -> Type, same: @x:Nat -> P(x, x),
    up: @x:Nat -> @d:Nat -> P(x, 1n+Nat.add(x, d)),
    down: @x:Nat -> @d:Nat -> P(1n+Nat.add(x, d), x)) -> P(a, b):
  match a b:
    case 0n 0n:
      same(0n)
    case 0n 1n+d:
      up(0n, d)
    case 1n+d 0n:
      down(0n, d)
    case 1n+x 1n+y:
      order(x, y, p => q => P(1n+p, 1n+q), p => same(1n+p),
        p => d => up(1n+p, d), p => d => down(1n+p, d))

def swap(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.add(Nat.add(a, b), c) == Nat.add(Nat.add(a, c), b) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.add(a, c), b), Nat.add(a, Nat.add(c, b)), assoc(a, c, b)) :
    {Nat.add(Nat.add(a, b), c) == _ : Nat}
  %commute(b, c) : {Nat.add(Nat.add(a, b), c) == Nat.add(a, _) : Nat}
  assoc(a, b, c)

def drop(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.is_lt(Nat.add(a, c), Nat.add(b, c)) == Nat.is_lt(a, b) : Bool}:
  %cancel(c, a, b) : {Nat.is_lt(Nat.add(a, c), Nat.add(b, c)) == Cmp.is_lt(_) : Bool}
  %commute(a, c) : {Nat.is_lt(Nat.add(a, c), Nat.add(b, c)) == Nat.is_lt(_, Nat.add(c, b)) : Bool}
  %commute(b, c) : {Nat.is_lt(Nat.add(a, c), Nat.add(b, c)) == Nat.is_lt(Nat.add(a, c), _) : Bool}
  {==}

def lt_zero(x: Nat) -> {Nat.is_lt(x, 0n) == False{} : Bool}:
  match x:
    case 0n:
      {==}
    case 1n+_:
      {==}

def max_zero(x: Nat) -> {Nat.max(x, 0n) == x : Nat}:
  match x:
    case 0n:
      {==}
    case 1n+_:
      {==}

def min_left(a: Nat, -b: Nat) -> {Nat.min(a, Nat.add(a, b)) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %min_left(p, b) : {1n+Nat.min(p, Nat.add(p, b)) == 1n+_ : Nat}
      {==}

def max_left(a: Nat, -b: Nat) -> {Nat.max(a, Nat.add(a, b)) == Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %max_left(p, b) : {1n+Nat.max(p, Nat.add(p, b)) == 1n+_ : Nat}
      {==}

def max_right(a: Nat, b: Nat) -> {Nat.max(Nat.add(a, b), a) == Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      max_zero(b)
    case 1n+p:
      %max_right(p, b) : {1n+Nat.max(Nat.add(p, b), p) == 1n+_ : Nat}
      {==}

def min_self(a: Nat) -> {Nat.min(a, a) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %min_self(p) : {1n+Nat.min(p, p) == 1n+_ : Nat}
      {==}

def max_self(a: Nat) -> {Nat.max(a, a) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %max_self(p) : {1n+Nat.max(p, p) == 1n+_ : Nat}
      {==}
