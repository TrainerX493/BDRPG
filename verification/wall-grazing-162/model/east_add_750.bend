import Base
import ./step.bend as S

def sum_0() -> {Nat.add(0n, 750n) == 750n : Nat}:
  {==}

def advance_l_125() -> {Nat.add(125n, 0n) == 125n : Nat}:
  {==}
def advance_r_125() -> {Nat.add(125n, 750n) == 875n : Nat}:
  {==}
def sum_125() -> {Nat.add(125n, 750n) == 875n : Nat}:
  S.prepend(125n, 0n, 750n, 750n, 125n, 875n,
    advance_l_125(), advance_r_125(), sum_0())

def advance_l_250() -> {Nat.add(125n, 125n) == 250n : Nat}:
  {==}
def advance_r_250() -> {Nat.add(125n, 875n) == 1000n : Nat}:
  {==}
def sum_250() -> {Nat.add(250n, 750n) == 1000n : Nat}:
  S.prepend(125n, 125n, 750n, 875n, 250n, 1000n,
    advance_l_250(), advance_r_250(), sum_125())

def advance_l_375() -> {Nat.add(125n, 250n) == 375n : Nat}:
  {==}
def advance_r_375() -> {Nat.add(125n, 1000n) == 1125n : Nat}:
  {==}
def sum_375() -> {Nat.add(375n, 750n) == 1125n : Nat}:
  S.prepend(125n, 250n, 750n, 1000n, 375n, 1125n,
    advance_l_375(), advance_r_375(), sum_250())

def advance_l_500() -> {Nat.add(125n, 375n) == 500n : Nat}:
  {==}
def advance_r_500() -> {Nat.add(125n, 1125n) == 1250n : Nat}:
  {==}
def sum_500() -> {Nat.add(500n, 750n) == 1250n : Nat}:
  S.prepend(125n, 375n, 750n, 1125n, 500n, 1250n,
    advance_l_500(), advance_r_500(), sum_375())

def advance_l_625() -> {Nat.add(125n, 500n) == 625n : Nat}:
  {==}
def advance_r_625() -> {Nat.add(125n, 1250n) == 1375n : Nat}:
  {==}
def sum_625() -> {Nat.add(625n, 750n) == 1375n : Nat}:
  S.prepend(125n, 500n, 750n, 1250n, 625n, 1375n,
    advance_l_625(), advance_r_625(), sum_500())

def advance_l_750() -> {Nat.add(125n, 625n) == 750n : Nat}:
  {==}
def advance_r_750() -> {Nat.add(125n, 1375n) == 1500n : Nat}:
  {==}
def sum_750() -> {Nat.add(750n, 750n) == 1500n : Nat}:
  S.prepend(125n, 625n, 750n, 1375n, 750n, 1500n,
    advance_l_750(), advance_r_750(), sum_625())

def advance_l_875() -> {Nat.add(125n, 750n) == 875n : Nat}:
  {==}
def advance_r_875() -> {Nat.add(125n, 1500n) == 1625n : Nat}:
  {==}
def sum_875() -> {Nat.add(875n, 750n) == 1625n : Nat}:
  S.prepend(125n, 750n, 750n, 1500n, 875n, 1625n,
    advance_l_875(), advance_r_875(), sum_750())

def advance_l_1000() -> {Nat.add(125n, 875n) == 1000n : Nat}:
  {==}
def advance_r_1000() -> {Nat.add(125n, 1625n) == 1750n : Nat}:
  {==}
def sum_1000() -> {Nat.add(1000n, 750n) == 1750n : Nat}:
  S.prepend(125n, 875n, 750n, 1625n, 1000n, 1750n,
    advance_l_1000(), advance_r_1000(), sum_875())

def advance_l_1125() -> {Nat.add(125n, 1000n) == 1125n : Nat}:
  {==}
def advance_r_1125() -> {Nat.add(125n, 1750n) == 1875n : Nat}:
  {==}
def sum_1125() -> {Nat.add(1125n, 750n) == 1875n : Nat}:
  S.prepend(125n, 1000n, 750n, 1750n, 1125n, 1875n,
    advance_l_1125(), advance_r_1125(), sum_1000())

def advance_l_1250() -> {Nat.add(125n, 1125n) == 1250n : Nat}:
  {==}
def advance_r_1250() -> {Nat.add(125n, 1875n) == 2000n : Nat}:
  {==}
def sum_1250() -> {Nat.add(1250n, 750n) == 2000n : Nat}:
  S.prepend(125n, 1125n, 750n, 1875n, 1250n, 2000n,
    advance_l_1250(), advance_r_1250(), sum_1125())

def advance_l_1375() -> {Nat.add(125n, 1250n) == 1375n : Nat}:
  {==}
def advance_r_1375() -> {Nat.add(125n, 2000n) == 2125n : Nat}:
  {==}
def sum_1375() -> {Nat.add(1375n, 750n) == 2125n : Nat}:
  S.prepend(125n, 1250n, 750n, 2000n, 1375n, 2125n,
    advance_l_1375(), advance_r_1375(), sum_1250())

def advance_l_1500() -> {Nat.add(125n, 1375n) == 1500n : Nat}:
  {==}
def advance_r_1500() -> {Nat.add(125n, 2125n) == 2250n : Nat}:
  {==}
def sum_1500() -> {Nat.add(1500n, 750n) == 2250n : Nat}:
  S.prepend(125n, 1375n, 750n, 2125n, 1500n, 2250n,
    advance_l_1500(), advance_r_1500(), sum_1375())

