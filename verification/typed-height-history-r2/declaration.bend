import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ./common.bend as O
import ./admission.bend as D
import ./composition.bend as S
import ./reference.bend as R

# A missing observation on either side is never agreement.
def complete(left: Maybe<&2, O.Episode>, right: Maybe<&2, O.Episode>) -> Type:
  match left right:
    case Some{actual} Some{expected}:
      {actual == expected : O.Episode}
    case _ _:
      Empty

# Declaration only. The sole premise is the independently admitted input domain.
def SharedTypedHeightHistory(
    +seed: K.Seed, +allowed: List<&2, O.AllowedMap>, +inputs: List<&2, K.Input>,
    -domain: {D.admitted(seed, allowed, inputs) == True{} : Bool}) -> Type:
  complete(S.episode(seed, allowed, inputs), R.episode(seed, inputs))
