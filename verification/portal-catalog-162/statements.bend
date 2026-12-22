import Base
import ../portal-walk-162/model/domain.bend as D
import ./subject.bend as S
import ./fixtures.bend as F

# Six independent literal declarations over the supplied two-row catalog.
# Expectations name the exact request, complete typed row and returned
# state directly; neither actual lookup nor settlement constructs the RHS.
# Each starts afresh at A, not at the result of a previous request.

law low_first_ask_low:
  {S.follow(F.low_first(), F.low_id(), D.At{F.a()}) ==
    D.Landed{D.Link{D.Transition{F.low_id()}, F.a(), F.b(), D.ViaPortal{}},
      D.At{F.b()}} : D.Step}

law low_first_ask_high:
  {S.follow(F.low_first(), F.high_id(), D.At{F.a()}) ==
    D.Landed{D.Link{D.Transition{F.high_id()}, F.a(), F.c(), D.ViaPortal{}},
      D.At{F.c()}} : D.Step}

law low_first_ask_missing:
  {S.follow(F.low_first(), F.missing_id(), D.At{F.a()}) ==
    D.MissingLink{D.Transition{F.missing_id()}, D.At{F.a()}} : D.Step}

law high_first_ask_low:
  {S.follow(F.high_first(), F.low_id(), D.At{F.a()}) ==
    D.Landed{D.Link{D.Transition{F.low_id()}, F.a(), F.b(), D.ViaPortal{}},
      D.At{F.b()}} : D.Step}

law high_first_ask_high:
  {S.follow(F.high_first(), F.high_id(), D.At{F.a()}) ==
    D.Landed{D.Link{D.Transition{F.high_id()}, F.a(), F.c(), D.ViaPortal{}},
      D.At{F.c()}} : D.Step}

law high_first_ask_missing:
  {S.follow(F.high_first(), F.missing_id(), D.At{F.a()}) ==
    D.MissingLink{D.Transition{F.missing_id()}, D.At{F.a()}} : D.Step}
