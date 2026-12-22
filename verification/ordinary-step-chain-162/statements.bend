import Base
import ../ordinary-default-162/checks.bend as F
import ../ordinary-four-way-162/port.bend as P
import ../ordinary-four-way-162/witnesses.bend as W
import ./subject.bend as S

# The exact #297 authored floor lists construct both graphs. These
# expected traces name literal IDs and constructors independently of
# graph selection, lookup, commitment and state threading.
law chain03_progress:
  Pair(
    {S.run(F.steps03(), 11n, S.request(11n, 37n), S.request(37n, 92n)) ==
      Some{[P.Landed{W.small_id(37n)}, P.Landed{W.small_id(92n)}]} : Maybe<&2, List<&2, P.Step>>},
    {S.run(F.steps03(), 92n, S.request(92n, 37n), S.request(37n, 11n)) ==
      Some{[P.Landed{W.small_id(37n)}, P.Landed{W.small_id(11n)}]} : Maybe<&2, List<&2, P.Step>>})

law chain07_progress:
  Pair(
    {S.run(F.steps07(), 211n, S.request(211n, 237n), S.request(237n, 292n)) ==
      Some{[P.Landed{W.small_id(237n)}, P.Landed{W.small_id(292n)}]} : Maybe<&2, List<&2, P.Step>>},
    {S.run(F.steps07(), 292n, S.request(292n, 237n), S.request(237n, 211n)) ==
      Some{[P.Landed{W.small_id(237n)}, P.Landed{W.small_id(211n)}]} : Maybe<&2, List<&2, P.Step>>})

# On the SAME allocated three-floor graphs, request the non-adjacent end
# directly. The actual first result must retain the original state and
# requested key; the actual retained state must accept the next real edge.
law chain03_skip_then_step:
  Pair(
    {S.run(F.steps03(), 11n, S.request(11n, 92n), S.request(11n, 37n)) ==
      Some{[P.MissingLink{P.Neighbor{W.small_id(11n), W.small_id(92n)}, W.small_id(11n)},
             P.Landed{W.small_id(37n)}]} : Maybe<&2, List<&2, P.Step>>},
    {S.run(F.steps03(), 92n, S.request(92n, 11n), S.request(92n, 37n)) ==
      Some{[P.MissingLink{P.Neighbor{W.small_id(92n), W.small_id(11n)}, W.small_id(92n)},
             P.Landed{W.small_id(37n)}]} : Maybe<&2, List<&2, P.Step>>})

law chain07_skip_then_step:
  Pair(
    {S.run(F.steps07(), 211n, S.request(211n, 292n), S.request(211n, 237n)) ==
      Some{[P.MissingLink{P.Neighbor{W.small_id(211n), W.small_id(292n)}, W.small_id(211n)},
             P.Landed{W.small_id(237n)}]} : Maybe<&2, List<&2, P.Step>>},
    {S.run(F.steps07(), 292n, S.request(292n, 211n), S.request(292n, 237n)) ==
      Some{[P.MissingLink{P.Neighbor{W.small_id(292n), W.small_id(211n)}, W.small_id(292n)},
             P.Landed{W.small_id(237n)}]} : Maybe<&2, List<&2, P.Step>>})
