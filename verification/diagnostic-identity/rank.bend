import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./codes.bend as C

def any(hit: Bool, -rest: Bool) ->
    {List.any.if(u => rest, hit) == Bool.or(hit, rest) : Bool}:
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

def contains(ts: List<&2, M.Target>, +x: M.Target) ->
    {List.contains(~M.Target, ~M.same_target, ts, x) == S.mentions(ts, S.object(Some{x})) : Bool}:
  match ts:
    case Nil{}:
      {==}
    case Con{+h, +rest}:
      -lhs = List.contains(~M.Target, ~M.same_target, ts, x)
      %C.inspection(Some{h}, Some{x}) : {lhs == Bool.or(_, S.mentions(rest, S.object(Some{x}))) : Bool}
      %contains(rest, x) : {lhs == Bool.or(M.same_target(h, x), _) : Bool}
      any(M.same_target(h, x), List.contains(~M.Target, ~M.same_target, rest, x))

def excludes_map(ts: List<&2, M.Target>) -> {False{} == S.mentions(ts, S.object(None{})) : Bool}:
  match ts:
    case Nil{}:
      {==}
    case Con{h, rest}:
      %C.inspection(Some{h}, None{}) : {False{} == Bool.or(_, S.mentions(rest, S.object(None{}))) : Bool}
      excludes_map(rest)

