import Base
import ./step.bend as S

# Standalone arithmetic-only entry. No scene predicates or new law.
def sum_0() -> {Nat.add(0n, 750n) == 750n : Nat}:
  {==}

def advance_left_125() -> {Nat.add(125n, 0n) == 125n : Nat}:
  {==}

def advance_total_125() -> {Nat.add(125n, 750n) == 875n : Nat}:
  {==}

def sum_125() -> {Nat.add(125n, 750n) == 875n : Nat}:
  S.prepend(125n, 0n, 750n, 750n, 125n, 875n,
    advance_left_125(), advance_total_125(), sum_0())

def advance_left_250() -> {Nat.add(125n, 125n) == 250n : Nat}:
  {==}

def advance_total_250() -> {Nat.add(125n, 875n) == 1000n : Nat}:
  {==}

def sum_250() -> {Nat.add(250n, 750n) == 1000n : Nat}:
  S.prepend(125n, 125n, 750n, 875n, 250n, 1000n,
    advance_left_250(), advance_total_250(), sum_125())

def advance_left_375() -> {Nat.add(125n, 250n) == 375n : Nat}:
  {==}

def advance_total_375() -> {Nat.add(125n, 1000n) == 1125n : Nat}:
  {==}

def sum_375() -> {Nat.add(375n, 750n) == 1125n : Nat}:
  S.prepend(125n, 250n, 750n, 1000n, 375n, 1125n,
    advance_left_375(), advance_total_375(), sum_250())

def advance_left_500() -> {Nat.add(125n, 375n) == 500n : Nat}:
  {==}

def advance_total_500() -> {Nat.add(125n, 1125n) == 1250n : Nat}:
  {==}

def sum_500() -> {Nat.add(500n, 750n) == 1250n : Nat}:
  S.prepend(125n, 375n, 750n, 1125n, 500n, 1250n,
    advance_left_500(), advance_total_500(), sum_375())

def advance_left_625() -> {Nat.add(125n, 500n) == 625n : Nat}:
  {==}

def advance_total_625() -> {Nat.add(125n, 1250n) == 1375n : Nat}:
  {==}

def sum_625() -> {Nat.add(625n, 750n) == 1375n : Nat}:
  S.prepend(125n, 500n, 750n, 1250n, 625n, 1375n,
    advance_left_625(), advance_total_625(), sum_500())

def advance_left_750() -> {Nat.add(125n, 625n) == 750n : Nat}:
  {==}

def advance_total_750() -> {Nat.add(125n, 1375n) == 1500n : Nat}:
  {==}

def sum_750() -> {Nat.add(750n, 750n) == 1500n : Nat}:
  S.prepend(125n, 625n, 750n, 1375n, 750n, 1500n,
    advance_left_750(), advance_total_750(), sum_625())

def advance_left_875() -> {Nat.add(125n, 750n) == 875n : Nat}:
  {==}

def advance_total_875() -> {Nat.add(125n, 1500n) == 1625n : Nat}:
  {==}

def sum_875() -> {Nat.add(875n, 750n) == 1625n : Nat}:
  S.prepend(125n, 750n, 750n, 1500n, 875n, 1625n,
    advance_left_875(), advance_total_875(), sum_750())

def advance_left_1000() -> {Nat.add(125n, 875n) == 1000n : Nat}:
  {==}

def advance_total_1000() -> {Nat.add(125n, 1625n) == 1750n : Nat}:
  {==}

def add_1000_750() -> {Nat.add(1000n, 750n) == 1750n : Nat}:
  S.prepend(125n, 875n, 750n, 1625n, 1000n, 1750n,
    advance_left_1000(), advance_total_1000(), sum_875())
