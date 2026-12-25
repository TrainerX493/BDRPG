import Base
import ../connections.bend as C

# Runs the signed heading model (#55) on every question that the Browser Workshop can ask,
# for the test in src/workshop_abi.rs: 16 headings, 65,536 sets of exits, and turns of up to
# 4 of 32 ticks. The Workshop counts headings the other way round, from east.
#
# A line is a wanted heading, 32 answers and a count. The answers are for the exits up to two
# places away: bit 0 is the exit two places before the wanted one, bit 2 the wanted one.
# `-` is no answer. The count is the number of sets of all 16 exits for which the model gives
# the same answer as for only those five of them.

def heading(+index: Nat) -> Nat:
  Nat.mod(Nat.sub(40n, Nat.add(index, index)), 32n)

# The exits among the first COUNT headings, by one bit each.
def exits(+count: Nat, +at: Nat, +bits: Nat) -> List<&2, Nat>:
  match count:
    case 0n:
      Nil{}
    case 1n+more:
      rest = exits(more, 1n+at, Nat.div(bits, 2n))
      C.keep(Nat, Nat.is_eq(Nat.mod(bits, 2n), 1n), heading(at), rest)

def chosen(r: Maybe<&2, C.HeadingRequest>) -> Maybe<&2, Nat>:
  match r:
    case Some{C.HeadingRequest{_, got}}:
      got
    case None{}:
      None{}

def ask(+wanted: Nat, +bits: Nat) -> Maybe<&2, Nat>:
  chosen(C.request_heading(heading(wanted), C.Pos{0n}, 4n, exits(16n, 0n, bits)))

# Bit PLACE of the five, as a bit of all 16.
def spread.bit(+wanted: Nat, +place: Nat, +five: Nat) -> Nat:
  here = Nat.mod(Nat.div(five, Nat.pow(2n, place)), 2n)
  Nat.mul(here, Nat.pow(2n, Nat.mod(Nat.add(wanted, Nat.add(14n, place)), 16n)))

def spread(+wanted: Nat, +five: Nat) -> Nat:
  Nat.add(spread.bit(wanted, 0n, five), Nat.add(spread.bit(wanted, 1n, five),
    Nat.add(spread.bit(wanted, 2n, five), Nat.add(spread.bit(wanted, 3n, five),
      spread.bit(wanted, 4n, five)))))

def gather.bit(+wanted: Nat, +place: Nat, +all: Nat) -> Nat:
  from = Nat.pow(2n, Nat.mod(Nat.add(wanted, Nat.add(14n, place)), 16n))
  Nat.mul(Nat.mod(Nat.div(all, from), 2n), Nat.pow(2n, place))

def gather(+wanted: Nat, +all: Nat) -> Nat:
  Nat.add(gather.bit(wanted, 0n, all), Nat.add(gather.bit(wanted, 1n, all),
    Nat.add(gather.bit(wanted, 2n, all), Nat.add(gather.bit(wanted, 3n, all),
      gather.bit(wanted, 4n, all)))))

def same(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{x} Some{y}:
      Nat.is_eq(x, y)
    case _ _:
      False{}

def one(b: Bool) -> Nat:
  Bool.pick(Nat, b, 1n, 0n)

# How many of the COUNT sets from FROM up have the answer of their five near exits.
def agree(count: Nat, +wanted: Nat, +from: Nat) -> Nat:
  match count:
    case 0n:
      0n
    case 1n+more:
      here = one(same(ask(wanted, from), ask(wanted, spread(wanted, gather(wanted, from)))))
      Nat.add(here, agree(more, wanted, 1n+from))

def pages(count: Nat, +wanted: Nat, +page: Nat) -> Nat:
  match count:
    case 0n:
      0n
    case 1n+more:
      Nat.add(agree(256n, wanted, Nat.mul(page, 256n)), pages(more, wanted, 1n+page))

# Back to the Workshop's numbers.
def show(a: Maybe<&2, Nat>) -> String:
  match a:
    case None{}:
      "-"
    case Some{h}:
      Nat.show(Nat.div(Nat.mod(Nat.sub(40n, h), 32n), 2n))

def answers(count: Nat, +wanted: Nat, +five: Nat) -> String:
  match count:
    case 0n:
      ""
    case 1n+more:
      " " ++ show(ask(wanted, spread(wanted, five))) ++ answers(more, wanted, 1n+five)

def lines(count: Nat, +wanted: Nat) -> IO(Unit):
  match count:
    case 0n:
      IO.pure(Unit, Unit{})
    case 1n+more:
      do IO<Unit>:
        IO.write(Nat.show(wanted) ++ answers(32n, wanted, 0n) ++ " " ++ Nat.show(pages(256n, wanted, 0n)) ++ "\n")
        lines(more, 1n+wanted)

def main() -> IO(Unit):
  lines(16n, 0n)
