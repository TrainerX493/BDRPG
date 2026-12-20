import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ./common.bend as O
import ./admission.bend as D
import ./proof-step-invariants.bend as I
import ./proof-paired-histories.bend as H
import ./proof-issuance-bound.bend as F
import ./proof-seed-roster.bend as Seed
import ./proof-roster-view.bend as View
import ./proof-roster-policy.bend as Policy

def SetFacts(-owner: Bool, -bounds: Bool, -rest: Bool) -> Type:
  Pair({owner == True{} : Bool}, Pair({bounds == True{} : Bool}, {rest == True{} : Bool}))

def set_facts(+owner: Bool, +initial: Bool, +bounds: Bool, -rest: Bool,
    ok: {Bool.and(owner, Bool.and(initial, Bool.and(bounds, rest))) == True{} : Bool}) ->
    SetFacts(owner, bounds, rest):
  match owner initial bounds:
    case True{} True{} True{}:
      ({==}, ({==}, ok))
    case False{} _ _:
      I.bool_clash(SetFacts(owner, bounds, rest), ok)
    case True{} False{} _:
      I.bool_clash(SetFacts(owner, bounds, rest), ok)
    case True{} True{} False{}:
      I.bool_clash(SetFacts(owner, bounds, rest), ok)

def consume_facts(-owner: Bool, -bounds: Bool, -rest: Bool, -P: Type,
    facts: SetFacts(owner, bounds, rest),
    go: {owner == True{} : Bool} -> {bounds == True{} : Bool} -> {rest == True{} : Bool} -> P) -> P:
  (one, (two, three)) = facts
  go(one, two, three)

def consume_rest(-absent: Bool, -tail: Bool, -P: Type,
    facts: Pair({absent == True{} : Bool}, {tail == True{} : Bool}),
    go: {absent == True{} : Bool} -> {tail == True{} : Bool} -> P) -> P:
  (one, two) = facts
  go(one, two)

def both_yes(+a: Bool, -b: Bool, left: {a == True{} : Bool}, right: {b == True{} : Bool}) ->
    {Bool.and(a, b) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(a, b), b, True{},
    Equal.cong(Bool, Bool, x => Bool.and(x, b), a, True{}, left), right)

def split_yes(+a: Bool, -b: Bool, both: {Bool.and(a, b) == True{} : Bool}) ->
    Pair({a == True{} : Bool}, {b == True{} : Bool}):
  match a:
    case True{}:
      ({==}, both)
    case False{}:
      I.bool_clash(Pair({a == True{} : Bool}, {b == True{} : Bool}), both)

def remainder_is_valid(+d: U32, +h: U32, +k: Nat, +tail: List<&2, K.SeedMap>,
    good: {K.valid_roster(K.InitMap{k, d, h} <> tail) == True{} : Bool}) ->
    Pair({Bool.not(K.known(tail, k)) == True{} : Bool}, {K.valid_roster(tail) == True{} : Bool}):
  +positive = U32.is_lt(0, d)
  +below = U32.is_lt(d, h)
  +upper = U32.is_le(h, 100000)
  +absent = Bool.not(K.known(tail, k))
  -rest = K.valid_roster(tail)
  -end = Bool.and(absent, rest)
  split_yes(absent, rest, F.and_last(upper, end,
    F.and_last(below, Bool.and(upper, end),
      F.and_last(positive, Bool.and(below, Bool.and(upper, end)), good))))

def SeedPolicies(-seeds: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {Policy.policies_of(Seed.paired_seeds(seeds, sets)) == sets : List<&2, O.AllowedMap>}

def policies_from_valid_seeds(+seeds: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    ok: {D.valid_sets(seeds, sets) == True{} : Bool}) -> SeedPolicies(seeds, sets):
  match seeds sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedPolicies(seeds, sets), ok)
    case _ <> _ Nil{}:
      I.bool_clash(SeedPolicies(seeds, sets), ok)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      -left = Policy.policies_of(Seed.paired_seeds(tail, rest))
      +same_owner = Nat.is_eq(k, owner)
      +allowed = D.valid_values(vals, d)
      -shape = D.valid_sets(tail, rest)
      consume_facts(same_owner, allowed, shape, SeedPolicies(seeds, sets),
        set_facts(same_owner, D.has_height(vals, h), allowed, shape, ok),
        same => _ => others => Equal.trans(List<&2, O.AllowedMap>, O.Allowed{k, vals} <> left,
          O.Allowed{k, vals} <> rest, O.Allowed{owner, vals} <> rest,
          Equal.cong(List<&2, O.AllowedMap>, List<&2, O.AllowedMap>, rows => O.Allowed{k, vals} <> rows,
            left, rest, policies_from_valid_seeds(tail, rest, others)),
          Equal.cong(Nat, List<&2, O.AllowedMap>, key => O.Allowed{key, vals} <> rest,
            k, owner, F.natEqSound(k, owner, same))))


