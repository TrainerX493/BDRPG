import Base
import ./authored_equalities.bend as L
import ./geometry_equalities.bend as G
import ./full_geometry_proof.bend as F
import ./authored_congruence.bend as H
import ./domain.bend as D

# Load the exact corrected geometry closure through F; G names the shared
# canonical declarations, including the unchanged imported unit proof.
def L.original_entire_expected_route_matches_word_expected_route(m):
  match m:
    case D.AuthoredMap{a, +b, +c, jump, edge}:
      H.lift_authored_expected_route(a, b, c, jump, edge,
        G.decoded_distance_one_matches_word_unit(D.site(b), D.site(c)))

# Destructure once; reuse these very fields for the same authored snapshot
# and for the three exact ordered site equalities consumed by the lift.
def L.original_authored_admission_matches_word_admission(m):
  match m:
    case D.AuthoredMap{+a, +b, +c, +jump, +edge}:
      H.lift_authored_admission(a, b, c, jump, edge,
        G.decoded_distance_one_matches_word_unit(D.site(b), D.site(c)),
        G.decoded_distance_gt_one_matches_word_far(D.site(a), D.site(b)),
        G.decoded_distance_gt_one_matches_word_far(D.site(a), D.site(c)))
