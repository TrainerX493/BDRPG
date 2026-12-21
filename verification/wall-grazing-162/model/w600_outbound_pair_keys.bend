import Base
import ./subject.bend as M
import ./proof_support_nat.bend as N

# Match the outbound key that M.run builds from the two actual floors.
def scene_outbound_key(s: M.Scene) -> M.Key:
  M.Scene{_, a, b, _, _, _, _, _} = s
  M.Neighbor{M.id_of(a), M.id_of(b)}

# Match the pair of comparisons passed by the true branch of follow_when
# to follow_key: the false branch and actual traversal are out of scope.
def forward_matches(s: M.Scene, key: M.Key) -> Bool:
  M.Scene{_, a, b, _, _, _, _, _} = s
  M.pair_key(M.id_of(a), M.id_of(b), key)

def reverse_matches(s: M.Scene, key: M.Key) -> Bool:
  M.Scene{_, a, b, _, _, _, _, _} = s
  M.pair_key(M.id_of(b), M.id_of(a), key)

def w600_outbound_key_identity() ->
    {scene_outbound_key(M.fixture(M.W600{})) == M.Neighbor{23n, 61n} : M.Key}:
  {==}

def w600_outbound_matches_forward() ->
    {forward_matches(M.fixture(M.W600{}), scene_outbound_key(M.fixture(M.W600{}))) == True{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(23n, 23n), True{}, N.eq_refl(23n)) :
    {_ && Nat.is_eq(61n, 61n) == True{} : Bool}
  N.eq_refl(61n)

def w600_reverse_first_id_differs() -> {Nat.is_eq(61n, 23n) == False{} : Bool}:
  {==}

def w600_outbound_does_not_match_reverse() ->
    {reverse_matches(M.fixture(M.W600{}), scene_outbound_key(M.fixture(M.W600{}))) == False{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(61n, 23n), False{}, w600_reverse_first_id_differs()) :
    {_ && Nat.is_eq(23n, 61n) == False{} : Bool}
  {==}

def w600_outbound_matches_forward_literal() ->
    {forward_matches(M.fixture(M.W600{}), M.Neighbor{23n, 61n}) == True{} : Bool}:
  Equal.trans(Bool, forward_matches(M.fixture(M.W600{}), M.Neighbor{23n, 61n}),
    forward_matches(M.fixture(M.W600{}), scene_outbound_key(M.fixture(M.W600{}))), True{},
    Equal.cong(M.Key, Bool, key => forward_matches(M.fixture(M.W600{}), key),
      M.Neighbor{23n, 61n}, scene_outbound_key(M.fixture(M.W600{})),
      Equal.sym(M.Key, scene_outbound_key(M.fixture(M.W600{})), M.Neighbor{23n, 61n},
        w600_outbound_key_identity())),
    w600_outbound_matches_forward())
