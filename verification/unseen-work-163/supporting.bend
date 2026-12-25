import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./history.bend as Y
import ./free.bend as N
import ./ends.bend as X
import ./proof.bend as Z

# Results that go with the two laws. They are proven, but they aren't part of what is signed.

# 1. NOTHING IS REPLACED THAT ITS EDITOR NEVER SHOWED. This says less than the first law, in
# words that share none of its definitions of what a save may replace.

# This screen names this exact version.
def Names(screen: M.Screen, -version: M.Version) -> Type:
  match screen:
    case M.Opened{_, shown}:
      {shown == version : M.Version}
    case M.Saved{_, shown}:
      {shown == version : M.Version}
    case M.Asks{_, Some{shown}}:
      {shown == version : M.Version}
    case _:
      Empty

# Some step of editor `e` put this version on its screen.
def WasShown(history: List<&2, M.Step>, -e: Nat, -version: M.Version) -> Type:
  match history:
    case Nil{}:
      Empty
    case Con{step, before}:
      Or(Pair({L.who(step) == Some{e} : Maybe<&2, Nat>}, Names(L.showed(step, before), version)),
        WasShown(before, e, version))

def them(who: Maybe<&2, Nat>, +e: Nat, same: F.True_(L.is_them(who, e))) -> {who == Some{e} : Maybe<&2, Nat>}:
  match who:
    case None{}:
      Empty.absurd({None{} == Some{e} : Maybe<&2, Nat>}, F.never(same))
    case Some{+x}:
      Equal.cong(Nat, Maybe<&2, Nat>, y => Some{y}, x, e, F.eq_true(x, e, same))

def acted_by(+step: M.Step, -before: List<&2, M.Step>, +e: Nat, acted: F.True_(L.acted(step, before, e))) ->
    {L.who(step) == Some{e} : Maybe<&2, Nat>}:
  them(L.who(step), e, F.first(L.is_them(L.who(step), e), L.is_new(L.showed(step, before)), acted))

def version_or(m: Maybe<&2, M.Version>, d: M.Version) -> M.Version:
  match m:
    case None{}:
      d
    case Some{v}:
      v

def held_version(held: Maybe<&2, M.Held>, d: M.Version) -> M.Version:
  match held:
    case None{}:
      d
    case Some{M.Held{_, version, _}}:
      version

# The version that a project was last opened or saved as.
def Keeps(held: Maybe<&2, M.Held>, -version: M.Version) -> Type:
  match held:
    case None{}:
      Empty
    case Some{M.Held{_, shown, _}}:
      {shown == version : M.Version}

def held_names(-path: Nat, shown: M.Version, -version: M.Version, keeps: Keeps(L.held(path, shown), version)) ->
    {shown == version : M.Version}:
  match shown:
    case M.Version{_, M.Manifest{_, _}}:
      keeps

def edited_keeps(held: Maybe<&2, M.Held>, -work: Nat, -version: M.Version, keeps: Keeps(L.edited(held, work), version)) ->
    Keeps(held, version):
  match held:
    case None{}:
      keeps
    case Some{M.Held{_, _, _}}:
      keeps

def project_step(acted: Bool, new: M.Screen, +earlier: Maybe<&2, M.Held>, -version: M.Version,
    keeps: Keeps(L.project.newer(acted, new, earlier), version)) ->
    Or(Pair({acted == True{} : Bool}, Names(new, version)), Keeps(earlier, version)):
  match acted new:
    case False{} _:
      Inr{keeps}
    case True{} M.Opened{+path, +shown}:
      Inl{({==}, held_names(path, shown, version, keeps))}
    case True{} M.Saved{+path, +shown}:
      Inl{({==}, held_names(path, shown, version, keeps))}
    case True{} M.Editing{+work}:
      Inr{edited_keeps(earlier, work, version, keeps)}
    case True{} M.Gone{}:
      Empty.absurd(Or(Pair({True{} == True{} : Bool}, Names(M.Gone{}, version)), Keeps(earlier, version)), keeps)
    case True{} M.Same{}:
      Inr{keeps}
    case True{} M.Asks{_, _}:
      Inr{keeps}
    case True{} M.Saving{}:
      Inr{keeps}
    case True{} M.Stopped{}:
      Inr{keeps}

def one_more(-acted: Bool, +step: M.Step, -before: List<&2, M.Step>, +e: Nat, -version: M.Version, -earlier: Type,
    is_acted: {L.acted(step, before, e) == acted : Bool},
    seen: Or(Pair({acted == True{} : Bool}, Names(L.showed(step, before), version)), earlier),
    rest: earlier -> WasShown(before, e, version)) -> WasShown(step <> before, e, version):
  match seen:
    case Inl{(yes, names)}:
      Inl{(acted_by(step, before, e, Equal.trans(Bool, L.acted(step, before, e), acted, True{}, is_acted, yes)), names)}
    case Inr{keeps}:
      Inr{rest(keeps)}

def project_shown(history: List<&2, M.Step>, +e: Nat, -version: M.Version, keeps: Keeps(L.project(history, e), version)) ->
    WasShown(history, e, version):
  match history:
    case Nil{}:
      keeps
    case Con{+step, +before}:
      one_more(L.acted(step, before, e), step, before, e, version, Keeps(L.project(before, e), version), {==},
        project_step(L.acted(step, before, e), L.showed(step, before), L.project(before, e), version, keeps),
        k => project_shown(before, e, version, k))

def screen_step(acted: Bool, -new: M.Screen, -earlier: M.Screen, -version: M.Version,
    names: Names(Bool.pick(M.Screen, acted, new, earlier), version)) ->
    Or(Pair({acted == True{} : Bool}, Names(new, version)), Names(earlier, version)):
  match acted:
    case True{}:
      Inl{({==}, names)}
    case False{}:
      Inr{names}

def screen_shown(history: List<&2, M.Step>, +e: Nat, -version: M.Version, names: Names(L.screen(history, e), version)) ->
    WasShown(history, e, version):
  match history:
    case Nil{}:
      names
    case Con{+step, +before}:
      one_more(L.acted(step, before, e), step, before, e, version, Names(L.screen(before, e), version), {==},
        screen_step(L.acted(step, before, e), L.showed(step, before), L.screen(before, e), version, names),
        k => screen_shown(before, e, version, k))

def before_of(press: Maybe<&2, L.Press>, d: List<&2, M.Step>) -> List<&2, M.Step>:
  match press:
    case None{}:
      d
    case Some{L.Pressed{_, before}}:
      before

def since_of(-a: M.Button, -b: M.Button, -before: List<&2, M.Step>, -since: List<&2, M.Step>,
    same: {Some{L.Pressed{a, before}} == Some{L.Pressed{b, since}} : Maybe<&2, L.Press>}) ->
    {since == before : List<&2, M.Step>}:
  Equal.sym(List<&2, M.Step>, before, since,
    Equal.cong(Maybe<&2, L.Press>, List<&2, M.Step>, m => before_of(m, before), Some{L.Pressed{a, before}},
      Some{L.Pressed{b, since}}, same))

