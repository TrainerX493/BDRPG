import Base
import ./port.bend as K
import ./admission.bend as D
import ./subject.bend as S
import ./reference.bend as R

# Declaration only. The subject computes a concrete episode; it cannot
# satisfy this equality by returning the same absence as the reference.
def MixedTypedTwoMapHistory(
    +profile: K.Profile, +initial: K.MapKey, +inputs: List<&2, K.Request>,
    -domain: {D.admitted(profile, initial, inputs) == True{} : Bool}) -> Type:
  {Some{S.actual_episode(profile, initial, inputs)} ==
    R.expected_episode(profile, initial, inputs) : Maybe<&2, K.Episode>}
