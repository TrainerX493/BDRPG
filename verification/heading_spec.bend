import Base
import ./connections.bend as C

# Neg{n} represents -(n+1), whose residue is 31 - (n mod 32).
def residue(t: C.Int) -> Nat:
  match t:
    case C.Pos{n}:
      Nat.mod(n, 32n)
    case C.Neg{n}:
      Nat.sub(31n, Nat.mod(n, 32n))

def clockwise(a: Nat, b: Nat) -> Nat:
  Nat.mod(Nat.sub(32n+b, a), 32n)

def offered(exits: List<&2, Nat>, h: Nat) -> Bool:
  List.contains(~Nat, ~Nat.is_eq, exits, h)

# Search the compass once, so duplicate exits cannot make a choice ambiguous.
def candidates(compass: List<&2, Nat>, +exits: List<&2, Nat>, +r: Nat, +limit: Nat) -> List<&2, Nat>:
  match compass:
    case Nil{}:
      Nil{}
    case Con{+h, rest}:
      close = Nat.is_le(clockwise(r, h), limit) || Nat.is_le(clockwise(h, r), limit)
      List.filter.put(Nat, h, candidates(rest, exits, r, limit), close && offered(exits, h))

def continuation(r: Nat, exact: Bool, options: List<&2, Nat>) -> Maybe<&2, Nat>:
  match exact options:
    case True{} _:
      Some{r}
    case False{} Con{h, Nil{}}:
      Some{h}
    case _ _:
      None{}

def answer(ok: Bool, +r: Nat, limit: Nat, +exits: List<&2, Nat>) -> Maybe<&2, C.HeadingRequest>:
  match ok:
    case False{}:
      None{}
    case True{}:
      choice = continuation(r, offered(exits, r), candidates(List.range(32n), exits, r, limit))
      Some{C.HeadingRequest{r, choice}}

def on_compass(h: Nat) -> Bool:
  Nat.is_le(h, 31n)

def heading_spec(+h: Nat, t: C.Int, limit: Nat, +exits: List<&2, Nat>) -> Maybe<&2, C.HeadingRequest>:
  ok = List.all(~&2, ~Nat, ~on_compass, h <> exits)
  answer(ok, Nat.mod(Nat.add(h, residue(t)), 32n), limit, exits)
