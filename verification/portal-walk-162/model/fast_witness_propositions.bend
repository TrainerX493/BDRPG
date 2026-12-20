import Base
import ./domain.bend as D
import ./witnesses.bend as W
import ./authored_word_refinement.bend as K

# Internal literal proposition shapes only; no public law or subject result.
def NoBoundaryFastAdmission() -> Type:
  {K.admitted_fast(W.authored()) == True{} : Bool}

def NoBoundaryFastExpectedRoute() -> Type:
  {K.expected_route_fast(W.authored()) == Some{W.expected_trace()} : Maybe<&2, D.Trace>}

def SharedEdgeFastAdmission() -> Type:
  Pair(
    {K.admitted_fast(W.authored_with_edge(D.Opening{})) == True{} : Bool},
    Pair(
      {K.admitted_fast(W.authored_with_edge(D.Wall{})) == False{} : Bool},
      {K.admitted_fast(W.authored_with_edge(D.Door{})) == False{} : Bool}))