def SeedBounds(-seeds: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {Policy.heights_ok(Seed.paired_seeds(seeds, sets)) == True{} : Bool}

def bounds_from_valid_seeds(+seeds: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    ok: {D.valid_sets(seeds, sets) == True{} : Bool}) -> SeedBounds(seeds, sets):
  match seeds sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedBounds(seeds, sets), ok)
    case _ <> _ Nil{}:
      I.bool_clash(SeedBounds(seeds, sets), ok)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      +bounded = D.valid_values(vals, d)
      +same_owner = Nat.is_eq(k, owner)
      -shape = D.valid_sets(tail, rest)
      consume_facts(same_owner, bounded, shape, SeedBounds(seeds, sets),
        set_facts(same_owner, D.has_height(vals, h), bounded, shape, ok),
        _ => head => others => both_yes(bounded, Policy.heights_ok(Seed.paired_seeds(tail, rest)), head,
          bounds_from_valid_seeds(tail, rest, others)))


def SeedKnown(-seeds: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>, -key: Nat) -> Type:
  {View.known(Seed.paired_seeds(seeds, sets), key) == K.known(seeds, key) : Bool}

def known_from_valid_seeds(+seeds: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>, +key: Nat,
    ok: {D.valid_sets(seeds, sets) == True{} : Bool}) -> SeedKnown(seeds, sets, key):
  match seeds sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedKnown(seeds, sets, key), ok)
    case _ <> _ Nil{}:
      I.bool_clash(SeedKnown(seeds, sets, key), ok)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      -hit = Nat.is_eq(k, key)
      Equal.cong(Bool, Bool, bit => Bool.or(hit, bit), View.known(Seed.paired_seeds(tail, rest), key),
        K.known(tail, key), known_from_valid_seeds(tail, rest, key,
          Seed.tail_is_valid(Nat.is_eq(k, owner), D.has_height(vals, h), D.valid_values(vals, d),
            D.valid_sets(tail, rest), ok)))

def SeedUnique(-seeds: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {View.unique(Seed.paired_seeds(seeds, sets)) == True{} : Bool}

def not_known_in_paired_tail(+tail: List<&2, K.SeedMap>, +rest: List<&2, O.AllowedMap>, +key: Nat,
    ok: {D.valid_sets(tail, rest) == True{} : Bool}, absent: {Bool.not(K.known(tail, key)) == True{} : Bool}) ->
    {Bool.not(View.known(Seed.paired_seeds(tail, rest), key)) == True{} : Bool}:
  -left = View.known(Seed.paired_seeds(tail, rest), key)
  -right = K.known(tail, key)
  Equal.trans(Bool, Bool.not(left), Bool.not(right), True{},
    Equal.cong(Bool, Bool, Bool.not, left, right, known_from_valid_seeds(tail, rest, key, ok)), absent)

def unique_from_valid_seeds(+seeds: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    ok: {D.valid_sets(seeds, sets) == True{} : Bool},
    roster: {K.valid_roster(seeds) == True{} : Bool}) -> SeedUnique(seeds, sets):
  match seeds sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedUnique(seeds, sets), ok)
    case _ <> _ Nil{}:
      I.bool_clash(SeedUnique(seeds, sets), ok)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      +shape = D.valid_sets(tail, rest)
      -next = Seed.paired_seeds(tail, rest)
      consume_rest(Bool.not(K.known(tail, k)), K.valid_roster(tail), SeedUnique(seeds, sets),
        remainder_is_valid(d, h, k, tail, roster),
        absent => later => H.use_repeat({shape == True{} : Bool}, SeedUnique(seeds, sets),
          for_known => for_unique => both_yes(Bool.not(View.known(Seed.paired_seeds(tail, rest), k)),
            View.unique(next), not_known_in_paired_tail(tail, rest, k, for_known, absent),
            unique_from_valid_seeds(tail, rest, for_unique, later)),
          H.duplicate_bit_equality(shape, True{},
            Seed.tail_is_valid(Nat.is_eq(k, owner), D.has_height(vals, h), D.valid_values(vals, d), shape, ok))))
