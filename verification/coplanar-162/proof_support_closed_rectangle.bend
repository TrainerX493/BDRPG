import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_bounds_transport.bend as B
import ./proof_support_width_shift.bend as W
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as O
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_adequacy.bend as Q

def At(-lo_x: T.Rat, -hi_x: T.Rat, -lo_z: T.Rat, -hi_z: T.Rat, -x: T.Rat, -z: T.Rat) -> Type:
  Pair(B.Range(lo_x, x, hi_x), B.Range(lo_z, z, hi_z))

def at_or_flip(+x: T.Rat, +y: T.Rat, c: Bool, chosen: {A.le(x, y) == c : Bool}) ->
    Or(R.AtMost(x, y), R.AtMost(y, x)):
  match c:
    case True{}:
      Inl{P.le_sound(x, y, chosen)}
    case False{}:
      Inr{Q.reverse_false(x, y, chosen)}

def total_order(+x: T.Rat, +y: T.Rat) -> Or(R.AtMost(x, y), R.AtMost(y, x)):
  at_or_flip(x, y, A.le(x, y), {==})

def RightLeftCover(-lo: T.Rat, -split: T.Rat, -hi: T.Rat,
    -z0: T.Rat, -z1: T.Rat, -x: T.Rat, -z: T.Rat) -> Type:
  Or(At(lo, split, z0, z1, x, z), At(split, hi, z0, z1, x, z))

def split_with_order(-lo: T.Rat, -split: T.Rat, -hi: T.Rat, -z0: T.Rat, -z1: T.Rat, -x: T.Rat, -z: T.Rat,
    p: At(lo, hi, z0, z1, x, z), half: Or(R.AtMost(x, split), R.AtMost(split, x))) ->
    RightLeftCover(lo, split, hi, z0, z1, x, z):
  ((l, r), across) = p
  match half:
    case Inl{at_left}:
      Inl{((l, at_left), across)}
    case Inr{at_right}:
      Inr{((at_right, r), across)}

def split_closed_x(-lo: T.Rat, split: T.Rat, -hi: T.Rat, -z0: T.Rat, -z1: T.Rat, x: T.Rat, -z: T.Rat,
    p: At(lo, hi, z0, z1, x, z)) -> RightLeftCover(lo, split, hi, z0, z1, x, z):
  split_with_order(lo, split, hi, z0, z1, x, z, p, total_order(x, split))

def merge_left(-lo: T.Rat, split: T.Rat, hi: T.Rat, -z0: T.Rat, -z1: T.Rat, x: T.Rat, -z: T.Rat,
    mid_hi: R.AtMost(split, hi), p: At(lo, split, z0, z1, x, z)) -> At(lo, hi, z0, z1, x, z):
  ((low, mid), across) = p
  ((low, O.le_trans(x, split, hi, mid, mid_hi)), across)

def merge_right(lo: T.Rat, split: T.Rat, -hi: T.Rat, -z0: T.Rat, -z1: T.Rat, x: T.Rat, -z: T.Rat,
    lo_mid: R.AtMost(lo, split), p: At(split, hi, z0, z1, x, z)) -> At(lo, hi, z0, z1, x, z):
  ((mid, high), across) = p
  ((O.le_trans(lo, split, x, lo_mid, mid), high), across)

def merge_closed_x(lo: T.Rat, split: T.Rat, hi: T.Rat, -z0: T.Rat, -z1: T.Rat, x: T.Rat, -z: T.Rat,
    lo_mid: R.AtMost(lo, split), mid_hi: R.AtMost(split, hi), hit: RightLeftCover(lo, split, hi, z0, z1, x, z)) ->
    At(lo, hi, z0, z1, x, z):
  match hit:
    case Inl{p}:
      merge_left(lo, split, hi, z0, z1, x, z, mid_hi, p)
    case Inr{p}:
      merge_right(lo, split, hi, z0, z1, x, z, lo_mid, p)

def Inset(-lo: T.Rat, -hi: T.Rat, -c: T.Rat, -w: Nat) -> Type:
  B.Range(A.plus(lo, A.nat(w)), c, A.minus(hi, A.nat(w)))

