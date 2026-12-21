import Base

# Consume each oriented equality once. Only Bool.and(True{}, right) reduces.
def ramp_r6_c1_and_true(-left: Bool, -right: Bool,
    left_true: {left == True{} : Bool}, right_true: {right == True{} : Bool}) ->
  {Bool.and(left, right) == True{} : Bool}:
  %Equal.sym(Bool, left, True{}, left_true) : {Bool.and(_, right) == True{} : Bool}
  right_true

# The B guard is the original 14-atom left fold, not a reordered guard.
def ramp_r6_c1_ordered_guard14(
    -a01: Bool, -a02: Bool, -a03: Bool, -a04: Bool,
    -a05: Bool, -a06: Bool, -a07: Bool, -a08: Bool,
    -a09: Bool, -a10: Bool, -a11: Bool, -a12: Bool,
    -a13: Bool, -a14: Bool,
    p01: {a01 == True{} : Bool}, p02: {a02 == True{} : Bool},
    p03: {a03 == True{} : Bool}, p04: {a04 == True{} : Bool},
    p05: {a05 == True{} : Bool}, p06: {a06 == True{} : Bool},
    p07: {a07 == True{} : Bool}, p08: {a08 == True{} : Bool},
    p09: {a09 == True{} : Bool}, p10: {a10 == True{} : Bool},
    p11: {a11 == True{} : Bool}, p12: {a12 == True{} : Bool},
    p13: {a13 == True{} : Bool}, p14: {a14 == True{} : Bool}) ->
  {(a01 && a02 && a03 && a04 && a05 && a06 && a07 &&
    a08 && a09 && a10 && a11 && a12 && a13 && a14) == True{} : Bool}:
  prefix02 = ramp_r6_c1_and_true(a01, a02, p01, p02)
  prefix03 = ramp_r6_c1_and_true(
    a01 && a02, a03, prefix02, p03)
  prefix04 = ramp_r6_c1_and_true(
    a01 && a02 && a03, a04, prefix03, p04)
  prefix05 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04, a05, prefix04, p05)
  prefix06 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05, a06, prefix05, p06)
  prefix07 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06, a07, prefix06, p07)
  prefix08 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07, a08, prefix07, p08)
  prefix09 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08, a09, prefix08, p09)
  prefix10 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08 && a09, a10, prefix09, p10)
  prefix11 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08 && a09 && a10, a11, prefix10, p11)
  prefix12 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08 && a09 && a10 && a11, a12, prefix11, p12)
  prefix13 = ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08 && a09 && a10 && a11 && a12, a13, prefix12, p13)
  ramp_r6_c1_and_true(
    a01 && a02 && a03 && a04 && a05 && a06 && a07 && a08 && a09 && a10 && a11 && a12 && a13, a14, prefix13, p14)