def exact(rows: List<&2, M.Row>, prior: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  Maybe.bind(&2, M.Identity, M.Identity, prior, k => M.first(rows, M.Exact{k}))

def subject(rows: List<&2, M.Row>, t: Maybe<&2, M.Target>) -> Maybe<&2, M.Identity>:
  Maybe.bind(&2, M.Target, M.Identity, t, x => M.first(rows, M.Subject{x}))

def related(rows: List<&2, M.Row>, t: Maybe<&2, M.Target>) -> Maybe<&2, M.Identity>:
  Maybe.bind(&2, M.Target, M.Identity, t, x => M.first(rows, M.Related{x}))

def direct(+t: Maybe<&2, M.Target>, s: Maybe<&2, M.Target>) -> Bool:
  Maybe.is_some(&2, M.Target, t) && S.equal(S.object(t), S.object(s))

def prepend(yes: Bool, k: M.Identity, later: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  Bool.pick(Maybe<&2, M.Identity>, yes, Some{k}, later)

def exact_head(prior: Maybe<&2, M.Identity>, k: M.Identity, -rel: List<&2, M.Target>, -rest: List<&2, M.Row>) ->
    {exact(M.Row{k, rel} <> rest, prior) == prepend(S.pinned(prior, k), k, exact(rest, prior)) : Maybe<&2, M.Identity>}:
  match prior k:
    case None{} _:
      {==}
    case Some{wanted} M.Identity{p, s, d}:
      %C.identity(wanted, k) : {exact(M.Row{k, rel} <> rest, prior) ==
        prepend(_, k, exact(rest, prior)) : Maybe<&2, M.Identity>}
      {==}

def subject_head(t: Maybe<&2, M.Target>, -p: M.Problem, s: Maybe<&2, M.Target>, -d: M.Direction,
    -rel: List<&2, M.Target>, -rest: List<&2, M.Row>) ->
    {subject(M.Row{M.Identity{p, s, d}, rel} <> rest, t) ==
      prepend(direct(t, s), M.Identity{p, s, d}, subject(rest, t)) : Maybe<&2, M.Identity>}:
  match t:
    case None{}:
      {==}
    case Some{x}:
      -k = {M.Identity{p, s, d} : M.Identity}
      %C.inspection(Some{x}, s) : {subject(M.Row{k, rel} <> rest, t) ==
        prepend(_, k, subject(rest, t)) : Maybe<&2, M.Identity>}
      {==}

def related_head(t: Maybe<&2, M.Target>, k: M.Identity, rel: List<&2, M.Target>, -rest: List<&2, M.Row>) ->
    {related(M.Row{k, rel} <> rest, t) ==
      prepend(S.mentions(rel, S.object(t)), k, related(rest, t)) : Maybe<&2, M.Identity>}:
  match t k:
    case None{} _:
      %excludes_map(rel) : {None{} == prepend(_, k, None{}) : Maybe<&2, M.Identity>}
      {==}
    case Some{x} M.Identity{p, s, d}:
      %contains(rel, x) : {related(M.Row{k, rel} <> rest, t) ==
        prepend(_, k, related(rest, t)) : Maybe<&2, M.Identity>}
      {==}

def prefer(value: Nat, found: Maybe<&2, M.Identity>, rest: S.Best) -> S.Best:
  match found:
    case None{}:
      rest
    case Some{k}:
      S.Best{value, Some{k}}

def best(x: Maybe<&2, M.Identity>, y: Maybe<&2, M.Identity>, z: Maybe<&2, M.Identity>) -> S.Best:
  prefer(3n, x, prefer(2n, y, prefer(1n, z, S.Best{0n, None{}})))

def grade(a: Bool, b: Bool, c: Bool) -> Nat:
  Bool.pick(Nat, a, 3n, Bool.pick(Nat, b, 2n, Bool.pick(Nat, c, 1n, 0n)))

# A new head wins ties within its highest matching class, never over a higher class.
def order(a: Bool, b: Bool, c: Bool, x: Maybe<&2, M.Identity>, y: Maybe<&2, M.Identity>,
    z: Maybe<&2, M.Identity>, -k: M.Identity) ->
    {best(prepend(a, k, x), prepend(b, k, y), prepend(c, k, z)) ==
      S.better(grade(a, b, c), k, best(x, y, z)) : S.Best}:
  match a b c x y z:
    case True{} _ _ Some{_} _ _:
      {==}
    case True{} _ _ None{} Some{_} _:
      {==}
    case True{} _ _ None{} None{} Some{_}:
      {==}
    case True{} _ _ None{} None{} None{}:
      {==}
    case False{} True{} _ Some{_} _ _:
      {==}
    case False{} True{} _ None{} Some{_} _:
      {==}
    case False{} True{} _ None{} None{} Some{_}:
      {==}
    case False{} True{} _ None{} None{} None{}:
      {==}
    case False{} False{} True{} Some{_} _ _:
      {==}
    case False{} False{} True{} None{} Some{_} _:
      {==}
    case False{} False{} True{} None{} None{} Some{_}:
      {==}
    case False{} False{} True{} None{} None{} None{}:
      {==}
    case False{} False{} False{} Some{_} _ _:
      {==}
    case False{} False{} False{} None{} Some{_} _:
      {==}
    case False{} False{} False{} None{} None{} Some{_}:
      {==}
    case False{} False{} False{} None{} None{} None{}:
      {==}

def searches(+rows: List<&2, M.Row>, +t: Maybe<&2, M.Target>, prior: Maybe<&2, M.Identity>) -> S.Best:
  best(exact(rows, prior), subject(rows, t), related(rows, t))

def ignored(-k: M.Identity, tail: S.Best) -> {tail == S.better(0n, k, tail) : S.Best}:
  match tail:
    case S.Best{_, _}:
      {==}

def filter_head(keep: Bool, +p: M.Problem, +s: Maybe<&2, M.Target>, +d: M.Direction,
    +rel: List<&2, M.Target>, +rest: List<&2, M.Row>, +t: Maybe<&2, M.Target>, +prior: Maybe<&2, M.Identity>) ->
    {searches(List.filter.put(M.Row, M.Row{M.Identity{p, s, d}, rel}, rest, keep), t, prior) ==
      S.better(Bool.pick(Nat, keep,
        grade(S.pinned(prior, M.Identity{p, s, d}), direct(t, s), S.mentions(rel, S.object(t))), 0n),
        M.Identity{p, s, d}, searches(rest, t, prior)) : S.Best}:
  match keep:
    case False{}:
      ignored(M.Identity{p, s, d}, searches(rest, t, prior))
    case True{}:
      +k = {M.Identity{p, s, d} : M.Identity}
      -h = {M.Row{k, rel} : M.Row}
      -rhs = S.better(grade(S.pinned(prior, k), direct(t, s), S.mentions(rel, S.object(t))), k, searches(rest, t, prior))
      %Equal.sym(Maybe<&2, M.Identity>, exact(h <> rest, prior), prepend(S.pinned(prior, k), k, exact(rest, prior)),
        exact_head(prior, k, rel, rest)) : {best(_, subject(h <> rest, t), related(h <> rest, t)) == rhs : S.Best}
      -x = prepend(S.pinned(prior, k), k, exact(rest, prior))
      %Equal.sym(Maybe<&2, M.Identity>, subject(h <> rest, t), prepend(direct(t, s), k, subject(rest, t)),
        subject_head(t, p, s, d, rel, rest)) : {best(x, _, related(h <> rest, t)) == rhs : S.Best}
      -y = prepend(direct(t, s), k, subject(rest, t))
      %Equal.sym(Maybe<&2, M.Identity>, related(h <> rest, t), prepend(S.mentions(rel, S.object(t)), k, related(rest, t)),
        related_head(t, k, rel, rest)) : {best(x, y, _) == rhs : S.Best}
      order(S.pinned(prior, k), direct(t, s), S.mentions(rel, S.object(t)),
        exact(rest, prior), subject(rest, t), related(rest, t), k)

def no_rows(t: Maybe<&2, M.Target>, prior: Maybe<&2, M.Identity>) ->
    {searches(Nil{}, t, prior) == S.Best{0n, None{}} : S.Best}:
  match t prior:
    case None{} None{}:
      {==}
    case None{} Some{_}:
      {==}
    case Some{_} None{}:
      {==}
    case Some{_} Some{_}:
      {==}

def rank(rows: List<&2, M.Row>, +f: Maybe<&2, M.Problem>, +t: Maybe<&2, M.Target>, +prior: Maybe<&2, M.Identity>) ->
    {searches(M.visible(rows, f), t, prior) == S.rank(rows, f, t, prior) : S.Best}:
  match rows:
    case Nil{}:
      %C.empty(f) : {searches(_, t, prior) == S.Best{0n, None{}} : S.Best}
      no_rows(t, prior)
    case Con{M.Row{M.Identity{+p, +s, +d}, +rel}, +rest}:
      -k = {M.Identity{p, s, d} : M.Identity}
      -head = {M.Row{k, rel} : M.Row}
      -shown = List.filter.put(M.Row, head, M.visible(rest, f), S.offered(f, p))
      %Equal.sym(List<&2, M.Row>, M.visible(rows, f), shown, C.visible(p, s, d, rel, rest, f)) :
        {searches(_, t, prior) == S.rank(rows, f, t, prior) : S.Best}
      %rank(rest, f, t, prior) : {searches(shown, t, prior) == S.better(S.priority(head, f, t, prior), k, _) : S.Best}
      filter_head(S.offered(f, p), p, s, d, rel, M.visible(rest, f), t, prior)

def forget_score(x: Maybe<&2, M.Identity>, y: Maybe<&2, M.Identity>, z: Maybe<&2, M.Identity>) ->
    {Maybe.or(&2, M.Identity, x, Maybe.or(&2, M.Identity, y, z)) == S.selection(best(x, y, z)) : Maybe<&2, M.Identity>}:
  match x y z:
    case Some{_} _ _:
      {==}
    case None{} Some{_} _:
      {==}
    case None{} None{} Some{_}:
      {==}
    case None{} None{} None{}:
      {==}

def fallback(-rows: List<&2, M.Row>, t: Maybe<&2, M.Target>) ->
    {Maybe.bind(&2, M.Target, M.Identity, t, x => M.fallback(rows, x)) ==
      Maybe.or(&2, M.Identity, subject(rows, t), related(rows, t)) : Maybe<&2, M.Identity>}:
  match t:
    case None{}:
      {==}
    case Some{_}:
      {==}

def selected(+rows: List<&2, M.Row>, +t: Maybe<&2, M.Target>, +prior: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  Maybe.or(&2, M.Identity, exact(rows, prior), Maybe.bind(&2, M.Target, M.Identity, t, x => M.fallback(rows, x)))

def selection(+rows: List<&2, M.Row>, +f: Maybe<&2, M.Problem>, +t: Maybe<&2, M.Target>,
    +prior: Maybe<&2, M.Identity>) ->
    {selected(M.visible(rows, f), t, prior) == S.selection(S.rank(rows, f, t, prior)) : Maybe<&2, M.Identity>}:
  +shown = M.visible(rows, f)
  -lhs = selected(shown, t, prior)
  %rank(rows, f, t, prior) : {lhs == S.selection(_) : Maybe<&2, M.Identity>}
  %forget_score(exact(shown, prior), subject(shown, t), related(shown, t)) : {lhs == _ : Maybe<&2, M.Identity>}
  %fallback(shown, t) : {lhs == Maybe.or(&2, M.Identity, exact(shown, prior), _) : Maybe<&2, M.Identity>}
  {==}
