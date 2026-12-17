import Base
import ./component_contract.bend as K
import ./tape_boundary.bend as A
import ./reference_boundary.bend as R

# Type only. Two complete pure observations must exist and be exactly equal.
# Neither the actual observation nor the candidate's outcome is a premise.
def both_complete(actual: Maybe<&2, K.Episode>, expected: Maybe<&2, K.Episode>) -> Type:
  match actual expected:
    case Some{x} Some{y}:
      {x == y : K.Episode}
    case _ _:
      Empty

def OrdinaryNoInspectComponent(
    +initial: K.Seed, +inputs: List<&2, K.Input>,
    -domain: {K.admitted(initial, inputs) == True{} : Bool}) -> Type:
  both_complete(A.candidate_episode(initial, inputs), R.expected_episode(initial, inputs))