def is_none(press: Maybe<&2, L.Press>) -> Type:
  match press:
    case None{}:
      Unit
    case Some{_}:
      Empty

def none_pressed(-button: M.Button, -since: List<&2, M.Step>, -claim: Type,
    none: {None{} == Some{L.Pressed{button, since}} : Maybe<&2, L.Press>}) -> claim:
  Empty.absurd(claim, %none : is_none(_); Unit{})

def Sooner(-before: List<&2, M.Step>, -since: List<&2, M.Step>, -e: Nat, -version: M.Version, -button: M.Button,
    -earlier: Maybe<&2, L.Press>) -> Type:
  Or(WasShown(before, e, version),
    Pair({earlier == Some{L.Pressed{button, since}} : Maybe<&2, L.Press>}, WasShown(since, e, version)))

def press_step(acted: Bool, new: M.Screen, step: M.Step, -before: List<&2, M.Step>, +e: Nat, -button: M.Button,
    -since: List<&2, M.Step>, -earlier: Maybe<&2, L.Press>, -version: M.Version, shown: WasShown(since, e, version),
    pressed: {L.press.newer(acted, new, step, before, earlier) == Some{L.Pressed{button, since}} : Maybe<&2, L.Press>}) ->
    Sooner(before, since, e, version, button, earlier):
  match acted new step:
    case False{} _ _:
      Inr{(pressed, shown)}
    case True{} M.Saving{} M.Choose{_, M.Save{}}:
      Inl{%since_of(M.Save{}, button, before, since, pressed) : WasShown(_, e, version); shown}
    case True{} M.Saving{} M.Choose{_, M.SaveAs{+to}}:
      Inl{%since_of(M.SaveAs{to}, button, before, since, pressed) : WasShown(_, e, version); shown}
    case True{} M.Saving{} M.Choose{_, M.New{+to}}:
      Inl{%since_of(M.New{to}, button, before, since, pressed) : WasShown(_, e, version); shown}
    case True{} M.Saving{} M.Choose{_, M.Yes{}}:
      Inl{%since_of(M.Yes{}, button, before, since, pressed) : WasShown(_, e, version); shown}
    case True{} M.Saving{} M.Choose{_, M.Edit{_}}:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Saving{} M.Choose{_, M.Open{_}}:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Saving{} M.Choose{_, M.No{}}:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Saving{} M.Go{_, _}:
      Inr{(pressed, shown)}
    case True{} M.Saving{} M.Break{_}:
      Inr{(pressed, shown)}
    case True{} M.Saving{} M.Crash{_}:
      Inr{(pressed, shown)}
    case True{} M.Saving{} M.Rewrite{_, _}:
      Inr{(pressed, shown)}
    case True{} M.Saving{} M.Repoint{_, _}:
      Inr{(pressed, shown)}
    case True{} M.Same{} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Editing{_} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Opened{_, _} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Asks{_, _} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Saved{_, _} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Stopped{} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)
    case True{} M.Gone{} _:
      none_pressed(button, since, Sooner(before, since, e, version, button, earlier), pressed)

def either(-claim: Type, -a: Type, -b: Type, or: Or(claim, Pair(a, b)), else_: a -> b -> claim) -> claim:
  match or:
    case Inl{yes}:
      yes
    case Inr{(x, y)}:
      else_(x)(y)

# What was shown before the button was pressed was shown.
def shown_before(history: List<&2, M.Step>, +e: Nat, -button: M.Button, -since: List<&2, M.Step>, -version: M.Version,
    pressed: {L.press(history, e) == Some{L.Pressed{button, since}} : Maybe<&2, L.Press>},
    shown: WasShown(since, e, version)) -> WasShown(history, e, version):
  match history:
    case Nil{}:
      none_pressed(button, since, WasShown(Nil{}, e, version), pressed)
    case Con{+step, +before}:
      Inr{either(WasShown(before, e, version), {L.press(before, e) == Some{L.Pressed{button, since}} : Maybe<&2, L.Press>},
        WasShown(since, e, version),
        press_step(L.acted(step, before, e), L.showed(step, before), step, before, e, button, since, L.press(before, e), version, shown, pressed),
        p => s => shown_before(before, e, button, since, version, p, s))}

# The save of editor `e` replaced `version`, which no outside program had just put there.
def Old(-history: List<&2, M.Step>, -f: Nat, -version: M.Version) -> Data:
  {M.inside(M.run(history), f) == Some{version} : Maybe<&2, M.Version>}

def Calm(-history: List<&2, M.Step>, -e: Nat, -version: M.Version) -> Data:
  {L.slipped(history, e, version) == False{} : Bool}

def replaced_is.one(-shown: M.Version, -looked: Maybe<&2, M.Version>, -slipped: Bool, -version: M.Version,
    calm: {slipped == False{} : Bool},
    one: Or({version == shown : M.Version}, Pair({looked == Some{shown} : Maybe<&2, M.Version>}, {slipped == True{} : Bool}))) ->
    {Some{shown} == Some{version} : Maybe<&2, M.Version>}:
  match one:
    case Inl{same}:
      Equal.cong(M.Version, Maybe<&2, M.Version>, v => Some{v}, shown, version, Equal.sym(M.Version, version, shown, same))
    case Inr{(_, yes)}:
      Empty.absurd({Some{shown} == Some{version} : Maybe<&2, M.Version>}, F.clash(slipped, calm, yes))

def replaced_is(goal: Maybe<&2, M.Version>, -history: List<&2, M.Step>, -e: Nat, -f: Nat, -version: M.Version,
    calm: Calm(history, e, version), replaced: L.Replaced(Some{version}, goal, history, e, f)) ->
    {goal == Some{version} : Maybe<&2, M.Version>}:
  match goal:
    case None{}:
      Empty.absurd({None{} == Some{version} : Maybe<&2, M.Version>}, replaced)
    case Some{+shown}:
      replaced_is.one(shown, M.inside(L.last(history, e), f), L.slipped(history, e, version), version, calm, replaced)

def met_is(goal: Maybe<&2, M.Version>, -place: Nat, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat, -now: M.Folder,
    -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version),
    met: L.Met(L.Goal{place, goal}, history, e, path, f, now)) -> {goal == Some{version} : Maybe<&2, M.Version>}:
  (_, rest) = met
  (_, rest2) = rest
  (_, replaced) = rest2
  replaced_is(goal, history, e, f, version, calm, %old : L.Replaced(_, goal, history, e, f); replaced)

def some_is(-a: M.Version, -b: M.Version, same: {Some{a} == Some{b} : Maybe<&2, M.Version>}) -> {a == b : M.Version}:
  Equal.cong(Maybe<&2, M.Version>, M.Version, m => version_or(m, a), Some{a}, Some{b}, same)

def no_version(m: Maybe<&2, M.Version>) -> Type:
  match m:
    case None{}:
      Unit
    case Some{_}:
      Empty

