import Base
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_point.bend as P

def first_semantic_observation() -> {A.point_equal(S.first_centre(W.pair()), W.absolute_start()) == True{} : Bool}:
  {==}

def last_semantic_observation() -> {A.point_equal(S.last_centre(W.pair()), W.absolute_end()) == True{} : Bool}:
  {==}

def first_interval_observation() -> {A.point_equal(I.start(W.pair()), W.absolute_start()) == True{} : Bool}:
  {==}

def last_interval_observation() -> {A.point_equal(I.destination(W.pair()), W.absolute_end()) == True{} : Bool}:
  {==}

def exact_absolute_centres() -> F.AbsoluteCentreWitness():
  (P.point_sound(S.first_centre(W.pair()), W.absolute_start(), first_semantic_observation()),
   (P.point_sound(S.last_centre(W.pair()), W.absolute_end(), last_semantic_observation()),
    (P.point_sound(I.start(W.pair()), W.absolute_start(), first_interval_observation()),
     P.point_sound(I.destination(W.pair()), W.absolute_end(), last_interval_observation()))))
