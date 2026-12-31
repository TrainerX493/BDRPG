import Base
import ./subject.bend as M

# Facts about truth values, numbers, and when two things are the same.

# TRUTH VALUES

def True_(-b: Bool) -> Data:
  {b == True{} : Bool}

def False_(-b: Bool) -> Data:
  {b == False{} : Bool}

def is_unit(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def never(e: {False{} == True{} : Bool}) -> Empty:
  %e : is_unit(_)
  Unit{}

def clash(-b: Bool, no: False_(b), yes: True_(b)) -> Empty:
  never(Equal.trans(Bool, False{}, b, True{}, Equal.sym(Bool, b, False{}, no), yes))

def both(a: Bool, -b: Bool, x: True_(a), y: True_(b)) -> True_(Bool.and(a, b)):
  match a:
    case True{}:
      y
    case False{}:
      Empty.absurd(True_(False{}), never(x))

def first(a: Bool, -b: Bool, h: True_(Bool.and(a, b))) -> True_(a):
  match a:
    case True{}:
      {==}
    case False{}:
      h

def second(a: Bool, -b: Bool, h: True_(Bool.and(a, b))) -> True_(b):
  match a:
    case True{}:
      h
    case False{}:
      Empty.absurd(True_(b), never(h))

def left(a: Bool, -b: Bool, h: True_(a)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      Empty.absurd(True_(b), never(h))

def right(a: Bool, -b: Bool, h: True_(b)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      h

def or_one(a: Bool, b: Bool, -c: Bool, h: True_(Bool.or(a, b)), x: True_(a) -> True_(c), y: True_(b) -> True_(c)) -> True_(c):
  match a:
    case True{}:
      x({==})
    case False{}:
      y(h)

def isnt(b: Bool, h: True_(Bool.not(b))) -> False_(b):
  match b:
    case True{}:
      Empty.absurd(False_(True{}), never(h))
    case False{}:
      {==}

def not_so(-b: Bool, no: False_(b)) -> True_(Bool.not(b)):
  %Equal.sym(Bool, b, False{}, no) : True_(Bool.not(_))
  {==}

def is_so(-b: Bool, yes: True_(b)) -> False_(Bool.not(b)):
  %Equal.sym(Bool, b, True{}, yes) : False_(Bool.not(_))
  {==}

# What isn't so because something would follow that isn't so.
def deny(b: Bool, no: True_(b) -> Empty) -> False_(b):
  match b:
    case True{}:
      Empty.absurd(False_(True{}), no({==}))
    case False{}:
      {==}

def neither(a: Bool, -b: Bool, x: False_(a), y: False_(b)) -> False_(Bool.or(a, b)):
  match a:
    case True{}:
      x
    case False{}:
      y

def neither_left(a: Bool, -b: Bool, h: False_(Bool.or(a, b))) -> False_(a):
  match a:
    case True{}:
      h
    case False{}:
      {==}

def neither_right(a: Bool, -b: Bool, h: False_(Bool.or(a, b))) -> False_(b):
  match a:
    case True{}:
      Empty.absurd(False_(b), never(Equal.sym(Bool, True{}, False{}, h)))
    case False{}:
      h

def either(a: Bool, -b: Bool, h: True_(Bool.or(a, b)), no: False_(a)) -> True_(b):
  match a:
    case True{}:
      Empty.absurd(True_(b), never(Equal.sym(Bool, True{}, False{}, no)))
    case False{}:
      h

# From one truth value to another that is the same.
def to(-a: Bool, -b: Bool, e: {a == b : Bool}, h: True_(a)) -> True_(b):
  %e : True_(_)
  h

def from(-a: Bool, -b: Bool, e: {a == b : Bool}, h: True_(b)) -> True_(a):
  %Equal.sym(Bool, a, b, e) : True_(_)
  h

def to_no(-a: Bool, -b: Bool, e: {a == b : Bool}, h: False_(a)) -> False_(b):
  %e : False_(_)
  h

def from_no(-a: Bool, -b: Bool, e: {a == b : Bool}, h: False_(b)) -> False_(a):
  %Equal.sym(Bool, a, b, e) : False_(_)
  h

def or_same(-a: Bool, -b: Bool, -c: Bool, -d: Bool, x: {a == c : Bool}, y: {b == d : Bool}) -> {Bool.or(a, b) == Bool.or(c, d) : Bool}:
  %x : {Bool.or(a, b) == Bool.or(_, d) : Bool}
  %y : {Bool.or(a, b) == Bool.or(a, _) : Bool}
  {==}

def and_same(-a: Bool, -b: Bool, -c: Bool, -d: Bool, x: {a == c : Bool}, y: {b == d : Bool}) -> {Bool.and(a, b) == Bool.and(c, d) : Bool}:
  %x : {Bool.and(a, b) == Bool.and(_, d) : Bool}
  %y : {Bool.and(a, b) == Bool.and(a, _) : Bool}
  {==}

def not_same(-a: Bool, -b: Bool, e: {a == b : Bool}) -> {Bool.not(a) == Bool.not(b) : Bool}:
  Equal.cong(Bool, Bool, x => Bool.not(x), a, b, e)

def or_none(a: Bool) -> {Bool.or(a, False{}) == a : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def or_three(a: Bool, -b: Bool, -c: Bool) -> {Bool.or(a, Bool.or(b, c)) == Bool.or(Bool.or(a, b), c) : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def and_none(a: Bool) -> False_(Bool.and(a, False{})):
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def and_turn(a: Bool, b: Bool) -> {Bool.and(a, b) == Bool.and(b, a) : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

# NUMBERS

def eq_sym(a: Nat, b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+a 1n+b:
      eq_sym(a, b)

def eq_refl(n: Nat) -> True_(Nat.is_eq(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      eq_refl(n)

def eq_true(a: Nat, b: Nat, h: True_(Nat.is_eq(a, b))) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+b:
      Empty.absurd({0n == 1n+b : Nat}, never(h))
    case 1n+a 0n:
      Empty.absurd({1n+a == 0n : Nat}, never(h))
    case 1n+a 1n+b:
      Equal.cong(Nat, Nat, x => 1n+x, a, b, eq_true(a, b, h))

# THE SAME THING

def bool_true(a: Bool, b: Bool, h: True_(M.same_bool(a, b))) -> {a == b : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case True{} False{}:
      Equal.sym(Bool, False{}, True{}, h)
    case False{} True{}:
      h
    case False{} False{}:
      {==}

def bool_refl(a: Bool) -> True_(M.same_bool(a, a)):
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def place_true(a: M.Place, b: M.Place, h: True_(M.same_place(a, b))) -> {a == b : M.Place}:
  match a b:
    case M.Place{+x, +z, +i} M.Place{+y, +w, +j}:
      +h = h
      +more = second(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Nat.is_eq(i, j)), h)
      %eq_true(x, y, first(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Nat.is_eq(i, j)), h)) : {M.Place{x, z, i} == M.Place{_, w, j} : M.Place}
      %eq_true(z, w, first(Nat.is_eq(z, w), Nat.is_eq(i, j), more)) : {M.Place{x, z, i} == M.Place{x, _, j} : M.Place}
      %eq_true(i, j, second(Nat.is_eq(z, w), Nat.is_eq(i, j), more)) : {M.Place{x, z, i} == M.Place{x, z, _} : M.Place}
      {==}

def place_refl(a: M.Place) -> True_(M.same_place(a, a)):
  match a:
    case M.Place{+x, +z, +i}:
      both(Nat.is_eq(x, x), Bool.and(Nat.is_eq(z, z), Nat.is_eq(i, i)), eq_refl(x), both(Nat.is_eq(z, z), Nat.is_eq(i, i), eq_refl(z), eq_refl(i)))

def line_true(a: M.Line, b: M.Line, h: True_(M.same_line(a, b))) -> {a == b : M.Line}:
  match a b:
    case M.Line{+x, +z, +i, +s} M.Line{+y, +w, +j, +t}:
      +h = h
      +more = second(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t))), h)
      +last = second(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t)), more)
      %eq_true(x, y, first(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t))), h)) : {M.Line{x, z, i, s} == M.Line{_, w, j, t} : M.Line}
      %eq_true(z, w, first(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t)), more)) : {M.Line{x, z, i, s} == M.Line{x, _, j, t} : M.Line}
      %eq_true(i, j, first(Nat.is_eq(i, j), M.same_bool(s, t), last)) : {M.Line{x, z, i, s} == M.Line{x, z, _, t} : M.Line}
      %bool_true(s, t, second(Nat.is_eq(i, j), M.same_bool(s, t), last)) : {M.Line{x, z, i, s} == M.Line{x, z, i, _} : M.Line}
      {==}

