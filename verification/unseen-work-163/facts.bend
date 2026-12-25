import Base
import ./subject.bend as M

# Facts about truth values, comparisons and tables that the proofs share.

def True_(-b: Bool) -> Data:
  {b == True{} : Bool}

def is_unit(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def never(e: {False{} == True{} : Bool}) -> Empty:
  %e : is_unit(_)
  Unit{}

def clash(-b: Bool, no: {b == False{} : Bool}, yes: {b == True{} : Bool}) -> Empty:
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

def eq_refl(n: Nat) -> True_(Nat.is_eq(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

def eq_true(a: Nat, b: Nat, h: True_(Nat.is_eq(a, b))) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, never(h))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, never(h))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, eq_true(p, q, h))

def eq_sym(a: Nat, b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      eq_sym(p, q)

# Records are equal when their comparison says so, and the comparison says so of equal ones.

def content_true(a: M.Content, b: M.Content, h: True_(M.same_content(a, b))) -> {a == b : M.Content}:
  match a b:
    case M.Project{x} M.Project{y}:
      Equal.cong(Nat, M.Content, n => M.Project{n}, x, y, eq_true(x, y, h))
    case M.Damaged{x} M.Damaged{y}:
      Equal.cong(Nat, M.Content, n => M.Damaged{n}, x, y, eq_true(x, y, h))
    case M.Barred{x} M.Barred{y}:
      Equal.cong(Nat, M.Content, n => M.Barred{n}, x, y, eq_true(x, y, h))
    case M.Project{x} M.Damaged{y}:
      Empty.absurd({M.Project{x} == M.Damaged{y} : M.Content}, never(h))
    case M.Project{x} M.Barred{y}:
      Empty.absurd({M.Project{x} == M.Barred{y} : M.Content}, never(h))
    case M.Damaged{x} M.Project{y}:
      Empty.absurd({M.Damaged{x} == M.Project{y} : M.Content}, never(h))
    case M.Damaged{x} M.Barred{y}:
      Empty.absurd({M.Damaged{x} == M.Barred{y} : M.Content}, never(h))
    case M.Barred{x} M.Project{y}:
      Empty.absurd({M.Barred{x} == M.Project{y} : M.Content}, never(h))
    case M.Barred{x} M.Damaged{y}:
      Empty.absurd({M.Barred{x} == M.Damaged{y} : M.Content}, never(h))

def content_refl(a: M.Content) -> True_(M.same_content(a, a)):
  match a:
    case M.Project{x}:
      eq_refl(x)
    case M.Damaged{x}:
      eq_refl(x)
    case M.Barred{x}:
      eq_refl(x)

def file_true(a: M.Manifest, b: M.Manifest, +h: True_(M.same_file(a, b))) -> {a == b : M.Manifest}:
  match a b:
    case M.Manifest{+i, +x} M.Manifest{+j, +y}:
      %eq_true(i, j, first(Nat.is_eq(i, j), M.same_content(x, y), h)) :
        {M.Manifest{i, x} == M.Manifest{_, y} : M.Manifest}
      Equal.cong(M.Content, M.Manifest, c => M.Manifest{i, c}, x, y,
        content_true(x, y, second(Nat.is_eq(i, j), M.same_content(x, y), h)))

def file_refl(a: M.Manifest) -> True_(M.same_file(a, a)):
  match a:
    case M.Manifest{+i, +x}:
      both(Nat.is_eq(i, i), M.same_content(x, x), eq_refl(i), content_refl(x))

def version_true(a: M.Version, b: M.Version, +h: True_(M.same_version(a, b))) -> {a == b : M.Version}:
  match a b:
    case M.Version{+f, +x} M.Version{+g, +y}:
      %eq_true(f, g, first(Nat.is_eq(f, g), M.same_file(x, y), h)) :
        {M.Version{f, x} == M.Version{_, y} : M.Version}
      Equal.cong(M.Manifest, M.Version, c => M.Version{f, c}, x, y,
        file_true(x, y, second(Nat.is_eq(f, g), M.same_file(x, y), h)))

def version_refl(a: M.Version) -> True_(M.same_version(a, a)):
  match a:
    case M.Version{+f, +x}:
      both(Nat.is_eq(f, f), M.same_file(x, x), eq_refl(f), file_refl(x))

def found_true(a: Maybe<&2, M.Version>, b: Maybe<&2, M.Version>, h: True_(M.same_found(a, b))) ->
    {a == b : Maybe<&2, M.Version>}:
  match a b:
    case None{} None{}:
      {==}
    case Some{x} Some{y}:
      Equal.cong(M.Version, Maybe<&2, M.Version>, v => Some{v}, x, y, version_true(x, y, h))
    case None{} Some{y}:
      Empty.absurd({None{} == Some{y} : Maybe<&2, M.Version>}, never(h))
    case Some{x} None{}:
      Empty.absurd({Some{x} == None{} : Maybe<&2, M.Version>}, never(h))

def found_refl(a: Maybe<&2, M.Version>) -> True_(M.same_found(a, a)):
  match a:
    case None{}:
      {==}
    case Some{x}:
      version_refl(x)

def leads_true(place: Maybe<&2, Nat>, f: Nat, h: True_(M.leads_to(place, f))) ->
    {place == Some{f} : Maybe<&2, Nat>}:
  match place:
    case None{}:
      Empty.absurd({None{} == Some{f} : Maybe<&2, Nat>}, never(h))
    case Some{g}:
      Equal.cong(Nat, Maybe<&2, Nat>, x => Some{x}, g, f, eq_true(g, f, h))
