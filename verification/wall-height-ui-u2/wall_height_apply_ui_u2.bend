import Base
import ./ui_port.bend as P
import ./b3_projection.bend as X
import ./ui_subject.bend as M
import ./ui_contract.bend as C
import ./ui_witnesses.bend as W

# Type only. No theorem inhabitant or executable entry point is declared.
def WallHeightApplyUiU2() -> Type:
  Pair((@d: P.Decision -> C.Admitted(d) -> C.U2Conforms(d, M.evaluate(d))),
    Pair((@request: P.Request -> {X.from_offer(X.to_offer(request)) == request : P.Request}),
      W.Witnesses()))
