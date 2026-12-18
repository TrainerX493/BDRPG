import Base
import ./ui_port.bend as P
import ./ui_contract.bend as C
import ./ui_witnesses.bend as W
import ./gate.bend as G
import ./b3_projection.bend as X
import ./signed_b3/decision.bend as D

# The following distinct heights are the concrete witness values in the
# unchanged declaration. Transport gives an actual contradiction, without
# asking verdict translation to infer an application of a reflected type.
def SameValue(anchor: P.Height, sampled: P.Height) -> Type:
  D.FalseOnly(Nat.is_ne(X.mm(anchor), X.mm(sampled)))

def x_not_y(e: {W.x() == W.y() : P.Height}) -> Empty:
  %e : SameValue(W.x(), _)
  Unit{}

def x_not_z(e: {W.x() == W.z() : P.Height}) -> Empty:
  %e : SameValue(W.x(), _)
  Unit{}

def y_not_z(e: {W.y() == W.z() : P.Height}) -> Empty:
  %e : SameValue(W.y(), _)
  Unit{}

def x_not_excluded(e: {W.x() == W.excluded() : P.Height}) -> Empty:
  %e : SameValue(W.x(), _)
  Unit{}

# These inhabit only the approved input facts, not sampled output equations.
def frame(-draft: P.Draft, -choice: P.Choice, -saved: P.Baseline, -editable: Bool,
    dirty: C.DirtyRule(True{}, saved, W.d0())) -> W.FrameFacts(W.ordinary(draft, choice, saved, editable)):
  (((D.address_decision(W.address(), W.peer_address()), {==}), (({==}, {==}), dirty)),
    ({==}, ({==}, ({==}, {==}))))

def ordinary(-h: P.Height, -choice: P.Choice, -saved: P.Baseline,
    dirty: C.DirtyRule(True{}, saved, W.d0())) ->
    W.AllowedInterpreted(W.ordinary(P.Interpreted{h}, choice, saved, True{}), h):
  (frame(P.Interpreted{h}, choice, saved, True{}, dirty), (({==}, ({==}, ({==}, {==}))), {==}))

def chosen_y(-saved: P.Baseline, dirty: C.DirtyRule(True{}, saved, W.d0())) ->
    W.ChangedChoice(W.ordinary(P.Interpreted{W.y()}, P.ChooseApply{}, saved, True{}), W.y()):
  ((ordinary(W.y(), P.ChooseApply{}, saved, dirty), (Inr{Inl{{==}}}, {==})),
    x_not_y)

def equal_input() ->
    W.EqualChoice(W.ordinary(P.Interpreted{W.x()}, P.ChooseApply{}, P.NoBaseline{}, True{}), W.x()):
  ((ordinary(W.x(), P.ChooseApply{}, P.NoBaseline{}, e => e), (Inl{{==}}, {==})), {==})

def no_selection_input() ->
    W.ChangedIdle(W.ordinary(P.Interpreted{W.y()}, P.NoSelection{}, P.NoBaseline{}, True{}), W.y()):
  (ordinary(W.y(), P.NoSelection{}, P.NoBaseline{}, e => e),
    (Inr{Inl{{==}}}, (x_not_y, {==})))

def missing_input() ->
    W.UninterpretedChoice(W.ordinary(P.NoHeight{}, P.ChooseApply{}, P.NoBaseline{}, True{})):
  (frame(P.NoHeight{}, P.ChooseApply{}, P.NoBaseline{}, True{}, e => e),
    (({==}, ({==}, ({==}, {==}))), ({==}, {==})))

def outside_input() ->
    W.OutsideSetChoice(W.ordinary(P.Interpreted{W.excluded()}, P.ChooseApply{}, P.NoBaseline{}, True{}), W.excluded()):
  (ordinary(W.excluded(), P.ChooseApply{}, P.NoBaseline{}, e => e),
    (G.membership(14n, [11n, 12n]), (x_not_excluded, {==})))

def disallowed_input() ->
    W.DisallowedChoice(W.ordinary(P.Interpreted{W.y()}, P.ChooseApply{}, P.NoBaseline{}, False{}), W.y()):
  (frame(P.Interpreted{W.y()}, P.ChooseApply{}, P.NoBaseline{}, False{}, e => e),
    (G.allowed_reflection(W.ordinary(P.Interpreted{W.y()}, P.ChooseApply{}, P.NoBaseline{}, False{})),
      ({==}, (Inr{Inl{{==}}}, (x_not_y, {==})))))

def saved_dungeon() -> P.Dungeon:
  C.ReferenceDungeon(W.d0(), W.y())

def dirty_before_restoration(e: C.BaselineEqual(P.SavedDungeon{saved_dungeon()}, W.d0())) -> Empty:
  x_not_y(Equal.cong(P.Dungeon, P.Height, X.wall, W.d0(), saved_dungeon(),
    Equal.sym(P.Dungeon, saved_dungeon(), W.d0(), e)))

def peer_remains_clean(e: C.SomePeerDirty([W.peer()])) -> Empty:
  match e:
    case Inl{dirty}:
      D.clash(dirty)
    case Inr{tail}:
      tail

def intended_restoration() ->
    W.RestoresSavedInput(W.ordinary(P.Interpreted{W.y()}, P.ChooseApply{},
      P.SavedDungeon{saved_dungeon()}, True{}), W.y()):
  ({==}, ({==}, ({==}, peer_remains_clean)))

def restoration_input() ->
    W.RestoredChoice(W.ordinary(P.Interpreted{W.y()}, P.ChooseApply{},
      P.SavedDungeon{saved_dungeon()}, True{}), W.y()):
  (chosen_y(P.SavedDungeon{saved_dungeon()}, dirty_before_restoration), intended_restoration())

def facts() -> W.Witnesses():
  (x_not_z, (y_not_z,
    (chosen_y(P.NoBaseline{}, e => e), (equal_input(), (no_selection_input(),
      (missing_input(), (outside_input(), (disallowed_input(), restoration_input()))))))))
