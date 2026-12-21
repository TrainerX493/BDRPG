import Base
import ./subject.bend as M
import ./statements.bend as L

def w600_first_state_is_expected_a() ->
    {M.first_state(M.fixture(M.W600{})) == L.expect_a600() : M.State}:
  {==}
