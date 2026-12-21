import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_east_state.bend as E
import ./w500_closed_outbound_walk.bend as O
import ./w500_east_closed_standable.bend as S
import ./w500_trace_return_key.bend as G

def s500() -> M.Scene:
  M.fixture(M.W500{})

def out_key() -> M.Key:
  M.Neighbor{23n, 61n}

def out_from_follow() -> M.Step:
  M.follow(s500(), M.first_state(s500()), out_key())

def east_walk() -> M.Step:
  M.Walk{out_key(), E.east_state(s500())}

def west_walk() -> M.Step:
  M.Walk{G.scene_return_key(s500()), M.first_state(s500())}

# Reduce only the authored selector to its exact full key, not a follow.
def w500_return_key_projection() ->
    {G.scene_return_key(s500()) == M.Neighbor{61n, 23n} : M.Key}:
  {==}

# Run unfolds to its actual follow/resume boundary, with no movement reduction.
def w500_run_projection() ->
    {M.run(s500()) == M.resume(out_from_follow(), s500(), G.scene_return_key(s500())) : M.Trace}:
  {==}

# The authentic full-literal outbound witness is transported to the actual
# constructed East pose via the already checked East identity.
def w500_actual_out_equals_east_walk() -> {out_from_follow() == east_walk() : M.Step}:
  Equal.trans(M.Step, out_from_follow(),
    M.Walk{out_key(), M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}}},
    east_walk(), O.w500_actual_outbound_walk_commits_east(),
    Equal.sym(M.Step, east_walk(),
      M.Walk{out_key(), M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}}},
      O.w500_outbound_walk_canonicalizes()))

def commute_fields(
    standing: {M.stationary(s500(), E.east_state(s500())) == M.Standable{} : M.Standing},
    reverse: {M.follow(s500(), E.east_state(s500()), G.scene_return_key(s500())) == west_walk() : M.Step}) ->
    {M.resume(east_walk(), s500(), G.scene_return_key(s500())) ==
      M.OutAndBack{east_walk(), M.Standable{}, west_walk()} : M.Trace}:
  %standing :
    {M.resume(east_walk(), s500(), G.scene_return_key(s500())) ==
      M.OutAndBack{east_walk(), _, west_walk()} : M.Trace}
  %reverse :
    {M.resume(east_walk(), s500(), G.scene_return_key(s500())) ==
      M.OutAndBack{east_walk(), M.stationary(s500(), E.east_state(s500())), _} : M.Trace}
  {==}

# One explicit open actual reverse dispatcher premise; no supplied fake Walk.
def w500_actual_positive_trace_if_reverse(
    reverse: {M.follow(s500(), E.east_state(s500()), G.scene_return_key(s500())) == west_walk() : M.Step}) ->
    {M.run(s500()) == M.OutAndBack{east_walk(), M.Standable{}, west_walk()} : M.Trace}:
  Equal.trans(M.Trace, M.run(s500()),
    M.resume(out_from_follow(), s500(), G.scene_return_key(s500())),
    M.OutAndBack{east_walk(), M.Standable{}, west_walk()}, w500_run_projection(),
    Equal.trans(M.Trace, M.resume(out_from_follow(), s500(), G.scene_return_key(s500())),
      M.resume(east_walk(), s500(), G.scene_return_key(s500())),
      M.OutAndBack{east_walk(), M.Standable{}, west_walk()},
      Equal.cong(M.Step, M.Trace, path => M.resume(path, s500(), G.scene_return_key(s500())),
        out_from_follow(), east_walk(), w500_actual_out_equals_east_walk()),
      commute_fields(S.w500_east_actual_standable(), reverse)))