def not_none(-b: M.Version, same: {None{} == Some{b} : Maybe<&2, M.Version>}) -> Empty:
  %same : no_version(_)
  Unit{}

def own_kept(held: Maybe<&2, M.Held>, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat, -now: M.Folder,
    -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version),
    met: L.MetOne(L.own(held), history, e, path, f, now)) -> Keeps(held, version):
  match held met:
    case None{} none:
      none
    case Some{M.Held{+place, +shown, _}} Inl{one}:
      some_is(shown, version, met_is(Some{shown}, place, history, e, path, f, now, version, old, calm, one))
    case Some{M.Held{_, +shown, _}} Inr{none}:
      Empty.absurd({shown == version : M.Version}, none)

def home_kept(held: Maybe<&2, M.Held>, led: Bool, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat, -now: M.Folder,
    -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version),
    met: L.MetOne(Bool.pick(List<&2, L.Goal>, led, L.own(held), Nil{}), history, e, path, f, now)) -> Keeps(held, version):
  match led:
    case True{}:
      own_kept(held, history, e, path, f, now, version, old, calm, met)
    case False{}:
      Empty.absurd(Keeps(held, version), met)

def home_kept_at(held: Maybe<&2, M.Held>, +moments: List<&2, M.World>, +to: Nat, -history: List<&2, M.Step>, -e: Nat,
    -path: Nat, -f: Nat, -now: M.Folder, -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version),
    met: L.MetOne(L.home(moments, held, to), history, e, path, f, now)) -> Keeps(held, version):
  match held:
    case None{}:
      met
    case Some{+held}:
      home_kept(Some{held}, L.led_home(moments, held, to), history, e, path, f, now, version, old, calm, met)

def agreed_or_own(screen: M.Screen, +held: Maybe<&2, M.Held>, +moments: List<&2, M.World>, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat,
    -now: M.Folder, -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version),
    met: L.MetOne(L.agreed(screen, moments, held), history, e, path, f, now)) ->
    Or(Names(screen, version), Keeps(held, version)):
  match screen met:
    case M.Asks{+place, None{}} Inl{one}:
      Empty.absurd(Or(Empty, Keeps(held, version)), not_none(version,
        met_is(None{}, place, history, e, path, f, now, version, old, calm, one)))
    case M.Asks{+place, None{}} Inr{rest}:
      Inr{home_kept_at(held, moments, place, history, e, path, f, now, version, old, calm, rest)}
    case M.Asks{+place, Some{+shown}} Inl{one}:
      Inl{some_is(shown, version, met_is(Some{shown}, place, history, e, path, f, now, version, old, calm, one))}
    case M.Asks{+place, Some{_}} Inr{rest}:
      Inr{home_kept_at(held, moments, place, history, e, path, f, now, version, old, calm, rest)}
    case M.Same{} none:
      Empty.absurd(Or(Empty, Keeps(held, version)), none)
    case M.Editing{_} none:
      Empty.absurd(Or(Empty, Keeps(held, version)), none)
    case M.Opened{_, +shown} none:
      Empty.absurd(Or({shown == version : M.Version}, Keeps(held, version)), none)
    case M.Saving{} none:
      Empty.absurd(Or(Empty, Keeps(held, version)), none)
    case M.Saved{_, +shown} none:
      Empty.absurd(Or({shown == version : M.Version}, Keeps(held, version)), none)
    case M.Stopped{} none:
      Empty.absurd(Or(Empty, Keeps(held, version)), none)
    case M.Gone{} none:
      Empty.absurd(Or(Empty, Keeps(held, version)), none)

def either_shown(+before: List<&2, M.Step>, +e: Nat, -version: M.Version,
    or: Or(Names(L.screen(before, e), version), Keeps(L.project(before, e), version))) -> WasShown(before, e, version):
  match or:
    case Inl{names}:
      screen_shown(before, e, version, names)
    case Inr{keeps}:
      project_shown(before, e, version, keeps)

def goal_shown(press: Maybe<&2, L.Press>, +moments: List<&2, M.World>, +history: List<&2, M.Step>, +e: Nat, -path: Nat, -f: Nat, -now: M.Folder,
    -version: M.Version, pressed: {L.press(history, e) == press : Maybe<&2, L.Press>}, old: Old(history, f, version),
    calm: Calm(history, e, version), met: L.MetOne(L.goals(press, moments, e), history, e, path, f, now)) -> WasShown(history, e, version):
  match press met:
    case None{} none:
      Empty.absurd(WasShown(history, e, version), none)
    case Some{L.Pressed{M.Edit{_}, _}} none:
      Empty.absurd(WasShown(history, e, version), none)
    case Some{L.Pressed{M.Open{_}, _}} none:
      Empty.absurd(WasShown(history, e, version), none)
    case Some{L.Pressed{M.No{}, _}} none:
      Empty.absurd(WasShown(history, e, version), none)
    case Some{L.Pressed{M.Save{}, +before}} met:
      shown_before(history, e, M.Save{}, before, version, pressed, project_shown(before, e, version,
        own_kept(L.project(before, e), history, e, path, f, now, version, old, calm, met)))
    case Some{L.Pressed{M.SaveAs{+to}, +before}} Inl{one}:
      Empty.absurd(WasShown(history, e, version), not_none(version,
        met_is(None{}, to, history, e, path, f, now, version, old, calm, one)))
    case Some{L.Pressed{M.SaveAs{+to}, +before}} Inr{met}:
      shown_before(history, e, M.SaveAs{to}, before, version, pressed, project_shown(before, e, version,
        home_kept_at(L.project(before, e), moments, to, history, e, path, f, now, version, old, calm, met)))
    case Some{L.Pressed{M.Yes{}, +before}} met:
      shown_before(history, e, M.Yes{}, before, version, pressed, either_shown(before, e, version,
        agreed_or_own(L.screen(before, e), L.project(before, e), moments, history, e, path, f, now, version, old, calm, met)))
    case Some{L.Pressed{M.New{+to}, _}} Inl{one}:
      Empty.absurd(WasShown(history, e, version), not_none(version,
        met_is(None{}, to, history, e, path, f, now, version, old, calm, one)))
    case Some{L.Pressed{M.New{_}, _}} Inr{none}:
      Empty.absurd(WasShown(history, e, version), none)

# The file in folder `f` is another one after this step.
def Changes(-history: List<&2, M.Step>, -f: Nat, -now: M.Folder) -> Type:
  L.Untouched(history, f, now) -> Empty

def choice_shown(same: Bool, +history: List<&2, M.Step>, +e: Nat, -path: Nat, -f: Nat, -file: M.Manifest, -now: M.Folder,
    -version: M.Version, old: Old(history, f, version), calm: Calm(history, e, version), changes: Changes(history, f, now),
    choice: L.Choice(same, L.SavedRight(history, e, path, f, file, now), L.Untouched(history, f, now))) ->
    WasShown(history, e, version):
  match same:
    case True{}:
      (_, rest) = choice
      (_, met) = rest
      goal_shown(L.press(history, e), L.since(history, e), history, e, path, f, now, version, {==}, old, calm, met)
    case False{}:
      Empty.absurd(WasShown(history, e, version), changes(choice))

