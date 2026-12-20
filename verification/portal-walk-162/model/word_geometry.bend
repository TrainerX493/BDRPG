import Base
import ./prior_r3/port.bend as P

# R3 guarded word_dec/word_inc. The biased endpoints are zero and all ones.
def axis_down(+a: U32, b: U32) -> Bool:
  Bool.and(Bool.not(U32.is_zero(a)), U32.is_eq(U32.sub(a, 1), b))

def axis_up(+a: U32, b: U32) -> Bool:
  Bool.and(Bool.not(U32.is_eq(a, U32.not(0))), U32.is_eq(U32.inc(a), b))

def axis_step(+a: U32, +b: U32) -> Bool:
  Bool.or(axis_down(a, b), axis_up(a, b))

def equal_words(p: P.Site, q: P.Site) -> Bool:
  P.Site{x, z} = p
  P.Site{u, v} = q
  Bool.and(U32.is_eq(x, u), U32.is_eq(z, v))

def unit_words(p: P.Site, q: P.Site) -> Bool:
  P.Site{+x, +z} = p
  P.Site{+u, +v} = q
  Bool.or(Bool.and(axis_step(x, u), U32.is_eq(z, v)),
    Bool.and(U32.is_eq(x, u), axis_step(z, v)))

def far_words(+p: P.Site, +q: P.Site) -> Bool:
  Bool.not(Bool.or(equal_words(p, q), unit_words(p, q)))