def line_refl(a: M.Line) -> True_(M.same_line(a, a)):
  match a:
    case M.Line{+x, +z, +i, +s}:
      both(Nat.is_eq(x, x), Bool.and(Nat.is_eq(z, z), Bool.and(Nat.is_eq(i, i), M.same_bool(s, s))), eq_refl(x),
        both(Nat.is_eq(z, z), Bool.and(Nat.is_eq(i, i), M.same_bool(s, s)), eq_refl(z), both(Nat.is_eq(i, i), M.same_bool(s, s), eq_refl(i), bool_refl(s))))

def bool_sym(a: Bool, b: Bool) -> {M.same_bool(a, b) == M.same_bool(b, a) : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def place_sym(a: M.Place, b: M.Place) -> {M.same_place(a, b) == M.same_place(b, a) : Bool}:
  match a b:
    case M.Place{+x, +z, +i} M.Place{+y, +w, +j}:
      and_same(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Nat.is_eq(i, j)), Nat.is_eq(y, x), Bool.and(Nat.is_eq(w, z), Nat.is_eq(j, i)), eq_sym(x, y),
        and_same(Nat.is_eq(z, w), Nat.is_eq(i, j), Nat.is_eq(w, z), Nat.is_eq(j, i), eq_sym(z, w), eq_sym(i, j)))