def rule_shown(screen: M.Screen, +history: List<&2, M.Step>, +e: Nat, +f: Nat, -now: M.Folder, -version: M.Version,
    old: Old(history, f, version), calm: Calm(history, e, version), changes: Changes(history, f, now),
    rule: L.Rule(screen, history, e, f, now)) -> WasShown(history, e, version):
  match screen:
    case M.Saved{+path, M.Version{+g, +file}}:
      choice_shown(Nat.is_eq(g, f), history, e, path, f, file, now, version, old, calm, changes, rule)
    case M.Same{}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Editing{_}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Opened{_, _}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Asks{_, _}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Saving{}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Stopped{}:
      Empty.absurd(WasShown(history, e, version), changes(rule))
    case M.Gone{}:
      Empty.absurd(WasShown(history, e, version), changes(rule))

# What the first law says about the files.
def Files.by(who: Maybe<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +f: Nat) -> Type:
  match who:
    case None{}:
      Unit
    case Some{e}:
      L.Rule(L.showed(step, history), history, e, f, M.folder(M.run(step <> history), f))

def by_shown(who: Maybe<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +e: Nat, +f: Nat, -version: M.Version,
    by: {who == Some{e} : Maybe<&2, Nat>}, old: Old(history, f, version), calm: Calm(history, e, version),
    changes: Changes(history, f, M.folder(M.run(step <> history), f)),
    respects: Files.by(who, history, step, f)) -> WasShown(history, e, version):
  match who:
    case None{}:
      Empty.absurd(WasShown(history, e, version), Y.not_some(e, by))
    case Some{+x}:
      rule_shown(L.showed(step, history), history, e, f, M.folder(M.run(step <> history), f), version, old, calm,
        changes, %N.some_injective(x, e, by) :
            L.Rule(L.showed(step, history), history, _, f, M.folder(M.run(step <> history), f));
          respects)

def files_only(who: Maybe<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +f: Nat,
    respects: L.Respects.by(who, history, step, f, 0n)) -> Files.by(who, history, step, f):
  match who:
    case None{}:
      Unit{}
    case Some{_}:
      (rule, _) = respects
      rule

def shown_by_law(+history: List<&2, M.Step>, +step: M.Step, +e: Nat, +f: Nat, -version: M.Version,
    by: {L.who(step) == Some{e} : Maybe<&2, Nat>}, old: Old(history, f, version),
    changes: Changes(history, f, M.folder(M.run(step <> history), f)), calm: Calm(history, e, version)) ->
    WasShown(history, e, version):
  by_shown(L.who(step), history, step, e, f, version, by, old, calm, changes,
    files_only(L.who(step), history, step, f, L.no_unseen_work_is_replaced(history, step, f, 0n)))

# If a step of editor `e` replaces version `version` of a file, some earlier step of that same
# editor showed exactly that version, unless an outside program had just put it there.
law replaced_work_was_shown:
  for history: List<&2, M.Step>
  for step: M.Step
  for e: Nat
  for f: Nat
  for version: M.Version
  for by: {L.who(step) == Some{e} : Maybe<&2, Nat>}
  for old: {M.inside(M.run(history), f) == Some{version} : Maybe<&2, M.Version>}
  for changes: L.Untouched(history, f, M.folder(M.run(step <> history), f)) -> Empty
  for calm: {L.slipped(history, e, version) == False{} : Bool}
  WasShown(history, e, version)

def replaced_work_was_shown(history, step, e, f, version, by, old, changes, calm):
  shown_by_law(history, step, e, f, version, by, old, changes, calm)

# 2. SCREENS TELL THE TRUTH. What an editor shows as opened, or asks about, is exactly what the
# path leads to at that moment. So what a user has seen or agreed to was really there.

def Truth(screen: M.Screen, -w: M.World) -> Type:
  match screen:
    case M.Opened{path, version}:
      {M.look(w, path) == Some{version} : Maybe<&2, M.Version>}
    case M.Asks{path, found}:
      {M.look(w, path) == found : Maybe<&2, M.Version>}
    case _:
      Unit

def True_step(effect: M.Effect, -w: M.World) -> Type:
  Truth(M.screen_of(effect), w)

def open_true(found: Maybe<&2, M.Version>, -path: Nat, -project: Maybe<&2, M.Held>, -w: M.World,
    seen: {M.look(w, path) == found : Maybe<&2, M.Version>}) -> True_step(M.open(found, path, project), w):
  match found:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      seen
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def ask_true(found: Maybe<&2, M.Version>, -project: Maybe<&2, M.Held>, -path: Nat, -w: M.World,
    seen: {M.look(w, path) == found : Maybe<&2, M.Version>}) -> True_step(M.ask(found, project, path), w):
  match found:
    case None{}:
      seen
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      seen
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      seen
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def save_true(again: Maybe<&2, Nat>, held: M.Held, -w: M.World) -> True_step(M.save(again, held), w):
  match held:
    case M.Held{_, _, _}:
      Unit{}

def save_as_true(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat, -w: M.World,
    seen: {M.look(w, path) == found : Maybe<&2, M.Version>}) -> True_step(M.save_as(own, found, held, path), w):
  match own found held:
    case True{} _ held:
      save_true(None{}, held, w)
    case False{} None{} M.Held{_, _, _}:
      Unit{}
    case False{} Some{version} held:
      ask_true(Some{version}, Some{held}, path, w, seen)

def look_again_true(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat, -w: M.World,
    seen: {M.look(w, path) == found : Maybe<&2, M.Version>}) -> True_step(M.look_again.at(own, found, held, path), w):
  match own:
    case True{}:
      save_true(None{}, held, w)
    case False{}:
      ask_true(found, Some{held}, path, w, seen)

def choose_true(+w: M.World, button: M.Button, project: Maybe<&2, M.Held>) -> True_step(M.choose(w, button, project), w):
  match button project:
    case M.Edit{_} None{}:
      Unit{}
    case M.Edit{_} Some{M.Held{_, _, _}}:
      Unit{}
    case M.Open{+path} +project:
      open_true(M.look(w, path), path, project, w, {==})
    case M.New{_} _:
      Unit{}
    case M.Save{} None{}:
      Unit{}
    case M.Save{} Some{held}:
      save_true(None{}, held, w)
    case M.SaveAs{_} None{}:
      Unit{}
    case M.SaveAs{+path} Some{+held}:
      save_as_true(M.own(w, held, path), M.look(w, path), held, path, w, {==})
    case M.Yes{} _:
      Unit{}
    case M.No{} _:
      Unit{}

def answer_true(button: M.Button, project: Maybe<&2, M.Held>, -path: Nat, -found: Maybe<&2, M.Version>, -w: M.World) ->
    True_step(M.answer(button, project, path, found), w):
  match button project:
    case M.Yes{} None{}:
      Unit{}
    case M.Yes{} Some{M.Held{_, _, _}}:
      Unit{}
    case M.No{} _:
      Unit{}
    case M.Edit{_} _:
      Unit{}
    case M.Open{_} _:
      Unit{}
    case M.New{_} _:
      Unit{}
    case M.Save{} _:
      Unit{}
    case M.SaveAs{_} _:
      Unit{}

