import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C

def w500_projected_body() ->
    {M.projected_body(M.fixture(M.W500{})) == C.Body{749n, 1799n} : C.Body}:
  {==}
