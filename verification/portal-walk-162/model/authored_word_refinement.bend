import Base
import ./prior_r3/port.bend as P
import ./domain.bend as D
import ./reference.bend as R
import ./word_geometry.bend as N

def side_pair_fast(+a: D.Floor, +b: D.Floor) -> Bool:
  R.same_level(a, b) && N.unit_words(D.site(a), D.site(b))

def ordinary_pair_fast(a: D.Floor, b: D.Floor, edge: D.SharedEdge) -> Bool:
  side_pair_fast(a, b) && R.ordinary_edge(edge)

def admitted_fast(m: D.Snapshot) -> Bool:
  D.AuthoredMap{+a, +b, +c, D.AuthoredPortal{_, from, to}, edge} = m
  R.distinct_tiles(a, b, c) &&
    Bool.not(R.same_level(a, b)) && ordinary_pair_fast(b, c, edge) &&
    N.far_words(D.site(a), D.site(b)) &&
    N.far_words(D.site(a), D.site(c)) &&
    P.same_tile(from, D.tile(a)) && P.same_tile(to, D.tile(b))

def expected_route_fast(m: D.Snapshot) -> Maybe<&2, D.Trace>:
  D.AuthoredMap{_, +b, +c, jump, edge} = m
  R.expected_if(ordinary_pair_fast(b, c, edge), b, c, jump)
