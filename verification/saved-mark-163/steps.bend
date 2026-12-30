import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./marks.bend as K
import ./maps.bend as P
import ./places.bend as A

# What stays true of the editor's memory when the user does something to a map. `flag` is
# `maps_changed`: whether the editor noted that a map was added, renamed or deleted.
#
#   marks_right   unless the flag is up, the names are as in the copy, and map i is marked exactly
#                 when it isn't as in the copy
#   flag_right    if the flag is up, a map was renamed since the last save, or one is gone or new

def marked_right(maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>, unsaved: List<&2, Nat>, +i: Nat) -> Bool:
  F.alike(K.has(unsaved, i), P.differs.at(maps, copy, i))

def marks_right(flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, unsaved: List<&2, Nat>, +i: Nat) -> Bool:
  Bool.or(flag, Bool.and(P.same_names(maps, copy), marked_right(maps, copy, unsaved, i)))

def flag_right(flag: Bool, renamed: Bool, maps: List<&2, M.Sheet>, copy: List<&2, M.Sheet>) -> Bool:
  F.implies(flag, Bool.or(renamed, A.gone_or_new(maps, copy)))

# COMPARING A MAP MAKES ITS MARK RIGHT

# The same, but map m may still be marked wrongly.
def marks_right_but(flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, unsaved: List<&2, Nat>, +m: Nat, +i: Nat) -> Bool:
  Bool.or(flag, Bool.and(P.same_names(maps, copy), Bool.or(Nat.is_eq(m, i), marked_right(maps, copy, unsaved, i))))

# The list after the editor compared map m.
def after(+maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat) -> List<&2, Nat>:
  Bool.pick(List<&2, Nat>, M.same(M.sheet(maps, m), M.sheet(copy, m)), M.without(unsaved, m), m <> unsaved)

def one_compared.if(b: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +n: Nat, +c: Nat, +u: Nat,
    +there: P.Is(maps, m, M.Sheet{n, c, u}), +q: {Nat.is_eq(m, i) == b : Bool}, h: F.True_(Bool.or(b, marked_right(maps, copy, unsaved, i)))) ->
    F.True_(F.alike(Bool.pick(Bool, b, Bool.not(M.same(M.sheet(maps, m), M.sheet(copy, m))), K.has(unsaved, i)), P.differs.at(maps, copy, i))):
  match b:
    case True{}:
      %F.eq_true(m, i, q) : F.True_(F.alike(Bool.not(M.same(M.sheet(maps, m), M.sheet(copy, m))), P.differs(M.sheet(maps, _), M.sheet(copy, _))))
      %Equal.sym(M.Sheet, M.sheet(maps, m), M.Sheet{n, c, u}, there) : F.True_(F.alike(Bool.not(M.same(_, M.sheet(copy, m))), P.differs(_, M.sheet(copy, m))))
      F.alike_refl(Bool.not(M.same(M.Sheet{n, c, u}, M.sheet(copy, m))))
    case False{}:
      h

def one_compared(+maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +n: Nat, +c: Nat, +u: Nat,
    +there: P.Is(maps, m, M.Sheet{n, c, u}), h: F.True_(Bool.or(Nat.is_eq(m, i), marked_right(maps, copy, unsaved, i)))) ->
    F.True_(marked_right(maps, copy, after(maps, copy, unsaved, m), i)):
  %Equal.sym(Bool, K.has(after(maps, copy, unsaved, m), i), Bool.pick(Bool, Nat.is_eq(m, i), Bool.not(M.same(M.sheet(maps, m), M.sheet(copy, m))), K.has(unsaved, i)),
      K.compared(M.same(M.sheet(maps, m), M.sheet(copy, m)), unsaved, m, i)) : F.True_(F.alike(_, P.differs.at(maps, copy, i)))
  one_compared.if(Nat.is_eq(m, i), maps, copy, unsaved, m, i, n, c, u, there, {==}, h)

def compared(flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +n: Nat, +c: Nat, +u: Nat,
    +there: P.Is(maps, m, M.Sheet{n, c, u}), +h: F.True_(marks_right_but(flag, maps, copy, unsaved, m, i))) ->
    F.True_(marks_right(flag, maps, copy, after(maps, copy, unsaved, m), i)):
  match flag:
    case True{}:
      {==}
    case False{}:
      +a = P.same_names(maps, copy)
      +b = Bool.or(Nat.is_eq(m, i), marked_right(maps, copy, unsaved, i))
      F.both(a, marked_right(maps, copy, after(maps, copy, unsaved, m), i), F.first(a, b, h),
        one_compared(maps, copy, unsaved, m, i, n, c, u, there, F.second(a, b, h)))

