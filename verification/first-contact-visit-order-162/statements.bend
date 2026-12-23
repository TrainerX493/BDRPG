import Base
import ./subject.bend as S

# Independent recursive lexicographic order. A miss is equivalent to
# infinity for this order. This definition does not call the chooser.
def key_le(d: Nat, e: Nat, j: Nat, i: Nat) -> Bool:
  match d e:
    case 0n 0n:
      Nat.is_le(j, i)
    case 0n 1n+_:
      True{}
    case 1n+_ 0n:
      False{}
    case 1n+p 1n+q:
      key_le(p, q, j, i)

def at_most(a: S.Observation, b: S.Observation) -> Bool:
  match a b:
    case S.Miss{} S.Miss{}:
      True{}
    case S.Miss{} S.Hit{_}:
      False{}
    case S.Hit{_} S.Miss{}:
      True{}
    case S.Hit{S.ContactKey{d, j}} S.Hit{S.ContactKey{e, i}}:
      key_le(d, e, j, i)

# A witness of exact membership, not a count, scan output or Boolean
# comparison of selected winners. The equalities bind complete pairs.
def Occurs(-v: S.Observation, visits: List<&2, S.Observation>) -> Type:
  match visits:
    case Nil{}:
      Empty
    case Con{head, rest}:
      Or({v == head : S.Observation}, Occurs(v, rest))

def HasHit(-key: S.Key, visits: List<&2, S.Observation>) -> Type:
  Occurs(S.Hit{key}, visits)

# Unconditional soundness: a returned hit must be in the stream.
# A miss needs no presence witness; its lower-bound condition below
# is impossible if even one actual hit occurred.
def Present(visits: List<&2, S.Observation>, chosen: S.Observation) -> Type:
  match chosen:
    case S.Miss{}:
      Unit
    case S.Hit{key}:
      HasHit(key, visits)

def LowerAll(-chosen: S.Observation, visits: List<&2, S.Observation>) -> Type:
  match visits:
    case Nil{}:
      Unit
    case Con{head, rest}:
      Pair({at_most(chosen, head) == True{} : Bool}, LowerAll(chosen, rest))

def Minimum(-visits: List<&2, S.Observation>, -chosen: S.Observation) -> Type:
  Pair(Present(visits, chosen), LowerAll(chosen, visits))

# Only the admitted exact-hit set is assumed equal in both directions.
# Multiplicity, miss records, order, length, or a selected winner are
# NOT included in this precondition.
def SameHits(-a: List<&2, S.Observation>, -b: List<&2, S.Observation>) -> Type:
  Pair((@key: S.Key -> HasHit(key, a) -> HasHit(key, b)),
       (@key: S.Key -> HasHit(key, b) -> HasHit(key, a)))

# All finite visit streams, including no-hit and arbitrary duplicates.
law selector_minimum:
  for visits: List<&2, S.Observation>
  Minimum(visits, S.select(visits))

# Same admitted hit set implies the exact same observation. This says
# nothing about how either stream was formed or whether it is complete.
law same_hits_same_selection:
  for a: List<&2, S.Observation>
  for b: List<&2, S.Observation>
  for same: SameHits(a, b)
  {S.select(a) == S.select(b) : S.Observation}

# Concrete independent obligations: input literal pairs and output
# constructor do not read the declared subject's own expectations.
law exact_tie_in_both_visit_orders:
  Pair(
    {S.select([S.Hit{S.ContactKey{5n, 3n}}, S.Miss{}, S.Hit{S.ContactKey{5n, 0n}}, S.Hit{S.ContactKey{5n, 3n}}]) ==
      S.Hit{S.ContactKey{5n, 0n}} : S.Observation},
    {S.select([S.Hit{S.ContactKey{5n, 0n}}, S.Hit{S.ContactKey{5n, 3n}}, S.Hit{S.ContactKey{5n, 0n}}]) ==
      S.Hit{S.ContactKey{5n, 0n}} : S.Observation})

law strictly_earlier_beats_lower_slot:
  Pair(
    {S.select([S.Hit{S.ContactKey{5n, 0n}}, S.Hit{S.ContactKey{4n, 9n}}]) ==
      S.Hit{S.ContactKey{4n, 9n}} : S.Observation},
    {S.select([S.Hit{S.ContactKey{4n, 9n}}, S.Hit{S.ContactKey{5n, 0n}}, S.Hit{S.ContactKey{5n, 1n}}]) ==
      S.Hit{S.ContactKey{4n, 9n}} : S.Observation})

law misses_and_zero_entry:
  Pair(
    {S.select([]) == S.Miss{} : S.Observation},
    Pair(
      {S.select([S.Miss{}, S.Miss{}]) == S.Miss{} : S.Observation},
      {S.select([S.Miss{}, S.Hit{S.ContactKey{0n, 2n}}, S.Miss{}, S.Hit{S.ContactKey{0n, 2n}}]) ==
        S.Hit{S.ContactKey{0n, 2n}} : S.Observation}))

# The same-hit premise is substantial: omit a real earlier hit and the
# independently expected selected key changes.
law unequal_coverage_can_change_winner:
  Pair(
    {S.select([S.Hit{S.ContactKey{4n, 9n}}, S.Hit{S.ContactKey{5n, 0n}}]) ==
      S.Hit{S.ContactKey{4n, 9n}} : S.Observation},
    {S.select([S.Hit{S.ContactKey{5n, 0n}}]) ==
      S.Hit{S.ContactKey{5n, 0n}} : S.Observation})