def press_true(+w: M.World, +button: M.Button, ed: M.Editor) -> True_step(M.press(w, ed, button), w):
  match ed:
    case M.Editor{+project, M.Idle{}}:
      choose_true(w, button, project)
    case M.Editor{+project, M.Asking{+path, +found}}:
      answer_true(button, project, path, found, w)
    case M.Editor{_, M.Looking{_}}:
      Unit{}
    case M.Editor{_, M.Placing{_}}:
      Unit{}
    case M.Editor{_, M.Entering{_}}:
      Unit{}
    case M.Editor{_, M.Locking{_, _}}:
      Unit{}
    case M.Editor{_, M.Checking{_, _}}:
      Unit{}
    case M.Editor{_, M.Staging{_, _}}:
      Unit{}
    case M.Editor{_, M.Rechecking{_, _}}:
      Unit{}
    case M.Editor{_, M.Renaming{_, _}}:
      Unit{}

def refuse_true(again: Maybe<&2, Nat>, -project: Maybe<&2, M.Held>, -disk: M.Disk, -w: M.World) ->
    True_step(M.refuse(again, project, disk), w):
  match again:
    case None{}:
      Unit{}
    case Some{_}:
      Unit{}

def place_true(own: Bool, job: M.Job, held: M.Held, -w: M.World) -> True_step(M.place(own, job, held), w):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_true(again, held, w)
    case False{} M.Job{_, _, _, _}:
      Unit{}

def enter_true(-w: M.World, place: Maybe<&2, Nat>, job: M.Job, -project: Maybe<&2, M.Held>) ->
    True_step(M.enter(w, place, job, project), w):
  match place job:
    case Some{_} M.Job{_, _, _, _}:
      Unit{}
    case None{} M.Job{_, _, None{}, _}:
      Unit{}
    case None{} M.Job{again, _, Some{_}, _}:
      refuse_true(again, project, M.Untouched{}, w)

def lock_true(holder: Maybe<&2, Nat>, -e: Nat, -now: M.Folder, -job: M.Job, -f: Nat, -project: Maybe<&2, M.Held>, -w: M.World) ->
    True_step(M.lock(holder, e, now, job, f, project), w):
  match holder:
    case None{}:
      Unit{}
    case Some{_}:
      Unit{}

def check_true(ok: Bool, -next: M.Phase, job: M.Job, -f: Nat, -now: M.Folder, -project: Maybe<&2, M.Held>, -w: M.World) ->
    True_step(M.check(ok, next, job, f, now, project), w):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      Unit{}
    case False{} M.Job{again, _, _, _}:
      refuse_true(again, project, M.Changed{f, M.unlocked(now)}, w)

def stage_true(job: M.Job, -now: M.Folder, -f: Nat, -project: Maybe<&2, M.Held>, -w: M.World) ->
    True_step(M.stage(job, now, f, project), w):
  match job:
    case M.Job{_, _, _, _}:
      Unit{}

def rename_true(job: M.Job, there: Maybe<&2, M.Manifest>, -now: M.Folder, -f: Nat, -id: Nat, -project: Maybe<&2, M.Held>,
    -w: M.World) -> True_step(M.rename(job, there, now, f, id, project), w):
  match job there:
    case M.Job{again, _, None{}, _} Some{_}:
      refuse_true(again, project, M.Changed{f, M.unlocked(now)}, w)
    case M.Job{_, _, None{}, _} None{}:
      Unit{}
    case M.Job{_, _, Some{_}, _} _:
      Unit{}

def go_true(+w: M.World, -e: Nat, -id: Nat, project: Maybe<&2, M.Held>, phase: M.Phase) ->
    True_step(M.go(w, e, id, M.Editor{project, phase}), w):
  match project phase:
    case _ M.Idle{}:
      Unit{}
    case _ M.Asking{_, _}:
      Unit{}
    case None{} M.Looking{_}:
      Unit{}
    case Some{+held} M.Looking{+path}:
      look_again_true(M.own(w, held, path), M.look(w, path), held, path, w, {==})
    case None{} M.Placing{_}:
      Unit{}
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      place_true(M.own(w, held, path), M.Job{again, path, version, work}, held, w)
    case +project M.Entering{+job}:
      enter_true(w, M.at(w, M.path_of(job)), job, project)
    case +project M.Locking{+job, +f}:
      lock_true(M.lock_of(M.folder(w, f)), e, M.folder(w, f), job, f, project, w)
    case +project M.Checking{+job, +f}:
      check_true(M.unchanged(w, job, f), M.Staging{job, f}, job, f, M.folder(w, f), project, w)
    case +project M.Staging{+job, +f}:
      stage_true(job, M.folder(w, f), f, project, w)
    case +project M.Rechecking{+job, +f}:
      check_true(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, M.folder(w, f), project, w)
    case +project M.Renaming{+job, +f}:
      rename_true(job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, project, w)

def go_ed_true(+w: M.World, -e: Nat, -id: Nat, ed: M.Editor) -> True_step(M.go(w, e, id, ed), w):
  match ed:
    case M.Editor{+project, +phase}:
      go_true(w, e, id, project, phase)

def break_true(-w: M.World, ed: M.Editor) -> True_step(M.break(w, ed), w):
  match ed:
    case M.Editor{_, M.Idle{}}:
      Unit{}
    case M.Editor{_, M.Asking{_, _}}:
      Unit{}
    case M.Editor{_, M.Looking{_}}:
      Unit{}
    case M.Editor{_, M.Placing{_}}:
      Unit{}
    case M.Editor{_, M.Entering{_}}:
      Unit{}
    case M.Editor{_, M.Locking{_, _}}:
      Unit{}
    case M.Editor{_, M.Checking{_, _}}:
      Unit{}
    case M.Editor{_, M.Staging{_, _}}:
      Unit{}
    case M.Editor{_, M.Rechecking{_, _}}:
      Unit{}
    case M.Editor{_, M.Renaming{_, _}}:
      Unit{}

def crash_true(-w: M.World, ed: M.Editor) -> True_step(M.crash(w, ed), w):
  match ed:
    case M.Editor{_, _}:
      Unit{}

def step_true(+w: M.World, step: M.Step) -> Truth(M.shown(w, step), w):
  match step:
    case M.Choose{+e, +button}:
      press_true(w, button, M.editor(w, e))
    case M.Go{+e, +id}:
      go_ed_true(w, e, id, M.editor(w, e))
    case M.Break{+e}:
      break_true(w, M.editor(w, e))
    case M.Crash{+e}:
      crash_true(w, M.editor(w, e))
    case M.Rewrite{_, _}:
      Unit{}
    case M.Repoint{_, _}:
      Unit{}

law screens_tell_the_truth:
  for history: List<&2, M.Step>
  for step: M.Step
  Truth(L.showed(step, history), M.run(history))

