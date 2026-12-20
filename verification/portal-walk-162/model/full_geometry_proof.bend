import Base
import ./geometry_equalities.bend as L
import ./unit_equivalence_proof.bend as U
import ./zero_far_transport.bend as Z
import ./prior_r3/port.bend as P

# The imported U module supplies the sole unchanged implementation of
# L.decoded_distance_one_matches_word_unit. Pass that exact root at p,q.
def L.decoded_distance_gt_one_matches_word_far(p, q):
  match p q:
    case P.Site{+x, +z} P.Site{+u, +v}:
      Z.decoded_far_transport_given_unit(P.Site{x, z}, P.Site{u, v},
        L.decoded_distance_one_matches_word_unit(P.Site{x, z}, P.Site{u, v}))
