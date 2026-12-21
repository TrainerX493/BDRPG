import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./statements.bend as L

def w600_actual_body_projection() ->
    {M.projected_body(M.fixture(M.W600{})) == L.exact_body() : C.Body}:
  {==}
