import Base
import ./apply_port.bend as P
import ./apply_subject.bend as M
import ./apply_contract.bend as S

# Pure equality tokens, not desktop inputs or measurements. With a model
# cap of two, one past and one future entry refer to the three issued revisions.
def example_episode(value: Nat) -> P.Episode:
  +offer = {P.HeldOffer{P.MapAddress{1n, 2n}, 3n, 4n, value} : P.Offer}
  initial = {P.Book{11n, 5n, [9n, 5n, 2n], [P.HeightEntry{12n, 11n, 2n, 5n}],
    [P.HeightEntry{11n, 12n, 5n, 9n}], True{}, P.Protected{[1n], [2n]}} : P.Snapshot}
  P.OneOffer{offer, initial, True{}, [11n, 12n], P.Delivered{offer}, Nil{}, 1n}

def EligibleExamples() -> Type:
  +different = example_episode(12n)
  +equal = example_episode(11n)
  Pair(Pair(S.Current(different), Pair(S.Prerequisites(different), (S.EqualHeight(different) -> Empty))),
    Pair(S.Current(equal), Pair(S.Prerequisites(equal), S.EqualHeight(equal))))

# Exact proposed law TYPE only. No value inhabiting this type is declared here.
def WallHeightApply160() -> Type:
  Pair((@episode: P.Episode -> S.A2Conforms(episode, M.evaluate(episode))), EligibleExamples())
