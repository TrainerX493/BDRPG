import Base
import ./contact.bend as M
import ./contact_spec.bend as S

law first_contact_equivalence:
  for body: M.Body
  for scene: List<&2, M.Solid>
  for q: M.Query
  {M.first(body, scene, q) == S.exact(body, scene, q) : M.Answer}