def line_sym(a: M.Line, b: M.Line) -> {M.same_line(a, b) == M.same_line(b, a) : Bool}:
  match a b:
    case M.Line{+x, +z, +i, +s} M.Line{+y, +w, +j, +t}:
      and_same(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t))), Nat.is_eq(y, x),
        Bool.and(Nat.is_eq(w, z), Bool.and(Nat.is_eq(j, i), M.same_bool(t, s))), eq_sym(x, y),
        and_same(Nat.is_eq(z, w), Bool.and(Nat.is_eq(i, j), M.same_bool(s, t)), Nat.is_eq(w, z), Bool.and(Nat.is_eq(j, i), M.same_bool(t, s)), eq_sym(z, w),
          and_same(Nat.is_eq(i, j), M.same_bool(s, t), Nat.is_eq(j, i), M.same_bool(t, s), eq_sym(i, j), bool_sym(s, t))))

def thing_true(a: M.Thing, b: M.Thing, h: True_(M.same(a, b))) -> {a == b : M.Thing}:
  match a b:
    case M.Floor{+n, +p} M.Floor{+m, +q}:
      +h = h
      %eq_true(n, m, first(Nat.is_eq(n, m), M.same_place(p, q), h)) : {M.Floor{n, p} == M.Floor{_, q} : M.Thing}
      %place_true(p, q, second(Nat.is_eq(n, m), M.same_place(p, q), h)) : {M.Floor{n, p} == M.Floor{n, _} : M.Thing}
      {==}
    case M.Side{+n, +l, +s} M.Side{+m, +k, +t}:
      +h = h
      +more = second(Nat.is_eq(n, m), Bool.and(M.same_line(l, k), Nat.is_eq(s, t)), h)
      %eq_true(n, m, first(Nat.is_eq(n, m), Bool.and(M.same_line(l, k), Nat.is_eq(s, t)), h)) : {M.Side{n, l, s} == M.Side{_, k, t} : M.Thing}
      %line_true(l, k, first(M.same_line(l, k), Nat.is_eq(s, t), more)) : {M.Side{n, l, s} == M.Side{n, _, t} : M.Thing}
      %eq_true(s, t, second(M.same_line(l, k), Nat.is_eq(s, t), more)) : {M.Side{n, l, s} == M.Side{n, l, _} : M.Thing}
      {==}
    case M.Portal{+n, +l, +s} M.Portal{+m, +k, +t}:
      +h = h
      +more = second(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)
      %eq_true(n, m, first(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)) : {M.Portal{n, l, s} == M.Portal{_, k, t} : M.Thing}
      %eq_true(l, k, first(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Portal{n, l, s} == M.Portal{n, _, t} : M.Thing}
      %eq_true(s, t, second(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Portal{n, l, s} == M.Portal{n, l, _} : M.Thing}
      {==}
    case M.Finish{+n, +l, +s} M.Finish{+m, +k, +t}:
      +h = h
      +more = second(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)
      %eq_true(n, m, first(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)) : {M.Finish{n, l, s} == M.Finish{_, k, t} : M.Thing}
      %eq_true(l, k, first(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Finish{n, l, s} == M.Finish{n, _, t} : M.Thing}
      %eq_true(s, t, second(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Finish{n, l, s} == M.Finish{n, l, _} : M.Thing}
      {==}
    case M.Start{+n, +s} M.Start{+m, +t}:
      +h = h
      %eq_true(n, m, first(Nat.is_eq(n, m), Nat.is_eq(s, t), h)) : {M.Start{n, s} == M.Start{_, t} : M.Thing}
      %eq_true(s, t, second(Nat.is_eq(n, m), Nat.is_eq(s, t), h)) : {M.Start{n, s} == M.Start{n, _} : M.Thing}
      {==}
    case M.Hung{+c, +n, +l, +s} M.Hung{+d, +m, +k, +t}:
      +h = h
      +more = second(Nat.is_eq(c, d), Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t))), h)
      +last = second(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), more)
      %eq_true(c, d, first(Nat.is_eq(c, d), Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t))), h)) : {M.Hung{c, n, l, s} == M.Hung{_, m, k, t} : M.Thing}
      %eq_true(n, m, first(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), more)) : {M.Hung{c, n, l, s} == M.Hung{c, _, k, t} : M.Thing}
      %eq_true(l, k, first(Nat.is_eq(l, k), Nat.is_eq(s, t), last)) : {M.Hung{c, n, l, s} == M.Hung{c, n, _, t} : M.Thing}
      %eq_true(s, t, second(Nat.is_eq(l, k), Nat.is_eq(s, t), last)) : {M.Hung{c, n, l, s} == M.Hung{c, n, l, _} : M.Thing}
      {==}
    case M.Alone{+n, +l, +s} M.Alone{+m, +k, +t}:
      +h = h
      +more = second(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)
      %eq_true(n, m, first(Nat.is_eq(n, m), Bool.and(Nat.is_eq(l, k), Nat.is_eq(s, t)), h)) : {M.Alone{n, l, s} == M.Alone{_, k, t} : M.Thing}
      %eq_true(l, k, first(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Alone{n, l, s} == M.Alone{n, _, t} : M.Thing}
      %eq_true(s, t, second(Nat.is_eq(l, k), Nat.is_eq(s, t), more)) : {M.Alone{n, l, s} == M.Alone{n, l, _} : M.Thing}
      {==}
    case M.Floor{a, b} M.Side{w, x, y}:
      Empty.absurd({M.Floor{a, b} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Floor{a, b} M.Portal{w, x, y}:
      Empty.absurd({M.Floor{a, b} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Floor{a, b} M.Finish{w, x, y}:
      Empty.absurd({M.Floor{a, b} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Floor{a, b} M.Start{w, x}:
      Empty.absurd({M.Floor{a, b} == M.Start{w, x} : M.Thing}, never(h))
    case M.Floor{a, b} M.Hung{w, x, y, z}:
      Empty.absurd({M.Floor{a, b} == M.Hung{w, x, y, z} : M.Thing}, never(h))
    case M.Floor{a, b} M.Alone{w, x, y}:
      Empty.absurd({M.Floor{a, b} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Floor{w, x}:
      Empty.absurd({M.Side{a, b, c} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Portal{w, x, y}:
      Empty.absurd({M.Side{a, b, c} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Finish{w, x, y}:
      Empty.absurd({M.Side{a, b, c} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Start{w, x}:
      Empty.absurd({M.Side{a, b, c} == M.Start{w, x} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Hung{w, x, y, z}:
      Empty.absurd({M.Side{a, b, c} == M.Hung{w, x, y, z} : M.Thing}, never(h))
    case M.Side{a, b, c} M.Alone{w, x, y}:
      Empty.absurd({M.Side{a, b, c} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Floor{w, x}:
      Empty.absurd({M.Portal{a, b, c} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Side{w, x, y}:
      Empty.absurd({M.Portal{a, b, c} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Finish{w, x, y}:
      Empty.absurd({M.Portal{a, b, c} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Start{w, x}:
      Empty.absurd({M.Portal{a, b, c} == M.Start{w, x} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Hung{w, x, y, z}:
      Empty.absurd({M.Portal{a, b, c} == M.Hung{w, x, y, z} : M.Thing}, never(h))
    case M.Portal{a, b, c} M.Alone{w, x, y}:
      Empty.absurd({M.Portal{a, b, c} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Floor{w, x}:
      Empty.absurd({M.Finish{a, b, c} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Side{w, x, y}:
      Empty.absurd({M.Finish{a, b, c} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Portal{w, x, y}:
      Empty.absurd({M.Finish{a, b, c} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Start{w, x}:
      Empty.absurd({M.Finish{a, b, c} == M.Start{w, x} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Hung{w, x, y, z}:
      Empty.absurd({M.Finish{a, b, c} == M.Hung{w, x, y, z} : M.Thing}, never(h))
    case M.Finish{a, b, c} M.Alone{w, x, y}:
      Empty.absurd({M.Finish{a, b, c} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Start{a, b} M.Floor{w, x}:
      Empty.absurd({M.Start{a, b} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Start{a, b} M.Side{w, x, y}:
      Empty.absurd({M.Start{a, b} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Start{a, b} M.Portal{w, x, y}:
      Empty.absurd({M.Start{a, b} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Start{a, b} M.Finish{w, x, y}:
      Empty.absurd({M.Start{a, b} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Start{a, b} M.Hung{w, x, y, z}:
      Empty.absurd({M.Start{a, b} == M.Hung{w, x, y, z} : M.Thing}, never(h))
    case M.Start{a, b} M.Alone{w, x, y}:
      Empty.absurd({M.Start{a, b} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Floor{w, x}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Side{w, x, y}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Portal{w, x, y}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Finish{w, x, y}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Start{w, x}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Start{w, x} : M.Thing}, never(h))
    case M.Hung{a, b, c, d} M.Alone{w, x, y}:
      Empty.absurd({M.Hung{a, b, c, d} == M.Alone{w, x, y} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Floor{w, x}:
      Empty.absurd({M.Alone{a, b, c} == M.Floor{w, x} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Side{w, x, y}:
      Empty.absurd({M.Alone{a, b, c} == M.Side{w, x, y} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Portal{w, x, y}:
      Empty.absurd({M.Alone{a, b, c} == M.Portal{w, x, y} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Finish{w, x, y}:
      Empty.absurd({M.Alone{a, b, c} == M.Finish{w, x, y} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Start{w, x}:
      Empty.absurd({M.Alone{a, b, c} == M.Start{w, x} : M.Thing}, never(h))
    case M.Alone{a, b, c} M.Hung{w, x, y, z}:
      Empty.absurd({M.Alone{a, b, c} == M.Hung{w, x, y, z} : M.Thing}, never(h))

def thing_refl(a: M.Thing) -> True_(M.same(a, a)):
  match a:
    case M.Floor{+n, +p}:
      both(Nat.is_eq(n, n), M.same_place(p, p), eq_refl(n), place_refl(p))
    case M.Side{+n, +l, +s}:
      both(Nat.is_eq(n, n), Bool.and(M.same_line(l, l), Nat.is_eq(s, s)), eq_refl(n), both(M.same_line(l, l), Nat.is_eq(s, s), line_refl(l), eq_refl(s)))
    case M.Portal{+n, +l, +s}:
      both(Nat.is_eq(n, n), Bool.and(Nat.is_eq(l, l), Nat.is_eq(s, s)), eq_refl(n), both(Nat.is_eq(l, l), Nat.is_eq(s, s), eq_refl(l), eq_refl(s)))
    case M.Finish{+n, +l, +s}:
      both(Nat.is_eq(n, n), Bool.and(Nat.is_eq(l, l), Nat.is_eq(s, s)), eq_refl(n), both(Nat.is_eq(l, l), Nat.is_eq(s, s), eq_refl(l), eq_refl(s)))
    case M.Start{+n, +s}:
      both(Nat.is_eq(n, n), Nat.is_eq(s, s), eq_refl(n), eq_refl(s))
    case M.Hung{+c, +n, +l, +s}:
      both(Nat.is_eq(c, c), Bool.and(Nat.is_eq(n, n), Bool.and(Nat.is_eq(l, l), Nat.is_eq(s, s))), eq_refl(c),
        both(Nat.is_eq(n, n), Bool.and(Nat.is_eq(l, l), Nat.is_eq(s, s)), eq_refl(n), both(Nat.is_eq(l, l), Nat.is_eq(s, s), eq_refl(l), eq_refl(s))))
    case M.Alone{+n, +l, +s}:
      both(Nat.is_eq(n, n), Bool.and(Nat.is_eq(l, l), Nat.is_eq(s, s)), eq_refl(n), both(Nat.is_eq(l, l), Nat.is_eq(s, s), eq_refl(l), eq_refl(s)))

def all_true(a: List<&2, M.Thing>, b: List<&2, M.Thing>, h: True_(M.same_all(a, b))) -> {a == b : List<&2, M.Thing>}:
  match a b:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{y, b}:
      Empty.absurd({Nil{} == y <> b : List<&2, M.Thing>}, never(h))
    case Con{x, a} Nil{}:
      Empty.absurd({x <> a == Nil{} : List<&2, M.Thing>}, never(h))
    case Con{+x, +a} Con{+y, +b}:
      +h = h
      %thing_true(x, y, first(M.same(x, y), M.same_all(a, b), h)) : {x <> a == _ <> b : List<&2, M.Thing>}
      %all_true(a, b, second(M.same(x, y), M.same_all(a, b), h)) : {x <> a == x <> _ : List<&2, M.Thing>}
      {==}

def all_refl(a: List<&2, M.Thing>) -> True_(M.same_all(a, a)):
  match a:
    case Nil{}:
      {==}
    case Con{+x, +a}:
      both(M.same(x, x), M.same_all(a, a), thing_refl(x), all_refl(a))