def AxisOfBody(-c: T.Rat, -w: Nat, -q: T.Rat) -> Type:
  B.Range(A.minus(c, A.nat(w)), q, A.plus(c, A.nat(w)))

def axis_inset_sound(+lo: T.Rat, +hi: T.Rat, +c: T.Rat, +w: Nat, +q: T.Rat,
    place: Inset(lo, hi, c, w), point: AxisOfBody(c, w, q)) -> B.Range(lo, q, hi):
  (l, h) = place
  (ql, qh) = point
  (O.le_trans(lo, A.minus(c, A.nat(w)), q, W.add_to_sub(lo, c, w, l), ql),
   O.le_trans(q, A.plus(c, A.nat(w)), hi, qh, W.add_from_sub(c, hi, w, h)))

def up_prefix_equation(+l: Nat, +r: Nat, +d: Nat, +k: Nat) ->
    {Nat.add(Nat.add(Nat.mul(d, l), Nat.mul(d, r)), Nat.mul(d, Nat.mul(d, k))) ==
     Nat.add(Nat.mul(d, r), Nat.mul(d, Nat.add(l, Nat.mul(d, k)))) : Nat}:
  %Equal.sym(Nat, Nat.mul(d, Nat.add(l, Nat.mul(d, k))), Nat.add(Nat.mul(d, l), Nat.mul(d, Nat.mul(d, k))),
      M.mul_distrib_right(d, l, Nat.mul(d, k))) : {Nat.add(Nat.add(Nat.mul(d, l), Nat.mul(d, r)), Nat.mul(d, Nat.mul(d, k))) == Nat.add(Nat.mul(d, r), _) : Nat}
  %N.swap_first(Nat.mul(d, l), Nat.mul(d, r), Nat.mul(d, Nat.mul(d, k))) :
    {Nat.add(Nat.add(Nat.mul(d, l), Nat.mul(d, r)), Nat.mul(d, Nat.mul(d, k))) == _ : Nat}
  N.add_assoc(Nat.mul(d, l), Nat.mul(d, r), Nat.mul(d, Nat.mul(d, k)))

def up_is_high(a: T.Rat, +k: Nat) -> R.AtMost(a, W.up(a, k)):
  T.Frac{+p, +n, +d} = a
  (Nat.mul(1n+d, Nat.mul(1n+d, k)), up_prefix_equation(p, n, 1n+d, k))

def own_right(+c: T.Rat, +w: Nat) -> R.AtMost(c, A.plus(c, A.nat(w))):
  %Equal.sym(T.Rat, A.plus(c, A.nat(w)), W.up(c, w), W.up_exact(c, w)) : R.AtMost(c, _)
  up_is_high(c, w)

def own_left(+c: T.Rat, +w: Nat) -> R.AtMost(A.minus(c, A.nat(w)), c):
  W.sub_from_add(c, c, w, own_right(c, w))

def own_span(+c: T.Rat, +w: Nat) -> R.AtMost(A.minus(c, A.nat(w)), A.plus(c, A.nat(w))):
  O.le_trans(A.minus(c, A.nat(w)), c, A.plus(c, A.nat(w)), own_left(c, w), own_right(c, w))

def left_tip(+c: T.Rat, +w: Nat) -> AxisOfBody(c, w, A.minus(c, A.nat(w))):
  (O.le_refl(A.minus(c, A.nat(w))), own_span(c, w))

def right_tip(+c: T.Rat, +w: Nat) -> AxisOfBody(c, w, A.plus(c, A.nat(w))):
  (own_span(c, w), O.le_refl(A.plus(c, A.nat(w))))

def middle_tip(+c: T.Rat, +w: Nat) -> AxisOfBody(c, w, c):
  (own_left(c, w), own_right(c, w))

type SupportBox is Data:
  SupportBox{x0: T.Rat, x1: T.Rat, z0: T.Rat, z1: T.Rat}

type SupportBody is Data:
  SupportBody{centre_x: T.Rat, centre_z: T.Rat, width: Nat}