def screens_tell_the_truth(history, step):
  step_true(M.run(history), step)

# 3. NO LOCK OUTLIVES ITS SAVE. A folder is locked only while the editor that locked it is in
# the middle of a save. A save that ends, fails or crashes leaves no lock behind.

law a_lock_has_a_save:
  for history: List<&2, M.Step>
  for f: Nat
  for x: Nat
  for locked: {M.lock_of(M.folder(M.run(history), f)) == Some{x} : Maybe<&2, Nat>}
  {P.saving(L.screen(history, x)) == True{} : Bool}

def lock_saves(+history: List<&2, M.Step>, +f: Nat, +x: Nat,
    locked: {M.lock_of(M.folder(M.run(history), f)) == Some{x} : Maybe<&2, Nat>}) ->
    {P.saving(L.screen(history, x)) == True{} : Bool}:
  N.busy_saves(M.editor(M.run(history), x), L.project(history, x), L.screen(history, x), L.press(history, x),
    L.since(history, x), M.run(history), x, L.last(history, x), z => L.slipped(history, x, z), f,
    N.holder(history, f, x, locked),
    Y.good(history, x))

def a_lock_has_a_save(history, f, x, locked):
  lock_saves(history, f, x, locked)

# 4. SAVE AS ASKS. Over a project in another folder, or a file it can't read, it writes nothing
# yet and asks about exactly that. (Over a barred file it stops.)

def asks_about(version: M.Version, -held: M.Held, -path: Nat, open_: {P.is_barred(version) == False{} : Bool}) ->
    {M.screen_of(M.ask(Some{version}, Some{held}, path)) == M.Asks{path, Some{version}} : M.Screen}:
  match version:
    case M.Version{_, M.Manifest{_, M.Project{_}}}:
      {==}
    case M.Version{_, M.Manifest{_, M.Damaged{_}}}:
      {==}
    case M.Version{+f, M.Manifest{+id, M.Barred{+bytes}}}:
      Empty.absurd({M.screen_of(M.ask(Some{M.Version{f, M.Manifest{id, M.Barred{bytes}}}}, Some{held}, path)) ==
          M.Asks{path, Some{M.Version{f, M.Manifest{id, M.Barred{bytes}}}}} : M.Screen},
        F.clash(True{}, open_, {==}))

def Asked(-w: M.World, -ed: M.Editor, -path: Nat, -version: M.Version) -> Data:
  {M.screen_of(M.press(w, ed, M.SaveAs{path})) == M.Asks{path, Some{version}} : M.Screen}

def idle_asks(-w: M.World, held: M.Held, -path: Nat, version: M.Version, elsewhere: {M.own(w, held, path) == False{} : Bool},
    there: {M.look(w, path) == Some{version} : Maybe<&2, M.Version>}, open_: {P.is_barred(version) == False{} : Bool}) ->
    Asked(w, M.Editor{Some{held}, M.Idle{}}, path, version):
  %Equal.sym(Bool, M.own(w, held, path), False{}, elsewhere) :
    {M.screen_of(M.save_as(_, M.look(w, path), held, path)) == M.Asks{path, Some{version}} : M.Screen}
  %Equal.sym(Maybe<&2, M.Version>, M.look(w, path), Some{version}, there) :
    {M.screen_of(M.save_as(False{}, _, held, path)) == M.Asks{path, Some{version}} : M.Screen}
  asks_about(version, held, path, open_)

def not_calm(-screen: M.Screen, -now: M.Screen, -claim: Type, calm: F.True_(P.calm(screen)),
    shows: {screen == now : M.Screen}, no: {P.calm(now) == False{} : Bool}) -> claim:
  Empty.absurd(claim, F.clash(P.calm(now), no, %shows : F.True_(P.calm(_)); calm))

# An editor that neither saves nor asks is idle.
def IsIdle(-ed: M.Editor, -project: Maybe<&2, M.Held>) -> Data:
  {ed == M.Editor{project, M.Idle{}} : M.Editor}

def is_idle(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>,
    -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.Fits(ed, project, screen, press, moments, w, e, last, slipped), calm: F.True_(P.calm(screen))) -> IsIdle(ed, project):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      (same, _) = ok
      %same : IsIdle(M.Editor{open, M.Idle{}}, _)
      {==}
    case M.Editor{+open, M.Asking{+a, +b}}:
      (_, shows) = ok
      not_calm(screen, M.Asks{a, b}, IsIdle(M.Editor{open, M.Asking{a, b}}, project), calm, shows, {==})
    case M.Editor{+open, M.Looking{+a}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Looking{a}}, project), calm, shows, {==})
    case M.Editor{+open, M.Placing{+a}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Placing{a}}, project), calm, shows, {==})
    case M.Editor{+open, M.Entering{+a}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Entering{a}}, project), calm, shows, {==})
    case M.Editor{+open, M.Locking{+a, +b}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Locking{a, b}}, project), calm, shows, {==})
    case M.Editor{+open, M.Checking{+a, +b}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Checking{a, b}}, project), calm, shows, {==})
    case M.Editor{+open, M.Staging{+a, +b}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Staging{a, b}}, project), calm, shows, {==})
    case M.Editor{+open, M.Rechecking{+a, +b}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Rechecking{a, b}}, project), calm, shows, {==})
    case M.Editor{+open, M.Renaming{+a, +b}}:
      (_, (shows, _)) = ok
      not_calm(screen, M.Saving{}, IsIdle(M.Editor{open, M.Renaming{a, b}}, project), calm, shows, {==})

def idle_now(+history: List<&2, M.Step>, +e: Nat, calm: F.True_(P.calm(L.screen(history, e)))) ->
    IsIdle(M.editor(M.run(history), e), L.project(history, e)):
  is_idle(M.editor(M.run(history), e), L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
    M.run(history), e, L.last(history, e), z => L.slipped(history, e, z), Y.good(history, e), calm)

law save_as_asks:
  for history: List<&2, M.Step>
  for e: Nat
  for path: Nat
  for held: M.Held
  for version: M.Version
  for calm: {P.calm(L.screen(history, e)) == True{} : Bool}     # no save and no question
  for has: {L.project(history, e) == Some{held} : Maybe<&2, M.Held>}
  for elsewhere: {M.own(M.run(history), held, path) == False{} : Bool}
  for there: {M.look(M.run(history), path) == Some{version} : Maybe<&2, M.Version>}
  for not_barred: {P.is_barred(version) == False{} : Bool}
  {L.showed(M.Choose{e, M.SaveAs{path}}, history) == M.Asks{path, Some{version}} : M.Screen}

