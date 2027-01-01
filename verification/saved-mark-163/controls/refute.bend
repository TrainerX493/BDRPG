import Base
import ./subject.bend as M
import ./statements.bend as L

# What the refutations share. controls.py puts this beside a wrong subject.bend.

# The laws as plain claims. law_is.bend checks that this is what they say.

def All_is_saved() -> Type:
  @start: List<&2, M.Sheet> -> @home: Nat -> @history: List<&2, M.Step> ->
    {M.mark(M.run(start, home, history)) == False{} : Bool} ->
    {M.file(M.run(start, home, history), L.folder(home, history)) ==
      Some{L.project(start, history)} : Maybe<&2, List<&2, M.Sheet>>}

def Goes_away() -> Type:
  @start: List<&2, M.Sheet> -> @home: Nat -> @history: List<&2, M.Step> ->
    {L.project(start, history) == L.saved(start, history) : List<&2, M.Sheet>} ->
    {L.renamed(history) == False{} : Bool} ->
    {M.mark(M.run(start, home, history)) == False{} : Bool}

# Every history is about a project in folder 0. Map 0 is called 1, holds 10 and has used 3 numbers.
# Map 1 is called 2, holds 20 and has used none. The steps are written in the order in which they
# happen.
def start() -> List<&2, M.Sheet>:
  [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}]

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

# COMPARING TWO FILES

def equal_map(a: M.Sheet, b: M.Sheet) -> Bool:
  match a b:
    case M.Sheet{n, c, u} M.Sheet{m, d, v}:
      Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(c, d), Nat.is_eq(u, v)))
    case M.Gone{} M.Gone{}:
      True{}
    case _ _:
      False{}

def equal_maps(a: List<&2, M.Sheet>, b: List<&2, M.Sheet>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{x, a} Con{y, b}:
      Bool.and(equal_map(x, y), equal_maps(a, b))
    case _ _:
      False{}

def equal(a: Maybe<&2, List<&2, M.Sheet>>, b: Maybe<&2, List<&2, M.Sheet>>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{a} Some{b}:
      equal_maps(a, b)
    case _ _:
      False{}

# THE TWO WAYS TO BREAK A LAW

def If(b: Bool) -> Type:
  match b:
    case True{}:
      Unit
    case False{}:
      Empty

def in_the_file(+history: List<&2, M.Step>) -> Maybe<&2, List<&2, M.Sheet>>:
  M.file(M.run(start(), 0n, history), L.folder(0n, history))

def in_the_project(+history: List<&2, M.Step>) -> Maybe<&2, List<&2, M.Sheet>>:
  Some{L.project(start(), history)}

# There is no mark, and the project's file has something else than the project.
def lost(+history: List<&2, M.Step>, no_mark: {M.mark(M.run(start(), 0n, history)) == False{} : Bool},
    itself: {equal(in_the_file(history), in_the_file(history)) == True{} : Bool},
    differs: {equal(in_the_file(history), in_the_project(history)) == False{} : Bool}, claim: All_is_saved()) -> Empty:
  %differs : If(_)
  %claim(start())(0n)(history)(no_mark) : If(equal(in_the_file(history), _))
  %Equal.sym(Bool, equal(in_the_file(history), in_the_file(history)), True{}, itself) : If(_)
  Unit{}

# Everything is as it was saved, no map was renamed since, and there is a mark.
def stays(+history: List<&2, M.Step>, as_saved: {L.project(start(), history) == L.saved(start(), history) : List<&2, M.Sheet>},
    no_new_name: {L.renamed(history) == False{} : Bool},
    marked: {M.mark(M.run(start(), 0n, history)) == True{} : Bool}, claim: Goes_away()) -> Empty:
  %claim(start())(0n)(history)(as_saved)(no_new_name) : If(_)
  %Equal.sym(Bool, M.mark(M.run(start(), 0n, history)), True{}, marked) : If(_)
  Unit{}
