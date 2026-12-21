import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C

def standable_from_both(+scene: M.Scene, +pose: M.State,
    support: {M.supported_stationary(scene, pose) == True{} : Bool},
    clear: {M.stationary_collision(scene, pose) == C.Clear{} : C.Answer}) ->
    {M.stationary(scene, pose) == M.Standable{} : M.Standing}:
  %Equal.sym(Bool, M.supported_stationary(scene, pose), True{}, support) :
    {M.stationary_when(_, scene, pose) == M.Standable{} : M.Standing}
  %Equal.sym(C.Answer, M.stationary_collision(scene, pose), C.Clear{}, clear) :
    {M.standing_answer(_) == M.Standable{} : M.Standing}
  {==}
