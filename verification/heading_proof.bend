import Base
import ./connections.bend as C
import ./heading_spec.bend as S
import ./heading_law.bend as L
import ./heading_inputs.bend as I
import ./heading_turns.bend as T
import ./heading_sets.bend as P
import ./heading_only.bend as O

def twice(b: Bool, e: {b == True{} : Bool}) -> {b == True{} : Bool} & {b == True{} : Bool}:
  match b:
    case False{}:
      Empty.absurd({False{} == True{} : Bool} & {False{} == True{} : Bool}, T.absurd(e))
    case True{}:
      ({==}, {==})

def options(xs: List<&2, Nat>, r: Nat, m: Nat) -> List<&2, Nat>:
  S.candidates(List.range(32n), xs, r, m)

def fallback(+xs: List<&2, Nat>, +r: Nat, +m: Nat, valid: {C.all_headings(xs) == True{} : Bool},
    bounded: {S.on_compass(r) == True{} : Bool}) ->
    {C.only(C.near(xs, r, m)) == S.continuation(r, False{}, options(xs, r, m)) : Maybe<&2, Nat>}:
  P.unpack(C.all_headings(xs), C.all_headings(xs), {C.only(C.near(xs, r, m)) == S.continuation(r, False{}, options(xs, r, m)) : Maybe<&2, Nat>},
    twice(C.all_headings(xs), valid), v1 => v2 =>
    P.unpack(S.on_compass(r), S.on_compass(r), {C.only(C.near(xs, r, m)) == S.continuation(r, False{}, options(xs, r, m)) : Maybe<&2, Nat>},
      twice(S.on_compass(r), bounded), b1 => b2 =>
      +left = C.near(xs, r, m)
      +right = options(xs, r, m)
      %O.singleton(r, right, O.filter_distinct(List.range(32n), xs, r, m, {==})) : {C.only(left) == _ : Maybe<&2, Nat>}
      O.ext(C.only(left), C.only(right), left, right, {==}, {==},
        k => P.equal(xs, r, m, k, v1, b1),
        k => Equal.sym(Bool, C.member(left, k), C.member(right, k), P.equal(xs, r, m, k, v2, b2)))))

def pick(hit: Bool, xs: List<&2, Nat>, r: Nat, m: Nat, valid: {C.all_headings(xs) == True{} : Bool},
    bounded: {S.on_compass(r) == True{} : Bool}) ->
    {C.choose.pick(xs, r, m, hit) == S.continuation(r, hit, options(xs, r, m)) : Maybe<&2, Nat>}:
  match hit:
    case True{}:
      {==}
    case False{}:
      fallback(xs, r, m, valid, bounded)

def choose(+xs: List<&2, Nat>, +r: Nat, m: Nat, valid: {C.all_headings(xs) == True{} : Bool},
    bounded: {S.on_compass(r) == True{} : Bool}) ->
    {C.choose(xs, r, m) == S.continuation(r, S.offered(xs, r), options(xs, r, m)) : Maybe<&2, Nat>}:
  %I.offered(xs, r) : {C.choose(xs, r, m) == S.continuation(r, _, options(xs, r, m)) : Maybe<&2, Nat>}
  pick(C.member(xs, r), xs, r, m, valid, bounded)

def accept(+h: Nat, +t: C.Int, +m: Nat, +xs: List<&2, Nat>, good: {C.all_headings(h <> xs) == True{} : Bool}) ->
    {C.request_heading(h, t, m, xs) == S.heading_spec(h, t, m, xs) : Maybe<&2, C.HeadingRequest>}:
  P.unpack(C.all_headings(h <> xs), C.all_headings(h <> xs), {C.request_heading(h, t, m, xs) == S.heading_spec(h, t, m, xs) : Maybe<&2, C.HeadingRequest>},
    twice(C.all_headings(h <> xs), good), g1 => g2 =>
    P.unpack(C.heading_ok(h), C.all_headings(xs), {C.request_heading(h, t, m, xs) == S.heading_spec(h, t, m, xs) : Maybe<&2, C.HeadingRequest>},
      P.both(C.heading_ok(h), C.all_headings(xs), g1), start => valid =>
      +r = T.wrap(Nat.add(h, S.residue(t)))
      %I.validity(h <> xs) : {C.request_heading(h, t, m, xs) == S.answer(_, r, m, xs) : Maybe<&2, C.HeadingRequest>}
      %Equal.sym(Bool, C.all_headings(h <> xs), True{}, g2) :
        {C.request_heading.check(h, t, m, xs, _) == S.answer(_, r, m, xs) : Maybe<&2, C.HeadingRequest>}
      %Equal.sym(Nat, C.turn(h, t), r, T.turn(h, t)) :
        {Some{C.HeadingRequest{_, C.choose(xs, _, m)}} == S.answer(True{}, r, m, xs) : Maybe<&2, C.HeadingRequest>}
      Equal.cong(Maybe<&2, Nat>, Maybe<&2, C.HeadingRequest>, choice => Some{C.HeadingRequest{r, choice}},
        C.choose(xs, r, m), S.continuation(r, S.offered(xs, r), options(xs, r, m)),
        choose(xs, r, m, valid, T.wrap_bound(Nat.add(h, S.residue(t)))))))

def dispatch(ok: Bool, h: Nat, t: C.Int, m: Nat, xs: List<&2, Nat>, e: {C.all_headings(h <> xs) == ok : Bool}) ->
    {C.request_heading(h, t, m, xs) == S.heading_spec(h, t, m, xs) : Maybe<&2, C.HeadingRequest>}:
  match ok:
    case False{}:
      I.reject(h, t, m, xs, e)
    case True{}:
      accept(h, t, m, xs, e)

def request(+h: Nat, t: C.Int, m: Nat, +xs: List<&2, Nat>) ->
    {C.request_heading(h, t, m, xs) == S.heading_spec(h, t, m, xs) : Maybe<&2, C.HeadingRequest>}:
  dispatch(C.all_headings(h <> xs), h, t, m, xs, {==})

def L.heading_request_equivalence(h, t, limit, exits):
  request(h, t, limit, exits)