# BEFORE THE EDITOR COMPARES IT

# Nothing is changed.
def opened(flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat,
    +h: F.True_(marks_right(flag, maps, copy, unsaved, i))) -> F.True_(marks_right_but(flag, maps, copy, unsaved, m, i)):
  match flag:
    case True{}:
      {==}
    case False{}:
      +a = P.same_names(maps, copy)
      +b = marked_right(maps, copy, unsaved, i)
      F.both(a, Bool.or(Nat.is_eq(m, i), b), F.first(a, b, h), F.right(Nat.is_eq(m, i), b, F.second(a, b, h)))

# Something else is on map m now.
def elsewhere(b: Bool, -new: M.Sheet, -old: M.Sheet, -was: M.Sheet, -marked: Bool, h: F.True_(F.alike(marked, P.differs(old, was)))) ->
    F.True_(Bool.or(b, F.alike(marked, P.differs(Bool.pick(M.Sheet, b, new, old), was)))):
  match b:
    case True{}:
      {==}
    case False{}:
      h

def changed(flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +n: Nat, +c: Nat, +u: Nat, +d: Nat, +v: Nat,
    +there: P.Is(maps, m, M.Sheet{n, c, u}), +h: F.True_(marks_right(flag, maps, copy, unsaved, i))) ->
    F.True_(marks_right_but(flag, P.set(maps, m, M.Sheet{n, d, v}), copy, unsaved, m, i)):
  match flag:
    case True{}:
      {==}
    case False{}:
      +a = P.same_names(maps, copy)
      +b = marked_right(maps, copy, unsaved, i)
      +new = P.set(maps, m, M.Sheet{n, d, v})
      F.both(P.same_names(new, copy), Bool.or(Nat.is_eq(m, i), marked_right(new, copy, unsaved, i)),
        Equal.trans(Bool, P.same_names(new, copy), a, True{}, P.names_still(maps, copy, m, n, c, u, d, v, there), F.first(a, b, h)),
        (%Equal.sym(M.Sheet, M.sheet(new, i), Bool.pick(M.Sheet, Nat.is_eq(m, i), M.Sheet{n, d, v}, M.sheet(maps, i)), P.after_set(maps, m, i, M.Sheet{n, d, v}, n, c, u, there)) :
            F.True_(Bool.or(Nat.is_eq(m, i), F.alike(K.has(unsaved, i), P.differs(_, M.sheet(copy, i)))))
          elsewhere(Nat.is_eq(m, i), M.Sheet{n, d, v}, M.sheet(maps, i), M.sheet(copy, i), K.has(unsaved, i), F.second(a, b, h))))

# RENAMING

# A new name brings the flag up. With the name that it has, nothing changes.
def renamed(b: Bool, flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +new: Nat, +old: Nat, +c: Nat, +u: Nat,
    +q: {Nat.is_eq(new, old) == b : Bool}, +there: P.Is(maps, m, M.Sheet{old, c, u}), h: F.True_(marks_right(flag, maps, copy, unsaved, i))) ->
    F.True_(marks_right(Bool.or(Bool.not(b), flag), P.set(maps, m, M.Sheet{new, c, u}), copy, unsaved, i)):
  match b:
    case False{}:
      {==}
    case True{}:
      %Equal.sym(Nat, new, old, F.eq_true(new, old, q)) : F.True_(marks_right(flag, P.set(maps, m, M.Sheet{_, c, u}), copy, unsaved, i))
      %P.same_to(maps, m, M.Sheet{old, c, u}, there) : F.True_(marks_right(flag, _, copy, unsaved, i))
      h

# EVERY STEP ON A MAP

def marks_of(editor: M.Editor, +i: Nat) -> Bool:
  match editor:
    case M.Editor{+maps, +copy, unsaved, flag}:
      marks_right(flag, maps, copy, unsaved, i)

def flag_of(editor: M.Editor, renamed: Bool) -> Bool:
  match editor:
    case M.Editor{maps, copy, _, flag}:
      flag_right(flag, renamed, maps, copy)

def maps_of(editor: M.Editor) -> List<&2, M.Sheet>:
  match editor:
    case M.Editor{maps, _, _, _}:
      maps

