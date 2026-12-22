import Base
import ../connections.bend as C
import ../ordinary-default-162/policy.bend as P
import ./statements.bend as L

# Arithmetic for symbolic positive rises, never bounded fixture expansion.
def add_zero(n: Nat) -> {Nat.add(n, 0n) == n : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def gap_diag(n: Nat) -> {C.gap(n, n) == 0n : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      gap_diag(p)

# Coordinates, orientation, identities and mark ordinal are fixed.
# The only unresolved equality in a high-facing-wall self lookup is
# the symbolic elevation distance, so prove it independently.
def high_hit(+r: Nat) ->
    {C.face_on.hit(L.plan(r, L.HighFace{}), 2n, C.South{}, C.edge(L.high(r), C.South{})) ==
      True{} : Bool}:
  Equal.cong(Nat, Bool, n => Bool.and(Nat.is_eq(n, 0n), True{}),
    C.gap(1n+r, 1n+r), 0n, gap_diag(1n+r))

def high_mark(+r: Nat) ->
    {L.upper_read(r, L.HighFace{}) == Some{C.PlacedFace{C.Wall{}, 1n}} : Maybe<&2, C.PlacedFace>}:
  Equal.cong(Bool, Maybe<&2, C.PlacedFace>,
    hit => C.face_on.pick(C.PlacedFace{C.Wall{}, 1n}, hit, None{}),
    C.face_on.hit(L.plan(r, L.HighFace{}), 2n, C.South{}, C.edge(L.high(r), C.South{})),
    True{}, high_hit(r))

def marks(+r: Nat, w: L.MarkCase) -> L.MarkDuty(r, w):
  match w:
    case L.Clear{}:
      ({==}, {==})
    case L.LowFace{}:
      ({==}, {==})
    case L.HighFace{}:
      ({==}, high_mark(r))
    case L.LowFar{}:
      ({==}, {==})
    case L.HighFar{}:
      ({==}, {==})

# The model's actual validity check is part of the conclusion for every
# constructed input, rather than a premise that excludes hard cases.
def admitted(-r: Nat, w: L.MarkCase) -> {C.valid(L.plan(r, w)) == True{} : Bool}:
  match w:
    case L.Clear{}:
      {==}
    case L.LowFace{}:
      {==}
    case L.HighFace{}:
      {==}
    case L.LowFar{}:
      {==}
    case L.HighFar{}:
      {==}

def ordered_face(w: L.MarkCase) ->
    {C.crossing.faces(L.lower_expected(w), L.upper_expected(w), True{}) ==
      L.passage_expected(w) : Maybe<&2, C.Crossing>}:
  match w:
    case L.Clear{}:
      {==}
    case L.LowFace{}:
      {==}
    case L.HighFace{}:
      {==}
    case L.LowFar{}:
      {==}
    case L.HighFar{}:
      {==}

# Transport actual facing mark reads into the actual crossing classifier.
# Reversing the query swaps the two reads AND the order selector.
def face_result_parts(+r: Nat, +w: L.MarkCase, pair: L.MarkDuty(r, w)) ->
    {C.crossing.faces(L.lower_read(r, w), L.upper_read(r, w), True{}) ==
      L.passage_expected(w) : Maybe<&2, C.Crossing>}:
  (lo, hi) = pair
  Equal.trans(Maybe<&2, C.Crossing>,
    C.crossing.faces(L.lower_read(r, w), L.upper_read(r, w), True{}),
    C.crossing.faces(L.lower_expected(w), L.upper_read(r, w), True{}),
    L.passage_expected(w),
    Equal.cong(Maybe<&2, C.PlacedFace>, Maybe<&2, C.Crossing>,
      f => C.crossing.faces(f, L.upper_read(r, w), True{}),
      L.lower_read(r, w), L.lower_expected(w), lo),
    Equal.trans(Maybe<&2, C.Crossing>,
      C.crossing.faces(L.lower_expected(w), L.upper_read(r, w), True{}),
      C.crossing.faces(L.lower_expected(w), L.upper_expected(w), True{}),
      L.passage_expected(w),
      Equal.cong(Maybe<&2, C.PlacedFace>, Maybe<&2, C.Crossing>,
        f => C.crossing.faces(L.lower_expected(w), f, True{}),
        L.upper_read(r, w), L.upper_expected(w), hi),
      ordered_face(w)))

def face_result(+r: Nat, +w: L.MarkCase) ->
    {C.crossing.faces(L.lower_read(r, w), L.upper_read(r, w), True{}) ==
      L.passage_expected(w) : Maybe<&2, C.Crossing>}:
  face_result_parts(r, w, marks(r, w))

# Factor threshold decision before touching wall reduction; no arbitrary
# clearance assumption. Both literal cardinal directions use the same
# ordered faces (the ascending selector is True, descending False).
def up_gate(+r: Nat, +w: L.MarkCase, ok: Bool) ->
    {C.crossing.side(L.plan(r, w), L.low(), L.high(r), Some{C.North{}}, ok) ==
      Bool.pick(Maybe<&2, C.Crossing>, ok, L.passage_expected(w), None{}) : Maybe<&2, C.Crossing>}:
  match ok:
    case False{}:
      {==}
    case True{}:
      face_result(r, w)

def down_gate(+r: Nat, +w: L.MarkCase, ok: Bool) ->
    {C.crossing.side(L.plan(r, w), L.high(r), L.low(), Some{C.South{}}, ok) ==
      Bool.pick(Maybe<&2, C.Crossing>, ok, L.passage_expected(w), None{}) : Maybe<&2, C.Crossing>}:
  match ok:
    case False{}:
      {==}
    case True{}:
      face_result(r, w)

def uphill(+r: Nat, +w: L.MarkCase) ->
    {C.crossing(L.plan(r, w), L.low(), L.high(r)) == L.expected(r, w) : Maybe<&2, C.Crossing>}:
  up_gate(r, w, Nat.is_le(1n+r, 70n))

def down_bound(+r: Nat) ->
    {C.matches(P.ordinary_default_reach(), C.Pos{1n+r}, C.Pos{0n}) ==
      Nat.is_le(1n+r, 70n) : Bool}:
  Equal.cong(Nat, Bool, d => Nat.is_le(d, 70n),
    Nat.add(1n+r, 0n), 1n+r, add_zero(1n+r))

def downhill(+r: Nat, +w: L.MarkCase) ->
    {C.crossing(L.plan(r, w), L.high(r), L.low()) == L.expected(r, w) : Maybe<&2, C.Crossing>}:
  Equal.trans(Maybe<&2, C.Crossing>,
    C.crossing(L.plan(r, w), L.high(r), L.low()),
    C.crossing.side(L.plan(r, w), L.high(r), L.low(), Some{C.South{}}, Nat.is_le(1n+r, 70n)),
    L.expected(r, w),
    Equal.cong(Bool, Maybe<&2, C.Crossing>,
      ok => C.crossing.side(L.plan(r, w), L.high(r), L.low(), Some{C.South{}}, ok),
      C.matches(P.ordinary_default_reach(), C.Pos{1n+r}, C.Pos{0n}),
      Nat.is_le(1n+r, 70n), down_bound(r)),
    down_gate(r, w, Nat.is_le(1n+r, 70n)))

def checked(+r: Nat, +w: L.MarkCase) -> L.CrossingDuty(r, w, L.expected(r, w)):
  (admitted(r, w), (uphill(r, w), downhill(r, w)))

def L.facing_marks(extra, choice):
  marks(extra, choice)

def L.reciprocal_classification(extra, choice):
  checked(extra, choice)

def L.boundary_witnesses():
  (checked(69n, L.Clear{}),
    (checked(70n, L.Clear{}),
      (checked(69n, L.LowFace{}),
        (checked(69n, L.HighFace{}),
          (checked(69n, L.LowFar{}), checked(69n, L.HighFar{}))))))
