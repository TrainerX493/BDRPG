import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./approved_contact/contact_spec.bend as I
def expect_a600() -> M.State:
  M.State{M.Frame{7n, 11n, 13n, 19n}, 23n, C.Point{1000n, 0n, 1000n}}
def exact_body() -> C.Body:
  C.Body{749n, 1799n}
def wall600() -> C.Solid:
  C.Solid{83n, C.Point{2000n, 0n, 1700n}, 1999n, 3000n, 599n}
