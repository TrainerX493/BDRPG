import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./refute.bend as R

# Editor 1 says Yes over an unreadable file, which leaves a copy. While its next save writes the
# new file, that copy goes.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}], R.start()),
      1n, M.Yes{}, 7n, 101n), 1n, M.Save{}, 3n, 102n)

def none_left(+more: List<&2, M.Content>, same: {Nil{} == List.append(&2, M.Content, more, [M.Damaged{7n}]) : List<&2, M.Content>}) ->
    Empty:
  match more:
    case Nil{}:
      F.clash(True{}, Equal.cong(List<&2, M.Content>, Bool, x => List.is_empty(&2, M.Content, x), Nil{}, [M.Damaged{7n}], same), {==})
    case Con{+first, +rest}:
      F.clash(True{}, Equal.cong(List<&2, M.Content>, Bool, x => List.is_empty(&2, M.Content, x), Nil{},
        first <> List.append(&2, M.Content, rest, [M.Damaged{7n}]), same), {==})

def before() -> {M.kept_of(M.folder(M.run(history()), 3n)) == [M.Damaged{7n}] : List<&2, M.Content>}:
  {==}

def after() -> {M.kept_of(M.folder(M.run(M.Go{1n, 102n} <> history()), 3n)) == Nil{} : List<&2, M.Content>}:
  {==}

def gone(-stays: Type, -old: List<&2, M.Content>, -new: List<&2, M.Content>, before: {old == [M.Damaged{7n}] : List<&2, M.Content>},
    after: {new == Nil{} : List<&2, M.Content>}, left: Pair(stays, L.Keeps(old, new))) -> Empty:
  (_, keeps) = left
  (more, same) = keeps
  none_left(more, %after : {_ == List.append(&2, M.Content, more, [M.Damaged{7n}]) : List<&2, M.Content>};
    %before : {new == List.append(&2, M.Content, more, _) : List<&2, M.Content>};
    same)

def refuted(claim: R.Law1()) -> Empty:
  gone(L.Stays(M.at(M.run(history()), 3n), M.at(M.run(M.Go{1n, 102n} <> history()), 3n), M.run(history())), M.kept_of(M.folder(M.run(history()), 3n)),
    M.kept_of(M.folder(M.run(M.Go{1n, 102n} <> history()), 3n)), before(), after(),
    R.leaves(history(), 1n, 102n, 3n, 3n, claim(history())(M.Go{1n, 102n})(3n)(3n)))
