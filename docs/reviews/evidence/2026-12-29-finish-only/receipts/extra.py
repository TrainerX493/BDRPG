from controls import *
if __name__=='__main__':
    path='src/dungeon.rs'
    stroke='crates/editor-model/src/stroke.rs'
    mutant('m02b-one-way',[(path,'unique(other.neighbor(side.opposite())?).map(|_| to)','let _ = other; Some(to)')],[1])
    mutant('m02c-threshold',[(path,'self.floors_within_ticks(at, crate::navigation::DEFAULT_ORDINARY_STEP_TICKS);','self.floors_within_ticks(at, crate::navigation::DEFAULT_ORDINARY_STEP_TICKS + 1);')],[1])
    mutant('m01b-equal',[(stroke,'if map.finish(node, to) != Some(self.finish) {','if map.finish(node, to).is_some() || map.finish(node, to).is_none() {')],[0])
    mutant('m03b-wall',[(stroke,'if map.finish(node, to) != Some(self.finish) {','if !map.boundaries().contains_key(&edge) && map.finish(node, to) != Some(self.finish) {')],[2])
    mutant('m03c-readonly',[(stroke,'if map.finish(node, to) != Some(self.finish) {','if crate::editable_elevation(map.floors()[&to].level) && map.finish(node, to) != Some(self.finish) {')],[2])
    mutant('m04b-roof',[(stroke,'if map.finish(node, to) != Some(self.finish) {','if map.layout().custom_surfaces().is_empty() && map.finish(node, to) != Some(self.finish) {')],[3])
