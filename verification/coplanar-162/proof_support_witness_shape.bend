import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_blend_ends.bend as B
import ./proof_support_identity.bend as H

def example_fits() -> {S.body_fits(W.pair()) == True{} : Bool}:
  {==}

def example_is_adjacent() -> {S.adjacent_pair(W.pair()) == True{} : Bool}:
  {==}

def example_in_domain() -> {S.valid_pair(W.pair()) == True{} : Bool}:
  H.and_intro(S.body_fits(W.pair()), S.adjacent_pair(W.pair()), example_fits(), example_is_adjacent())

def overhang_source_leg() ->
    {S.leg_at(W.overhang(), 0n) == Some{W.overhang_leg()} : Maybe<&2, T.Leg>}:
  {==}

def late_source_leg() ->
    {S.leg_at(W.late_hover(), 1n) == Some{W.late_leg()} : Maybe<&2, T.Leg>}:
  {==}

def one_source_parameter() -> {S.unit_parameter(W.one_parameter()) == True{} : Bool}:
  B.one_parameter()

def half_source_parameter() -> {S.unit_parameter(W.half_parameter()) == True{} : Bool}:
  {==}