def copy_of(editor: M.Editor) -> List<&2, M.Sheet>:
  match editor:
    case M.Editor{_, copy, _, _}:
      copy

def keeps_marks(what: M.Act, now: M.Sheet, +flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat,
    +there: P.Is(maps, m, now), +h: F.True_(marks_right(flag, maps, copy, unsaved, i))) ->
    F.True_(marks_of(M.act(what, now, M.Editor{maps, copy, unsaved, flag}, m), i)):
  match what now:
    case M.Open{} M.Sheet{+n, +c, +u}:
      compared(flag, maps, copy, unsaved, m, i, n, c, u, there, opened(flag, maps, copy, unsaved, m, i, h))
    case M.Change{+d, +more} M.Sheet{+n, +c, +u}:
      +new = {M.Sheet{n, d, Nat.add(more, u)} : M.Sheet}
      compared(flag, P.set(maps, m, new), copy, unsaved, m, i, n, d, Nat.add(more, u), P.now_there(maps, m, new, n, c, u, there),
        changed(flag, maps, copy, unsaved, m, i, n, c, u, d, Nat.add(more, u), there, h))
    case M.Undo{+d} M.Sheet{+n, +c, +u}:
      +new = {M.Sheet{n, d, u} : M.Sheet}
      compared(flag, P.set(maps, m, new), copy, unsaved, m, i, n, d, u, P.now_there(maps, m, new, n, c, u, there),
        changed(flag, maps, copy, unsaved, m, i, n, c, u, d, u, there, h))
    case M.Rename{+new} M.Sheet{+old, +c, +u}:
      renamed(Nat.is_eq(new, old), flag, maps, copy, unsaved, m, i, new, old, c, u, {==}, there, h)
    case M.Delete{} M.Sheet{_, _, _}:
      {==}
    case M.Open{} M.Gone{}:
      h
    case M.Change{_, _} M.Gone{}:
      h
    case M.Undo{_} M.Gone{}:
      h
    case M.Rename{_} M.Gone{}:
      h
    case M.Delete{} M.Gone{}:
      h

# Whether a map was renamed since the last save, after this too.
def renames(what: M.Act, before: Bool) -> Bool:
  match what:
    case M.Rename{_}:
      True{}
    case _:
      before

def flag_set(flag: Bool, +renamed: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +m: Nat, +new: M.Sheet, -n: Nat, -c: Nat, -u: Nat,
    there: P.Is(maps, m, M.Sheet{n, c, u}), h: F.True_(flag_right(flag, renamed, maps, copy))) -> F.True_(flag_right(flag, renamed, P.set(maps, m, new), copy)):
  match flag:
    case False{}:
      {==}
    case True{}:
      F.in_right(renamed, A.gone_or_new(maps, copy), A.gone_or_new(P.set(maps, m, new), copy), h, x => A.still_set(maps, m, copy, new, n, c, u, there, x))

def flag_deleted(flag: Bool, +renamed: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, -n: Nat, -c: Nat, -u: Nat,
    there: P.Is(maps, m, M.Sheet{n, c, u}), marks: F.True_(marks_right(flag, maps, copy, unsaved, i)), h: F.True_(flag_right(flag, renamed, maps, copy))) ->
    F.True_(Bool.or(renamed, A.gone_or_new(P.set(maps, m, M.Gone{}), copy))):
  match flag:
    case False{}:
      F.right(renamed, A.gone_or_new(P.set(maps, m, M.Gone{}), copy),
        A.after_delete(maps, m, copy, n, c, u, there, F.first(P.same_names(maps, copy), marked_right(maps, copy, unsaved, i), marks)))
    case True{}:
      F.in_right(renamed, A.gone_or_new(maps, copy), A.gone_or_new(P.set(maps, m, M.Gone{}), copy), h, x => A.still_set(maps, m, copy, M.Gone{}, n, c, u, there, x))

def flag_added(flag: Bool, +renamed: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +i: Nat, +new: M.Sheet,
    marks: F.True_(marks_right(flag, maps, copy, unsaved, i)), h: F.True_(flag_right(flag, renamed, maps, copy))) ->
    F.True_(Bool.or(renamed, A.gone_or_new(A.add(maps, new), copy))):
  match flag:
    case False{}:
      F.right(renamed, A.gone_or_new(A.add(maps, new), copy),
        A.after_add(maps, copy, new, F.first(P.same_names(maps, copy), marked_right(maps, copy, unsaved, i), marks)))
    case True{}:
      F.in_right(renamed, A.gone_or_new(maps, copy), A.gone_or_new(A.add(maps, new), copy), h, x => A.still_add(maps, copy, new, x))