def asks(+history: List<&2, M.Step>, +e: Nat, -path: Nat, +held: M.Held, version: M.Version,
    calm: F.True_(P.calm(L.screen(history, e))), has: {L.project(history, e) == Some{held} : Maybe<&2, M.Held>},
    elsewhere: {M.own(M.run(history), held, path) == False{} : Bool},
    there: {M.look(M.run(history), path) == Some{version} : Maybe<&2, M.Version>},
    not_barred: {P.is_barred(version) == False{} : Bool}) ->
    Asked(M.run(history), M.editor(M.run(history), e), path, version):
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{L.project(history, e), M.Idle{}}, idle_now(history, e, calm)) :
    Asked(M.run(history), _, path, version)
  %Equal.sym(Maybe<&2, M.Held>, L.project(history, e), Some{held}, has) : Asked(M.run(history), M.Editor{_, M.Idle{}}, path, version)
  idle_asks(M.run(history), held, path, version, elsewhere, there, not_barred)

def save_as_asks(history, e, path, held, version, calm, has, elsewhere, there, not_barred):
  asks(history, e, path, held, version, calm, has, elsewhere, there, not_barred)

# 5. A SAVE THAT STOPS KEEPS THE EDITS. Only a change by its user, Open, a crash and Saved change
# the project that an editor has on its screen. So a save that stops or asks leaves it as it was.
# This follows from the first law, however the editor works.

def not_edited(step: M.Step, -work: Nat, -place: Maybe<&2, Nat>,
    kept: {P.may_change(step) == False{} : Bool}, obeys: L.Obeys(M.Editing{work}, step, place)) -> Empty:
  match step:
    case M.Choose{_, M.Edit{_}}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.Open{_}}:
      F.clash(True{}, kept, {==})
    case M.Crash{_}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.New{_}}:
      obeys
    case M.Choose{_, M.Save{}}:
      obeys
    case M.Choose{_, M.SaveAs{_}}:
      obeys
    case M.Choose{_, M.Yes{}}:
      obeys
    case M.Choose{_, M.No{}}:
      obeys
    case M.Go{_, _}:
      obeys
    case M.Break{_}:
      obeys
    case M.Rewrite{_, _}:
      obeys
    case M.Repoint{_, _}:
      obeys

def not_opened(step: M.Step, -path: Nat, -version: M.Version, -place: Maybe<&2, Nat>,
    kept: {P.may_change(step) == False{} : Bool}, obeys: L.Obeys(M.Opened{path, version}, step, place)) -> Empty:
  match step:
    case M.Choose{_, M.Edit{_}}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.Open{_}}:
      F.clash(True{}, kept, {==})
    case M.Crash{_}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.New{_}}:
      obeys
    case M.Choose{_, M.Save{}}:
      obeys
    case M.Choose{_, M.SaveAs{_}}:
      obeys
    case M.Choose{_, M.Yes{}}:
      obeys
    case M.Choose{_, M.No{}}:
      obeys
    case M.Go{_, _}:
      obeys
    case M.Break{_}:
      obeys
    case M.Rewrite{_, _}:
      obeys
    case M.Repoint{_, _}:
      obeys

def not_gone(step: M.Step, -place: Maybe<&2, Nat>,
    kept: {P.may_change(step) == False{} : Bool}, obeys: L.Obeys(M.Gone{}, step, place)) -> Empty:
  match step:
    case M.Choose{_, M.Edit{_}}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.Open{_}}:
      F.clash(True{}, kept, {==})
    case M.Crash{_}:
      F.clash(True{}, kept, {==})
    case M.Choose{_, M.New{_}}:
      obeys
    case M.Choose{_, M.Save{}}:
      obeys
    case M.Choose{_, M.SaveAs{_}}:
      obeys
    case M.Choose{_, M.Yes{}}:
      obeys
    case M.Choose{_, M.No{}}:
      obeys
    case M.Go{_, _}:
      obeys
    case M.Break{_}:
      obeys
    case M.Rewrite{_, _}:
      obeys
    case M.Repoint{_, _}:
      obeys

def same_project(screen: M.Screen, -before: Maybe<&2, M.Held>) -> P.UnlessSaved(screen, before, before):
  match screen:
    case M.Saved{_, _}:
      Unit{}
    case M.Same{}:
      {==}
    case M.Editing{_}:
      {==}
    case M.Opened{_, _}:
      {==}
    case M.Asks{_, _}:
      {==}
    case M.Saving{}:
      {==}
    case M.Stopped{}:
      {==}
    case M.Gone{}:
      {==}

def project_kept(mine: Bool, screen: M.Screen, step: M.Step, -before: Maybe<&2, M.Held>, -place: Maybe<&2, Nat>,
    kept: {P.may_change(step) == False{} : Bool}, obeys: L.Obeys(screen, step, place)) ->
    P.UnlessSaved(screen, before, L.project.newer(Bool.and(mine, L.is_new(screen)), screen, before)):
  match mine screen:
    case False{} +screen:
      same_project(screen, before)
    case True{} M.Saved{_, _}:
      Unit{}
    case True{} M.Same{}:
      {==}
    case True{} M.Asks{_, _}:
      {==}
    case True{} M.Saving{}:
      {==}
    case True{} M.Stopped{}:
      {==}
    case True{} M.Editing{+work}:
      Empty.absurd(P.UnlessSaved(M.Editing{work}, before, L.edited(before, work)), not_edited(step, work, place, kept, obeys))
    case True{} M.Opened{+path, +version}:
      Empty.absurd(P.UnlessSaved(M.Opened{path, version}, before, L.held(path, version)),
        not_opened(step, path, version, place, kept, obeys))
    case True{} M.Gone{}:
      Empty.absurd(P.UnlessSaved(M.Gone{}, before, None{}), not_gone(step, place, kept, obeys))

def project_kept_by(who: Maybe<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +e: Nat,
    kept: {P.may_change(step) == False{} : Bool}, respects: L.Respects.by(who, history, step, 0n, 0n)) ->
    P.UnlessSaved(L.showed(step, history), L.project(history, e),
      L.project.newer(Bool.and(L.is_them(who, e), L.is_new(L.showed(step, history))), L.showed(step, history), L.project(history, e))):
  match who:
    case None{}:
      same_project(L.showed(step, history), L.project(history, e))
    case Some{+x}:
      (_, (_, (_, obeys))) = respects
      project_kept(Nat.is_eq(x, e), L.showed(step, history), step, L.project(history, e),
        L.place(L.its_save(step, history, x), x), kept, obeys)

law a_save_keeps_the_edits:
  for history: List<&2, M.Step>
  for step: M.Step
  for e: Nat
  for kept: {P.may_change(step) == False{} : Bool}      # not a change, Open or a crash
  P.UnlessSaved(L.showed(step, history), L.project(history, e), L.project(step <> history, e))

def keeps_edits(+history: List<&2, M.Step>, +step: M.Step, +e: Nat, kept: {P.may_change(step) == False{} : Bool}) ->
    P.UnlessSaved(L.showed(step, history), L.project(history, e), L.project(step <> history, e)):
  project_kept_by(L.who(step), history, step, e, kept, L.no_unseen_work_is_replaced(history, step, 0n, 0n))

def a_save_keeps_the_edits(history, step, e, kept):
  keeps_edits(history, step, e, kept)

# 6. EVERY SAVE ENDS once its editor carries on alone, from whatever step it is at.

