import Base
import ./identity.bend as M
import ./identity_spec.bend as S

law diagnostic_identity:
  for entries: List<&2, M.Entry>
  {M.run(entries) == S.exact(entries) : List<&2, M.Observation>}
