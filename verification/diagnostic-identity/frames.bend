import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./lookup.bend as Q
import ./rank.bend as R
import ./history.bend as H

def rows(page: Maybe<&2, M.Page>) -> List<&2, M.Row>:
  match page:
    case None{}:
      Nil{}
    case Some{M.Page{_, _, _, rs, f}}:
      M.visible(rs, f)

def inspected(d: M.Display) -> Maybe<&2, M.Target>:
  match d:
    case M.Absent{}:
      None{}
    case M.Showing{_, _, t, _}:
      t

def highlighted(d: M.Display) -> Maybe<&2, M.Identity>:
  match d:
    case M.Absent{}:
      None{}
    case M.Showing{_, _, _, k}:
      k

# A choice can change inspection and selection, never the most recent page's map or revision.
def on_page(page: Maybe<&2, M.Page>, +d: M.Display) -> M.Display:
  match page:
    case None{}:
      M.Absent{}
    case Some{M.Page{m, r, _, _, _}}:
      M.Showing{m, r, inspected(d), highlighted(d)}

def Aligned(-page: Maybe<&2, M.Page>, -d: M.Display) -> Type:
  {on_page(page, d) == d : M.Display}

def frame(status: M.Status, page: Maybe<&2, M.Page>, +past: List<&2, S.Fact>) -> M.Frame:
  M.Frame{M.Observation{status, S.display(past)}, rows(page), H.tabs(past)}

def Progress(-before: M.Frame, -entry: M.Entry, -past: List<&2, S.Fact>, -event: S.Fact,
    -page: Maybe<&2, M.Page>) -> Type:
  {frame(S.status(event), page, event <> past) == M.step(entry, before) : M.Frame} &
    Aligned(page, S.display(event <> past))

def publish(page: M.Page, +past: List<&2, S.Fact>, -status: M.Status) ->
    Progress(frame(status, S.latest(past), past), M.Publish{page}, past, S.Listing{page}, Some{page}):
  match page:
    case M.Page{+m, +r, +t, +rs, +f}:
      +prior = S.preference(past, m, r, S.object(t))
      -slots = H.tabs(past)
      -shown = M.visible(rs, f)
      -out = {M.Showing{m, r, t, S.selection(S.rank(rs, f, t, prior))} : M.Display}
      -rhs = M.step(M.Publish{page}, frame(status, S.latest(past), past))
      %R.selection(rs, f, t, prior) :
        {M.Frame{M.Observation{M.Published{}, M.Showing{m, r, t, _}}, shown, M.save(prior, m, r, t, slots)} ==
          rhs : M.Frame} & Aligned(Some{page}, out)
      %H.recall(past, m, r, t) :
        {M.Frame{M.Observation{M.Published{}, M.Showing{m, r, t, R.selected(shown, t, _)}}, shown,
          M.save(_, m, r, t, slots)} == rhs : M.Frame} & Aligned(Some{page}, out)
      ({==}, {==})