def advance_l_1625() -> {Nat.add(125n, 1500n) == 1625n : Nat}:
  {==}
def advance_r_1625() -> {Nat.add(125n, 2250n) == 2375n : Nat}:
  {==}
def sum_1625() -> {Nat.add(1625n, 750n) == 2375n : Nat}:
  S.prepend(125n, 1500n, 750n, 2250n, 1625n, 2375n,
    advance_l_1625(), advance_r_1625(), sum_1500())

def advance_l_1750() -> {Nat.add(125n, 1625n) == 1750n : Nat}:
  {==}
def advance_r_1750() -> {Nat.add(125n, 2375n) == 2500n : Nat}:
  {==}
def sum_1750() -> {Nat.add(1750n, 750n) == 2500n : Nat}:
  S.prepend(125n, 1625n, 750n, 2375n, 1750n, 2500n,
    advance_l_1750(), advance_r_1750(), sum_1625())

def advance_l_1875() -> {Nat.add(125n, 1750n) == 1875n : Nat}:
  {==}
def advance_r_1875() -> {Nat.add(125n, 2500n) == 2625n : Nat}:
  {==}
def sum_1875() -> {Nat.add(1875n, 750n) == 2625n : Nat}:
  S.prepend(125n, 1750n, 750n, 2500n, 1875n, 2625n,
    advance_l_1875(), advance_r_1875(), sum_1750())

def advance_l_2000() -> {Nat.add(125n, 1875n) == 2000n : Nat}:
  {==}
def advance_r_2000() -> {Nat.add(125n, 2625n) == 2750n : Nat}:
  {==}
def sum_2000() -> {Nat.add(2000n, 750n) == 2750n : Nat}:
  S.prepend(125n, 1875n, 750n, 2625n, 2000n, 2750n,
    advance_l_2000(), advance_r_2000(), sum_1875())

def advance_l_2125() -> {Nat.add(125n, 2000n) == 2125n : Nat}:
  {==}
def advance_r_2125() -> {Nat.add(125n, 2750n) == 2875n : Nat}:
  {==}
def sum_2125() -> {Nat.add(2125n, 750n) == 2875n : Nat}:
  S.prepend(125n, 2000n, 750n, 2750n, 2125n, 2875n,
    advance_l_2125(), advance_r_2125(), sum_2000())

def advance_l_2250() -> {Nat.add(125n, 2125n) == 2250n : Nat}:
  {==}
def advance_r_2250() -> {Nat.add(125n, 2875n) == 3000n : Nat}:
  {==}
def sum_2250() -> {Nat.add(2250n, 750n) == 3000n : Nat}:
  S.prepend(125n, 2125n, 750n, 2875n, 2250n, 3000n,
    advance_l_2250(), advance_r_2250(), sum_2125())

def advance_l_2375() -> {Nat.add(125n, 2250n) == 2375n : Nat}:
  {==}
def advance_r_2375() -> {Nat.add(125n, 3000n) == 3125n : Nat}:
  {==}
def sum_2375() -> {Nat.add(2375n, 750n) == 3125n : Nat}:
  S.prepend(125n, 2250n, 750n, 3000n, 2375n, 3125n,
    advance_l_2375(), advance_r_2375(), sum_2250())

def advance_l_2500() -> {Nat.add(125n, 2375n) == 2500n : Nat}:
  {==}
def advance_r_2500() -> {Nat.add(125n, 3125n) == 3250n : Nat}:
  {==}
def sum_2500() -> {Nat.add(2500n, 750n) == 3250n : Nat}:
  S.prepend(125n, 2375n, 750n, 3125n, 2500n, 3250n,
    advance_l_2500(), advance_r_2500(), sum_2375())

def advance_l_2625() -> {Nat.add(125n, 2500n) == 2625n : Nat}:
  {==}
def advance_r_2625() -> {Nat.add(125n, 3250n) == 3375n : Nat}:
  {==}
def sum_2625() -> {Nat.add(2625n, 750n) == 3375n : Nat}:
  S.prepend(125n, 2500n, 750n, 3250n, 2625n, 3375n,
    advance_l_2625(), advance_r_2625(), sum_2500())

def advance_l_2750() -> {Nat.add(125n, 2625n) == 2750n : Nat}:
  {==}
def advance_r_2750() -> {Nat.add(125n, 3375n) == 3500n : Nat}:
  {==}
def sum_2750() -> {Nat.add(2750n, 750n) == 3500n : Nat}:
  S.prepend(125n, 2625n, 750n, 3375n, 2750n, 3500n,
    advance_l_2750(), advance_r_2750(), sum_2625())

def advance_l_2875() -> {Nat.add(125n, 2750n) == 2875n : Nat}:
  {==}
def advance_r_2875() -> {Nat.add(125n, 3500n) == 3625n : Nat}:
  {==}
def sum_2875() -> {Nat.add(2875n, 750n) == 3625n : Nat}:
  S.prepend(125n, 2750n, 750n, 3500n, 2875n, 3625n,
    advance_l_2875(), advance_r_2875(), sum_2750())

def advance_l_3000() -> {Nat.add(125n, 2875n) == 3000n : Nat}:
  {==}
def advance_r_3000() -> {Nat.add(125n, 3625n) == 3750n : Nat}:
  {==}
def sum_3000() -> {Nat.add(3000n, 750n) == 3750n : Nat}:
  S.prepend(125n, 2875n, 750n, 3625n, 3000n, 3750n,
    advance_l_3000(), advance_r_3000(), sum_2875())
