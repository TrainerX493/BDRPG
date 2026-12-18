import Base
import ./approved/wall_height_apply_160.bend as L
import ./decision.bend as D
import ./outcomes.bend as O

def eligible_examples() -> L.EligibleExamples():
  ((({==}, {==}), (({==}, Inr{Inl{{==}}}), D.nat_decision(12n, 11n))),
    (({==}, {==}), (({==}, Inl{{==}}), {==})))

# Exactly the owner-approved B3 Type, including both positive input witnesses.
law wall_height_apply_160:
  L.WallHeightApply160()

def wall_height_apply_160():
  (O.prove_episode, eligible_examples())
