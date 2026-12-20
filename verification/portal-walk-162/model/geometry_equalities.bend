import Base
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./word_geometry.bend as N

# Open auxiliary declarations. Every word pattern is a valid biased axis.
law decoded_distance_one_matches_word_unit:
  for p: P.Site
  for q: P.Site
  {Nat.is_eq(A.cell_distance(p, q), 1n) == N.unit_words(p, q) : Bool}

law decoded_distance_gt_one_matches_word_far:
  for p: P.Site
  for q: P.Site
  {Nat.is_gt(A.cell_distance(p, q), 1n) == N.far_words(p, q) : Bool}