def WholeInBox(rect: SupportBox, body: SupportBody) -> Type:
  SupportBox{x0, x1, z0, z1} = rect
  SupportBody{cx, cz, w} = body
  @x: T.Rat -> @z: T.Rat -> AxisOfBody(cx, w, x) -> AxisOfBody(cz, w, z) -> At(x0, x1, z0, z1, x, z)

def InsetBoth(rect: SupportBox, body: SupportBody) -> Type:
  SupportBox{x0, x1, z0, z1} = rect
  SupportBody{+cx, +cz, +w} = body
  Pair(Inset(x0, x1, cx, w), Inset(z0, z1, cz, w))

def inset_to_box(rect: SupportBox, body: SupportBody, here: InsetBoth(rect, body)) -> WholeInBox(rect, body):
  SupportBox{x0, x1, z0, z1} = rect
  SupportBody{cx, cz, +w} = body
  (rx, rz) = here
  x => z => qx => qz => (axis_inset_sound(x0, x1, cx, w, x, rx, qx), axis_inset_sound(z0, z1, cz, w, z, rz, qz))

def false_and_true(-p: Bool, fail: {p == False{} : Bool}, yes: {p == True{} : Bool}) -> Empty:
  N.false_not_true(Equal.trans(Bool, False{}, p, True{}, Equal.sym(Bool, p, False{}, fail), yes))

def x_low_allowed(+x0: T.Rat, -x1: T.Rat, -z0: T.Rat, -z1: T.Rat, +x: T.Rat, +z: T.Rat, +w: Nat,
    all: WholeInBox(SupportBox{x0, x1, z0, z1}, SupportBody{x, z, w})) -> R.AtMost(A.plus(x0, A.nat(w)), x):
  W.add_from_sub(x0, x, w,
    Pair.fst(R.AtMost(x0, A.minus(x, A.nat(w))), R.AtMost(A.minus(x, A.nat(w)), x1),
      Pair.fst(B.Range(x0, A.minus(x, A.nat(w)), x1), B.Range(z0, z, z1),
        all(A.minus(x, A.nat(w)), z, left_tip(x, w), middle_tip(z, w)))))

def x_high_allowed(-x0: T.Rat, +x1: T.Rat, -z0: T.Rat, -z1: T.Rat, +x: T.Rat, +z: T.Rat, +w: Nat,
    all: WholeInBox(SupportBox{x0, x1, z0, z1}, SupportBody{x, z, w})) -> R.AtMost(x, A.minus(x1, A.nat(w))):
  W.add_to_sub(x, x1, w,
    Pair.snd(R.AtMost(x0, A.plus(x, A.nat(w))), R.AtMost(A.plus(x, A.nat(w)), x1),
      Pair.fst(B.Range(x0, A.plus(x, A.nat(w)), x1), B.Range(z0, z, z1),
        all(A.plus(x, A.nat(w)), z, right_tip(x, w), middle_tip(z, w)))))

def z_low_allowed(-x0: T.Rat, -x1: T.Rat, +z0: T.Rat, -z1: T.Rat, +x: T.Rat, +z: T.Rat, +w: Nat,
    all: WholeInBox(SupportBox{x0, x1, z0, z1}, SupportBody{x, z, w})) -> R.AtMost(A.plus(z0, A.nat(w)), z):
  W.add_from_sub(z0, z, w,
    Pair.fst(R.AtMost(z0, A.minus(z, A.nat(w))), R.AtMost(A.minus(z, A.nat(w)), z1),
      Pair.snd(B.Range(x0, x, x1), B.Range(z0, A.minus(z, A.nat(w)), z1),
        all(x, A.minus(z, A.nat(w)), middle_tip(x, w), left_tip(z, w)))))

def z_high_allowed(-x0: T.Rat, -x1: T.Rat, -z0: T.Rat, +z1: T.Rat, +x: T.Rat, +z: T.Rat, +w: Nat,
    all: WholeInBox(SupportBox{x0, x1, z0, z1}, SupportBody{x, z, w})) -> R.AtMost(z, A.minus(z1, A.nat(w))):
  W.add_to_sub(z, z1, w,
    Pair.snd(R.AtMost(z0, A.plus(z, A.nat(w))), R.AtMost(A.plus(z, A.nat(w)), z1),
      Pair.snd(B.Range(x0, x, x1), B.Range(z0, A.plus(z, A.nat(w)), z1),
        all(x, A.plus(z, A.nat(w)), middle_tip(x, w), right_tip(z, w)))))

