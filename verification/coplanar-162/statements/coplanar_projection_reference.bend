import Base
import ./coplanar_types.bend as T
import ./coplanar_rational_reference.bend as R

# Integer meaning: scale * (credit - debit) + nonnegative offset.
# The reference never uses a computed model center, rectangle, or A operation.
def scaled_offset(z: T.Signed, +factor: Nat, offset: Nat) -> T.Signed:
  T.Signed{p, n} = z
  T.Signed{Nat.add(Nat.mul(factor, p), offset), Nat.mul(factor, n)}

# Units: doubled mm in x/z and tenths of a mm in y.
# x/z = (2*cell_index + 1)*cell; y = elevation_index*step.
def Centre(f: T.FloorRow, +cell: Nat, step: Nat, actual: T.Point) -> Type:
  T.FloorRow{_, x, z, e} = f
  T.Point{ax, ay, az} = actual
  +span = Nat.add(cell, cell)
  Pair(R.SignedValue(scaled_offset(x, span, cell), ax),
    Pair(R.SignedValue(scaled_offset(e, step, 0n), ay),
         R.SignedValue(scaled_offset(z, span, cell), az)))

# Closed authored square extents: [2*cell*x, 2*cell*(x+1)] × the same for z.
def Square(f: T.FloorRow, +cell: Nat, x0: T.Rat, x1: T.Rat, z0: T.Rat, z1: T.Rat) -> Type:
  T.FloorRow{_, +x, +z, _} = f
  +span = Nat.add(cell, cell)
  Pair(R.SignedValue(scaled_offset(x, span, 0n), x0),
    Pair(R.SignedValue(scaled_offset(x, span, span), x1),
      Pair(R.SignedValue(scaled_offset(z, span, 0n), z0),
           R.SignedValue(scaled_offset(z, span, span), z1))))