law every_save_ends:
  for history: List<&2, M.Step>
  for e: Nat
  for id: Nat
  exs steps: Nat
  {P.saving(L.screen(L.goes_on(steps, e, id, history), e)) == False{} : Bool}

def every_save_ends(history, e, id):
  X.ends(history, e, id)

# 7. NO CLOSES THE QUESTION. It says that nothing was saved, and by result 5 the work stays.

def asking(screen: M.Screen) -> Bool:
  match screen:
    case M.Asks{_, _}:
      True{}
    case _:
      False{}

def not_asking(-claim: Type, -screen: M.Screen, -now: M.Screen, -path: Nat, -found: Maybe<&2, M.Version>,
    asks: {screen == M.Asks{path, found} : M.Screen}, shows: {screen == now : M.Screen}, no: {asking(now) == False{} : Bool}) -> claim:
  Empty.absurd(claim, F.clash(asking(now), no, %shows : F.True_(asking(_));
    %Equal.sym(M.Screen, screen, M.Asks{path, found}, asks) : F.True_(asking(_));
    {==}))

def Closes(-w: M.World, -ed: M.Editor) -> Data:
  {M.screen_of(M.press(w, ed, M.No{})) == M.Stopped{} : M.Screen}

def ed_closes(-w: M.World, ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool, -path: Nat,
    -found: Maybe<&2, M.Version>, ok: P.Fits(ed, project, screen, press, moments, w, e, last, slipped),
    asks: {screen == M.Asks{path, found} : M.Screen}) -> Closes(w, ed):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      (_, calm) = ok
      Empty.absurd(Closes(w, M.Editor{open, M.Idle{}}), F.never(%asks : F.True_(P.calm(_)); calm))
    case M.Editor{_, M.Asking{_, _}}:
      {==}
    case M.Editor{+open, M.Looking{+a}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Looking{a}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Placing{+a}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Placing{a}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Entering{+a}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Entering{a}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Locking{+a, +b}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Locking{a, b}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Checking{+a, +b}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Checking{a, b}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Staging{+a, +b}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Staging{a, b}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Rechecking{+a, +b}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Rechecking{a, b}}), screen, M.Saving{}, path, found, asks, shows, {==})
    case M.Editor{+open, M.Renaming{+a, +b}}:
      (_, rest) = ok
      (shows, _) = rest
      not_asking(Closes(w, M.Editor{open, M.Renaming{a, b}}), screen, M.Saving{}, path, found, asks, shows, {==})

law no_closes_the_question:
  for history: List<&2, M.Step>
  for e: Nat
  for path: Nat
  for found: Maybe<&2, M.Version>
  for asks: {L.screen(history, e) == M.Asks{path, found} : M.Screen}
  {L.showed(M.Choose{e, M.No{}}, history) == M.Stopped{} : M.Screen}

def closes(+history: List<&2, M.Step>, +e: Nat, -path: Nat, -found: Maybe<&2, M.Version>,
    asks: {L.screen(history, e) == M.Asks{path, found} : M.Screen}) -> Closes(M.run(history), M.editor(M.run(history), e)):
  ed_closes(M.run(history), M.editor(M.run(history), e), L.project(history, e), L.screen(history, e), L.press(history, e),
    L.since(history, e), e, L.last(history, e), z => L.slipped(history, e, z), path, found, Y.good(history, e), asks)

def no_closes_the_question(history, e, path, found, asks):
  closes(history, e, path, found, asks)

# 8. OPEN OPENS, AND A CHANGE COUNTS, in an editor that neither saves nor asks. So the second law
# speaks of every project that this build can open, and of the work that its user sees.

law open_opens:
  for history: List<&2, M.Step>
  for e: Nat
  for path: Nat
  for f: Nat
  for id: Nat
  for work: Nat
  for calm: {P.calm(L.screen(history, e)) == True{} : Bool}     # no save and no question
  for there: {M.look(M.run(history), path) == Some{M.Version{f, M.Manifest{id, M.Project{work}}}} : Maybe<&2, M.Version>}
  {L.showed(M.Choose{e, M.Open{path}}, history) == M.Opened{path, M.Version{f, M.Manifest{id, M.Project{work}}}} : M.Screen}

def opens(+history: List<&2, M.Step>, +e: Nat, -path: Nat, -f: Nat, -id: Nat, -work: Nat,
    calm: F.True_(P.calm(L.screen(history, e))),
    there: {M.look(M.run(history), path) == Some{M.Version{f, M.Manifest{id, M.Project{work}}}} : Maybe<&2, M.Version>}) ->
    {M.screen_of(M.press(M.run(history), M.editor(M.run(history), e), M.Open{path})) ==
      M.Opened{path, M.Version{f, M.Manifest{id, M.Project{work}}}} : M.Screen}:
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{L.project(history, e), M.Idle{}}, idle_now(history, e, calm)) :
    {M.screen_of(M.press(M.run(history), _, M.Open{path})) == M.Opened{path, M.Version{f, M.Manifest{id, M.Project{work}}}} : M.Screen}
  %Equal.sym(Maybe<&2, M.Version>, M.look(M.run(history), path), Some{M.Version{f, M.Manifest{id, M.Project{work}}}}, there) :
    {M.screen_of(M.open(_, path, L.project(history, e))) == M.Opened{path, M.Version{f, M.Manifest{id, M.Project{work}}}} : M.Screen}
  {==}

def open_opens(history, e, path, f, id, work, calm, there):
  opens(history, e, path, f, id, work, calm, there)

law a_change_counts:
  for history: List<&2, M.Step>
  for e: Nat
  for held: M.Held
  for work: Nat
  for calm: {P.calm(L.screen(history, e)) == True{} : Bool}
  for has: {L.project(history, e) == Some{held} : Maybe<&2, M.Held>}
  {L.showed(M.Choose{e, M.Edit{work}}, history) == M.Editing{work} : M.Screen}

def edits(held: M.Held, -work: Nat) -> {M.screen_of(M.edit(Some{held}, work)) == M.Editing{work} : M.Screen}:
  match held:
    case M.Held{_, _, _}:
      {==}

def counts(+history: List<&2, M.Step>, +e: Nat, held: M.Held, -work: Nat, calm: F.True_(P.calm(L.screen(history, e))),
    has: {L.project(history, e) == Some{held} : Maybe<&2, M.Held>}) ->
    {M.screen_of(M.press(M.run(history), M.editor(M.run(history), e), M.Edit{work})) == M.Editing{work} : M.Screen}:
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{L.project(history, e), M.Idle{}}, idle_now(history, e, calm)) :
    {M.screen_of(M.press(M.run(history), _, M.Edit{work})) == M.Editing{work} : M.Screen}
  %Equal.sym(Maybe<&2, M.Held>, L.project(history, e), Some{held}, has) :
    {M.screen_of(M.edit(_, work)) == M.Editing{work} : M.Screen}
  edits(held, work)

def a_change_counts(history, e, held, work, calm, has):
  counts(history, e, held, work, calm, has)
