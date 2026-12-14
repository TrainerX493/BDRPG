import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./identity_law.bend as L
import ./frames.bend as F

def together(-A: Type, -B: Type, -P: Type, pair: A & B, body: A -> B -> P) -> P:
  (x, y) = pair
  body(x, y)

# Induct on the remaining entries. Each step supplies both the whole next frame
# (including a refusal's unchanged display) and alignment for the next call.
def advance(entries: List<&2, M.Entry>, +past: List<&2, S.Fact>, -status: M.Status,
    aligned: F.Aligned(S.latest(past), S.display(past))) ->
    {M.advance(entries, F.frame(status, S.latest(past), past)) == S.prefixes(entries, past) : List<&2, M.Observation>}:
  match entries:
    case Nil{}:
      {==}
    case Con{+entry, rest}:
      -state = F.frame(status, S.latest(past), past)
      +current = S.fact(entry, past)
      +prefix = {current <> past : List<&2, S.Fact>}
      -next = F.frame(S.status(current), S.latest(prefix), prefix)
      together({next == M.step(entry, state) : M.Frame}, F.Aligned(S.latest(prefix), S.display(prefix)),
        {M.advance(entries, state) == S.prefixes(entries, past) : List<&2, M.Observation>},
        F.step(entry, past, status, aligned), same => valid =>
        %same : {M.output(_) <> M.advance(rest, _) == S.prefixes(entries, past) : List<&2, M.Observation>}
        %advance(rest, prefix, S.status(current), valid) :
          {M.output(next) <> M.advance(rest, next) == M.output(next) <> _ : List<&2, M.Observation>}
        {==})

def L.diagnostic_identity(entries):
  advance(entries, Nil{}, M.NoPage{}, {==})
