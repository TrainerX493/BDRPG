import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_start_horizontal.bend as H

def scan_clear_tail(hit: C.Answer) -> {C.earlier(hit, C.Clear{}) == hit : C.Answer}:
  match hit:
    case C.Clear{}: {==}
    case C.Blocked{_, _, _, _}: {==}

def east_destination_x(scene: M.Scene) -> Nat:
  M.Scene{_, _, east, _, _, half, _, _} = scene
  M.x_of(M.centre(east, half))

def w600_actual_east_destination_x() ->
    {east_destination_x(M.fixture(M.W600{})) == 3000n : Nat}:
  {==}

def w600_actual_west_query_foot() ->
    {H.state_foot(M.first_state(M.fixture(M.W600{}))) ==
      C.Point{1000n, 0n, 1000n} : C.Point}:
  Equal.trans(C.Point,
    H.state_foot(M.first_state(M.fixture(M.W600{}))),
    M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n),
    C.Point{1000n, 0n, 1000n}, H.actual_first_foot_matches_west_centre(), {==})

# Actual stock Route one X leg and singleton scene: a Clear path tail and a
# Clear scan tail. This generic fold accepts either result, not just Clear.
def single_x_scan(+body: C.Body, +wall: C.Solid, +foot: C.Point, +x: Nat) ->
    {C.first(body, [wall], C.Route{foot, [C.X{x}]}) ==
      C.earlier(C.earlier(C.segment(body, wall, foot,
        C.destination(C.X{x}, foot), 0n, 0n), C.Clear{}), C.Clear{}) : C.Answer}:
  {==}

def clear_tails_preserve(+hit: C.Answer) ->
    {C.earlier(C.earlier(hit, C.Clear{}), C.Clear{}) == hit : C.Answer}:
  Equal.trans(C.Answer, C.earlier(C.earlier(hit, C.Clear{}), C.Clear{}),
    C.earlier(hit, C.Clear{}), hit,
    scan_clear_tail(C.earlier(hit, C.Clear{})), scan_clear_tail(hit))

def single_x_from_segment(+body: C.Body, +wall: C.Solid, +foot: C.Point, +x: Nat,
    +answer: C.Answer,
    segment: {C.segment(body, wall, foot, C.destination(C.X{x}, foot), 0n, 0n) ==
      answer : C.Answer}) ->
    {C.first(body, [wall], C.Route{foot, [C.X{x}]}) == answer : C.Answer}:
  Equal.trans(C.Answer, C.first(body, [wall], C.Route{foot, [C.X{x}]}),
    C.earlier(C.earlier(C.segment(body, wall, foot,
      C.destination(C.X{x}, foot), 0n, 0n), C.Clear{}), C.Clear{}), answer,
    single_x_scan(body, wall, foot, x),
    Equal.trans(C.Answer,
      C.earlier(C.earlier(C.segment(body, wall, foot,
        C.destination(C.X{x}, foot), 0n, 0n), C.Clear{}), C.Clear{}),
      C.segment(body, wall, foot, C.destination(C.X{x}, foot), 0n, 0n), answer,
      clear_tails_preserve(C.segment(body, wall, foot, C.destination(C.X{x}, foot), 0n, 0n)),
      segment))

def w600_actual_single_x_route_from_literal_segment(blocked:
    {C.segment(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) ==
      C.Blocked{0n, 250n, 0n, 83n} : C.Answer}) ->
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
      C.Route{H.state_foot(M.first_state(M.fixture(M.W600{}))),
        [C.X{east_destination_x(M.fixture(M.W600{}))}]}) == C.Blocked{0n, 250n, 0n, 83n} : C.Answer}:
  %Equal.sym(C.Point, H.state_foot(M.first_state(M.fixture(M.W600{}))),
      C.Point{1000n, 0n, 1000n}, w600_actual_west_query_foot()) :
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
      C.Route{_, [C.X{east_destination_x(M.fixture(M.W600{}))}]}) ==
      C.Blocked{0n, 250n, 0n, 83n} : C.Answer}
  %Equal.sym(Nat, east_destination_x(M.fixture(M.W600{})), 3000n, w600_actual_east_destination_x()) :
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
      C.Route{C.Point{1000n, 0n, 1000n}, [C.X{_}]}) == C.Blocked{0n, 250n, 0n, 83n} : C.Answer}
  single_x_from_segment(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
    C.Point{1000n, 0n, 1000n}, 3000n, C.Blocked{0n, 250n, 0n, 83n}, blocked)