def choice_result(result: Result<&2, &2, M.Status, M.Pick>, -m: Nat, -r: Nat, -t: Maybe<&2, M.Target>,
    -rs: List<&2, M.Row>, -f: Maybe<&2, M.Problem>, -past: List<&2, S.Fact>, -status: M.Status,
    -i: Nat, -j: Maybe<&2, Nat>,
    eq: {result == M.resolve(List.get(&2, M.Row, M.visible(rs, f), i), j) : Result<&2, &2, M.Status, M.Pick>},
    aligned: Aligned(Some{M.Page{m, r, t, rs, f}}, S.display(past))) ->
    Progress(frame(status, Some{M.Page{m, r, t, rs, f}}, past), M.Choose{i, j}, past, Q.event(result, m, r),
      Some{M.Page{m, r, t, rs, f}}):
  match result:
    case Fail{why}:
      -page = {Some{M.Page{m, r, t, rs, f}} : Maybe<&2, M.Page>}
      -shown = M.visible(rs, f)
      -slots = H.tabs(past)
      -old = on_page(page, S.display(past))
      %aligned :
        {M.Frame{M.Observation{why, _}, shown, slots} ==
          M.step(M.Choose{i, j}, M.Frame{M.Observation{status, _}, shown, slots}) : M.Frame} & Aligned(page, _)
      %eq : {M.Frame{M.Observation{why, old}, shown, slots} ==
          M.choose(_, m, r, old, shown, slots) : M.Frame} & Aligned(page, old)
      ({==}, {==})
    case Done{M.Pick{who, key}}:
      -page = {Some{M.Page{m, r, t, rs, f}} : Maybe<&2, M.Page>}
      -shown = M.visible(rs, f)
      -slots = H.tabs(past)
      -old = on_page(page, S.display(past))
      -out = {M.Showing{m, r, who, Some{key}} : M.Display}
      -next = frame(M.Accepted{}, page, S.Picked{m, r, who, key} <> past)
      %aligned : {next == M.step(M.Choose{i, j}, M.Frame{M.Observation{status, _}, shown, slots}) : M.Frame} &
        Aligned(page, out)
      %eq : {next == M.choose(_, m, r, old, shown, slots) : M.Frame} & Aligned(page, out)
      ({==}, {==})

def choice(page: Maybe<&2, M.Page>, -past: List<&2, S.Fact>, -status: M.Status, +i: Nat, +j: Maybe<&2, Nat>,
    aligned: Aligned(page, S.display(past))) ->
    Progress(frame(status, page, past), M.Choose{i, j}, past, S.resolve(page, i, j), page):
  match page:
    case None{}:
      -slots = H.tabs(past)
      %aligned : {M.Frame{M.Observation{M.NoPage{}, _}, Nil{}, slots} ==
        M.step(M.Choose{i, j}, M.Frame{M.Observation{status, _}, Nil{}, slots}) : M.Frame} & Aligned(None{}, _)
      ({==}, {==})
    case Some{M.Page{m, r, t, +rs, +f}}:
      -before = frame(status, page, past)
      +row = List.get(&2, M.Row, M.visible(rs, f), i)
      %Q.lookup(rs, f, i, 0n) : Progress(before, M.Choose{i, j}, past, S.record(_, j, m, r), page)
      %Q.record(row, j, m, r) : Progress(before, M.Choose{i, j}, past, _, page)
      choice_result(M.resolve(row, j), m, r, t, rs, f, past, status, i, j, {==}, aligned)

def latest_result(result: Result<&2, &2, M.Status, M.Pick>, -m: Nat, -r: Nat, -past: List<&2, S.Fact>) ->
    {S.latest(past) == S.latest(Q.event(result, m, r) <> past) : Maybe<&2, M.Page>}:
  match result:
    case Fail{_}:
      {==}
    case Done{M.Pick{_, _}}:
      {==}

def latest_choice(page: Maybe<&2, M.Page>, +i: Nat, +j: Maybe<&2, Nat>, -past: List<&2, S.Fact>) ->
    {S.latest(past) == S.latest(S.resolve(page, i, j) <> past) : Maybe<&2, M.Page>}:
  match page:
    case None{}:
      {==}
    case Some{M.Page{m, r, _, rs, f}}:
      +row = S.at(rs, f, i, 0n)
      %Q.record(row, j, m, r) : {S.latest(past) == S.latest(_ <> past) : Maybe<&2, M.Page>}
      latest_result(M.resolve(row, j), m, r, past)

def step(entry: M.Entry, +past: List<&2, S.Fact>, -status: M.Status, aligned: Aligned(S.latest(past), S.display(past))) ->
    Progress(frame(status, S.latest(past), past), entry, past, S.fact(entry, past), S.latest(S.fact(entry, past) <> past)):
  match entry:
    case M.Publish{page}:
      publish(page, past, status)
    case M.Choose{+i, +j}:
      %latest_choice(S.latest(past), i, j, past) :
        Progress(frame(status, S.latest(past), past), entry, past, S.fact(entry, past), _)
      choice(S.latest(past), past, status, i, j, aligned)
