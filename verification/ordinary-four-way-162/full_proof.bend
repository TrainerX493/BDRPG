import Base
import ./port.bend as P
import ./statements.bend as L
import ./identity_helpers.bend as I
import ./commit_from_bucket.bend as C
import ./table_exact.bend as T

def tile_pair(+a: P.TileId, +b: P.TileId) -> L.TileEquality(a, b):
  (yes => I.tile_sound(a, b, yes), eq => I.tile_complete(a, b, eq))

def site_pair(+a: P.Site, +b: P.Site) -> L.SiteEquality(a, b):
  (yes => I.site_sound(a, b, yes), eq => I.site_complete(a, b, eq))

def key_pair(+a: P.Key, +b: P.Key) -> L.KeyEquality(a, b):
  (yes => I.key_sound(a, b, yes), eq => I.key_complete(a, b, eq))

def L.exact_tile_identity(a, b):
  tile_pair(a, b)

def L.exact_site_identity(a, b):
  site_pair(a, b)

def L.exact_neighbor_key(a, b):
  key_pair(a, b)

def L.exact_walk_table(fs, key):
  yes => T.table(fs, key, yes)

def step_using_table(+fs: List<&2, P.Floor>, current: P.TileId, +key: P.Key) ->
    L.StepDuty(fs, current, key):
  yes => C.from_admitted_table(fs, current, key, ready => T.table(fs, key, ready), yes)

def L.committed_preview_step(fs, current, key):
  step_using_table(fs, current, key)

def L.elbow_progress():
  ({==}, ({==}, {==}))

def L.elbow_refusals():
  ({==}, {==})

def L.end_boundary():
  ({==}, ({==}, ({==}, {==})))

def L.end_both_faults():
  ({==}, Inl{{==}})
