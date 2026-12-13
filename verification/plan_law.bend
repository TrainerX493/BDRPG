import Base
import ./connections.bend as C
import ./plan_spec.bend as S

# The typed result of the parity adapter's plan query, before printing.
def result(p: C.Plan, ok: Bool) -> Maybe<&2, List<&2, C.Connection>>:
  match ok:
    case False{}:
      None{}
    case True{}:
      Some{C.connections(p)}

def compile_plan(+p: C.Plan) -> Maybe<&2, List<&2, C.Connection>>:
  result(p, C.valid(p))

law plan_compilation_equivalence:
  for p: C.Plan
  {compile_plan(p) == S.plan_spec(p) : Maybe<&2, List<&2, C.Connection>>}
