import Base

# A clash between False and True proves anything.
def clash.motive(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def clash(e: {False{} == True{} : Bool}) -> Empty:
  %e : clash.motive(_)
  Unit{}