def box_x0(value_record: SupportBox) -> T.Rat:
  SupportBox{value, _, _, _} = value_record
  value

def box_x1(value_record: SupportBox) -> T.Rat:
  SupportBox{_, value, _, _} = value_record
  value

def box_z0(value_record: SupportBox) -> T.Rat:
  SupportBox{_, _, value, _} = value_record
  value

def box_z1(value_record: SupportBox) -> T.Rat:
  SupportBox{_, _, _, value} = value_record
  value

def body_x(value_record: SupportBody) -> T.Rat:
  SupportBody{value, _, _} = value_record
  value

def body_z(value_record: SupportBody) -> T.Rat:
  SupportBody{_, value, _} = value_record
  value

def radius(value_record: SupportBody) -> Nat:
  SupportBody{_, _, value} = value_record
  value

def decided_inset(+rect: SupportBox, +body: SupportBody, a: Bool, b: Bool, c: Bool, d: Bool,
    ea: {A.le(A.plus(box_x0(rect), A.nat(radius(body))), body_x(body)) == a : Bool},
    eb: {A.le(body_x(body), A.minus(box_x1(rect), A.nat(radius(body)))) == b : Bool},
    ec: {A.le(A.plus(box_z0(rect), A.nat(radius(body))), body_z(body)) == c : Bool},
    ed: {A.le(body_z(body), A.minus(box_z1(rect), A.nat(radius(body)))) == d : Bool},
    all: WholeInBox(rect, body)) -> InsetBoth(rect, body):
  SupportBox{+x0, +x1, +z0, +z1} = rect
  SupportBody{+x, +z, +w} = body
  match a b c d:
    case True{} True{} True{} True{}:
      ((P.le_sound(A.plus(x0, A.nat(w)), x, ea), P.le_sound(x, A.minus(x1, A.nat(w)), eb)),
       (P.le_sound(A.plus(z0, A.nat(w)), z, ec), P.le_sound(z, A.minus(z1, A.nat(w)), ed)))
    case False{} _ _ _:
      Empty.absurd(InsetBoth(rect, body), false_and_true(A.le(A.plus(x0, A.nat(w)), x), ea,
        P.le_complete(A.plus(x0, A.nat(w)), x, x_low_allowed(x0, x1, z0, z1, x, z, w, all))))
    case True{} False{} _ _:
      Empty.absurd(InsetBoth(rect, body), false_and_true(A.le(x, A.minus(x1, A.nat(w))), eb,
        P.le_complete(x, A.minus(x1, A.nat(w)), x_high_allowed(x0, x1, z0, z1, x, z, w, all))))
    case True{} True{} False{} _:
      Empty.absurd(InsetBoth(rect, body), false_and_true(A.le(A.plus(z0, A.nat(w)), z), ec,
        P.le_complete(A.plus(z0, A.nat(w)), z, z_low_allowed(x0, x1, z0, z1, x, z, w, all))))
    case True{} True{} True{} False{}:
      Empty.absurd(InsetBoth(rect, body), false_and_true(A.le(z, A.minus(z1, A.nat(w))), ed,
        P.le_complete(z, A.minus(z1, A.nat(w)), z_high_allowed(x0, x1, z0, z1, x, z, w, all))))

def box_to_inset(+rect: SupportBox, +body: SupportBody, inside: WholeInBox(rect, body)) -> InsetBoth(rect, body):
  SupportBox{x0, x1, z0, z1} = rect
  SupportBody{+x, +z, +w} = body
  decided_inset(rect, body, A.le(A.plus(x0, A.nat(w)), x), A.le(x, A.minus(x1, A.nat(w))),
    A.le(A.plus(z0, A.nat(w)), z), A.le(z, A.minus(z1, A.nat(w))), {==}, {==}, {==}, {==}, inside)
