import Base
import ./ui_port.bend as P
import ./ui_contract.bend as C
import ./signed_b3/approved/apply_port.bend as B

# Symbolic admitted values only: not desktop measurements or executable probes.
def x() -> P.Height:
  P.Millimetres{11n}

def y() -> P.Height:
  P.Millimetres{12n}

def z() -> P.Height:
  P.Millimetres{13n}

def excluded() -> P.Height:
  P.Millimetres{14n}

def address() -> B.Address:
  B.MapAddress{1n, 2n}

def peer_address() -> B.Address:
  B.MapAddress{1n, 6n}

def key() -> P.Binding:
  P.Bound{address(), 3n, 4n}

def peer() -> P.Peer:
  P.PeerMap{peer_address(), z(), [20n, 21n], False{}}

def d0() -> P.Dungeon:
  P.FullDungeon{x(), [7n, 8n], [19n, 26n]}

def before(baseline: P.Baseline) -> P.Frame:
  target = {P.TargetMap{d0(), [10n], 5n, [9n, 5n, 2n],
    [B.HeightEntry{12n, 11n, 2n, 5n}], [B.HeightEntry{11n, 12n, 5n, 9n}], baseline, True{}} : P.Target}
  P.InProject{target, [peer()], False{}}

def ordinary(draft: P.Draft, choice: P.Choice, baseline: P.Baseline, may_edit: Bool) -> P.Decision:
  context = {P.Stable{1n, address(), P.LiveBinding{key()}, may_edit} : P.Context}
  P.AtDecision{key(), context, draft, [11n, 12n], choice, before(baseline), 1n, False{}}

def FrameFacts(+d: P.Decision) -> Type:
  P.AtDecision{bound, _, _, permitted, _, pre, _, _} = d
  P.Bound{addr, _, _} = bound
  P.InProject{_, peers, _} = pre
  Pair(C.Admitted(d), Pair({addr == address() : B.Address}, Pair({peers == [peer()] : List<&2, P.Peer>},
    Pair({permitted == [11n, 12n] : List<&2, Nat>}, C.SameHeight(d, x())))))

def AllowedInterpreted(+d: P.Decision, -h: P.Height) -> Type:
  Pair(FrameFacts(d), Pair(C.Allowed(d), C.DraftIs(d, P.Interpreted{h})))

def EligibleChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(AllowedInterpreted(d, h), Pair(C.InSet(d, h), C.Chosen(d)))

def ChangedChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(EligibleChoice(d, h), (C.SameHeight(d, h) -> Empty))

def EqualChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(EligibleChoice(d, h), C.SameHeight(d, h))

def ChangedIdle(+d: P.Decision, -h: P.Height) -> Type:
  Pair(AllowedInterpreted(d, h), Pair(C.InSet(d, h),
    Pair((C.SameHeight(d, h) -> Empty), C.IdleIntent(d))))

def UninterpretedChoice(+d: P.Decision) -> Type:
  Pair(FrameFacts(d), Pair(C.Allowed(d), Pair(C.DraftIs(d, P.NoHeight{}), C.Chosen(d))))

def OutsideSetChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(AllowedInterpreted(d, h), Pair((C.InSet(d, h) -> Empty),
    Pair((C.SameHeight(d, h) -> Empty), C.Chosen(d))))

def DisallowedChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(FrameFacts(d), Pair((C.Allowed(d) -> Empty), Pair(C.DraftIs(d, P.Interpreted{h}),
    Pair(C.InSet(d, h), Pair((C.SameHeight(d, h) -> Empty), C.Chosen(d))))))

# This premise is an equality of two input-defined entire values, not
# equality to the actual outcome. Absence of peer dirtiness is independent.
def RestoresSavedInput(d: P.Decision, -h: P.Height) -> Type:
  P.AtDecision{_, _, _, _, _, pre, _, _} = d
  P.InProject{target, peers, flag} = pre
  P.TargetMap{initial, _, _, _, _, _, baseline, dirty} = target
  Pair(C.BaselineEqual(baseline, C.ReferenceDungeon(initial, h)),
    Pair({dirty == True{} : Bool}, Pair({flag == False{} : Bool}, (C.SomePeerDirty(peers) -> Empty))))

def RestoredChoice(+d: P.Decision, -h: P.Height) -> Type:
  Pair(ChangedChoice(d, h), RestoresSavedInput(d, h))

def Witnesses() -> Type:
  +changed = ordinary(P.Interpreted{y()}, P.ChooseApply{}, P.NoBaseline{}, True{})
  +equal = ordinary(P.Interpreted{x()}, P.ChooseApply{}, P.NoBaseline{}, True{})
  +idle = ordinary(P.Interpreted{y()}, P.NoSelection{}, P.NoBaseline{}, True{})
  +missing = ordinary(P.NoHeight{}, P.ChooseApply{}, P.NoBaseline{}, True{})
  +invalid = ordinary(P.Interpreted{excluded()}, P.ChooseApply{}, P.NoBaseline{}, True{})
  +disallowed = ordinary(P.Interpreted{y()}, P.ChooseApply{}, P.NoBaseline{}, False{})
  +restored = ordinary(P.Interpreted{y()}, P.ChooseApply{}, P.SavedDungeon{C.ReferenceDungeon(d0(), y())}, True{})
  Pair(({x() == z() : P.Height} -> Empty), Pair(({y() == z() : P.Height} -> Empty),
    Pair(ChangedChoice(changed, y()), Pair(EqualChoice(equal, x()), Pair(ChangedIdle(idle, y()),
      Pair(UninterpretedChoice(missing), Pair(OutsideSetChoice(invalid, excluded()),
        Pair(DisallowedChoice(disallowed, y()), RestoredChoice(restored, y())))))))))
