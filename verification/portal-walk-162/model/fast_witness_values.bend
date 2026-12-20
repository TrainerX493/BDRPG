import Base
import ./fast_witness_propositions.bend as Q

# Candidate closed reductions, not previously checked proof results.
def literal_no_boundary_admitted_fast() -> Q.NoBoundaryFastAdmission():
  {==}

def literal_no_boundary_expected_fast() -> Q.NoBoundaryFastExpectedRoute():
  {==}

def literal_shared_edge_admission_fast() -> Q.SharedEdgeFastAdmission():
  ({==}, ({==}, {==}))