def keeps_flag(what: M.Act, now: M.Sheet, +flag: Bool, +maps: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat, +renamed: Bool,
    +there: P.Is(maps, m, now), +marks: F.True_(marks_right(flag, maps, copy, unsaved, i)), +h: F.True_(flag_right(flag, renamed, maps, copy))) ->
    F.True_(flag_of(M.act(what, now, M.Editor{maps, copy, unsaved, flag}, m), renames(what, renamed))):
  match what now:
    case M.Open{} M.Sheet{_, _, _}:
      h
    case M.Change{+d, +more} M.Sheet{+n, +c, +u}:
      flag_set(flag, renamed, maps, copy, m, M.Sheet{n, d, Nat.add(more, u)}, n, c, u, there, h)
    case M.Undo{+d} M.Sheet{+n, +c, +u}:
      flag_set(flag, renamed, maps, copy, m, M.Sheet{n, d, u}, n, c, u, there, h)
    case M.Rename{+new} M.Sheet{+old, _, _}:
      F.implies_true(Bool.or(Nat.is_ne(new, old), flag))
    case M.Delete{} M.Sheet{+n, +c, +u}:
      flag_deleted(flag, renamed, maps, copy, unsaved, m, i, n, c, u, there, marks, h)
    case M.Open{} M.Gone{}:
      h
    case M.Change{_, _} M.Gone{}:
      h
    case M.Undo{_} M.Gone{}:
      h
    case M.Rename{_} M.Gone{}:
      F.implies_true(flag)
    case M.Delete{} M.Gone{}:
      h

# The maps become what the laws' word `after` says.
def act_maps(what: M.Act, now: M.Sheet, -flag: Bool, +maps: List<&2, M.Sheet>, -copy: List<&2, M.Sheet>, -unsaved: List<&2, Nat>, +m: Nat, there: P.Is(maps, m, now)) ->
    {maps_of(M.act(what, now, M.Editor{maps, copy, unsaved, flag}, m)) == P.set(maps, m, L.after(what, now)) : List<&2, M.Sheet>}:
  match what now:
    case M.Open{} M.Sheet{n, c, u}:
      P.same_to(maps, m, M.Sheet{n, c, u}, there)
    case M.Change{_, _} M.Sheet{_, _, _}:
      {==}
    case M.Undo{_} M.Sheet{_, _, _}:
      {==}
    case M.Rename{_} M.Sheet{_, _, _}:
      {==}
    case M.Delete{} M.Sheet{_, _, _}:
      {==}
    case M.Open{} M.Gone{}:
      P.same_to(maps, m, M.Gone{}, there)
    case M.Change{_, _} M.Gone{}:
      P.same_to(maps, m, M.Gone{}, there)
    case M.Undo{_} M.Gone{}:
      P.same_to(maps, m, M.Gone{}, there)
    case M.Rename{_} M.Gone{}:
      P.same_to(maps, m, M.Gone{}, there)
    case M.Delete{} M.Gone{}:
      P.same_to(maps, m, M.Gone{}, there)

# The copy stays.
def act_copy(what: M.Act, now: M.Sheet, -flag: Bool, -maps: List<&2, M.Sheet>, -copy: List<&2, M.Sheet>, -unsaved: List<&2, Nat>, -m: Nat) ->
    {copy_of(M.act(what, now, M.Editor{maps, copy, unsaved, flag}, m)) == copy : List<&2, M.Sheet>}:
  match what now:
    case M.Open{} M.Sheet{_, _, _}:
      {==}
    case M.Change{_, _} M.Sheet{_, _, _}:
      {==}
    case M.Undo{_} M.Sheet{_, _, _}:
      {==}
    case M.Rename{_} M.Sheet{_, _, _}:
      {==}
    case M.Delete{} M.Sheet{_, _, _}:
      {==}
    case M.Open{} M.Gone{}:
      {==}
    case M.Change{_, _} M.Gone{}:
      {==}
    case M.Undo{_} M.Gone{}:
      {==}
    case M.Rename{_} M.Gone{}:
      {==}
    case M.Delete{} M.Gone{}:
      {==}
