import Base
import ../portal-walk-162/model/domain.bend as D
import ../portal-walk-162/model/subject.bend as P

# A supplied ordered catalog of exactly two stored typed Portal rows.
# This is a separate port, not an extension of the signed PW1 snapshot.
type Catalog is Data:
  TwoPortals{first: D.PortalRecord, second: D.PortalRecord}

# Keep the first full-key hit; try the other stored row only on a miss.
# The named parameter is the result of the unchanged PW1 portal lookup.
def choose(first_hit: Maybe<&2, D.Selected>, second: D.PortalRecord,
    asked: D.TransitionId) -> Maybe<&2, D.Selected>:
  match first_hit:
    case None{}:
      P.portal_at(second, asked)
    case Some{row}:
      Some{row}

def lookup(catalog: Catalog, +asked: D.TransitionId) -> Maybe<&2, D.Selected>:
  TwoPortals{first, second} = catalog
  choose(P.portal_at(first, asked), second, asked)

# Hand actual selected row (or actual miss) to unchanged PW1 settlement.
# Neither a winner nor a landed state is supplied as a premise.
def follow(catalog: Catalog, +asked: D.TransitionId, start: D.State) -> D.Step:
  P.settle(lookup(catalog, asked), D.Transition{asked}, start)
