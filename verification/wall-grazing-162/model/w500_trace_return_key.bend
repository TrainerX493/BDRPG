import Base
import ./subject.bend as M

def scene_return_key(s: M.Scene) -> M.Key:
  M.Scene{_, west, east, _, _, _, _, _} = s
  M.Neighbor{M.id_of(east), M.id_of(west)}
