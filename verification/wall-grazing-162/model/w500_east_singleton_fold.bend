import Base
import ./approved_contact/contact.bend as C

def scan_clear_tail(hit: C.Answer) -> {C.earlier(hit, C.Clear{}) == hit : C.Answer}:
  match hit:
    case C.Clear{}: {==}
    case C.Blocked{_, _, _, _}: {==}

# Unfold only first -> scan(singleton) -> test(Stand) -> segment.
# The body, singleton solid and query point all stay open.
def singleton_stand_scan(+body: C.Body, +wall: C.Solid, +foot: C.Point) ->
    {C.first(body, [wall], C.Stand{foot}) ==
      C.earlier(C.segment(body, wall, foot, foot, 0n, 0n), C.Clear{}) : C.Answer}:
  {==}

def singleton_stand_from_segment(+body: C.Body, +wall: C.Solid, +foot: C.Point,
    clear: {C.segment(body, wall, foot, foot, 0n, 0n) == C.Clear{} : C.Answer}) ->
    {C.first(body, [wall], C.Stand{foot}) == C.Clear{} : C.Answer}:
  Equal.trans(C.Answer, C.first(body, [wall], C.Stand{foot}),
    C.earlier(C.segment(body, wall, foot, foot, 0n, 0n), C.Clear{}), C.Clear{},
    singleton_stand_scan(body, wall, foot),
    Equal.trans(C.Answer, C.earlier(C.segment(body, wall, foot, foot, 0n, 0n), C.Clear{}),
      C.segment(body, wall, foot, foot, 0n, 0n), C.Clear{},
      scan_clear_tail(C.segment(body, wall, foot, foot, 0n, 0n)), clear))

