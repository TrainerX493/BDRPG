import Base

# Exact, abstract, single-leg contact observations. The slot is the
# stable input-solid ordinal, NOT the ordinal of this visit.
type Key is Data:
  ContactKey{entry: Nat, slot: Nat}

type Observation is Data:
  Miss{}
  Hit{key: Key}

# Strict improvement: entry distance first, original slot second.
# On identical keys retaining the old observation is immaterial.
def better(candidate: Key, incumbent: Key) -> Bool:
  ContactKey{+d, j} = candidate
  ContactKey{+e, i} = incumbent
  Bool.or(Nat.is_lt(d, e), Bool.and(Nat.is_eq(d, e), Nat.is_lt(j, i)))

def offer(old: Observation, new: Observation) -> Observation:
  match old new:
    case Miss{} Miss{}:
      Miss{}
    case Miss{} Hit{k}:
      Hit{k}
    case Hit{k} Miss{}:
      Hit{k}
    case Hit{+a} Hit{+b}:
      Bool.pick(Observation, better(b, a), Hit{b}, Hit{a})

# Visit order is supplied by the caller. No sorting, deduplication,
# expected winner, geometry, or index-coverage calculation here.
def scan_from(visits: List<&2, Observation>, acc: Observation) -> Observation:
  match visits:
    case Nil{}:
      acc
    case Con{visit, rest}:
      scan_from(rest, offer(acc, visit))

def select(visits: List<&2, Observation>) -> Observation:
  scan_from(visits, Miss{})
