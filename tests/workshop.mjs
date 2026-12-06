// Exercise the actual Wasm payload shipped in the offline editor.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

const html = await readFile(new URL('../target/Passage Workshop.html', import.meta.url), 'utf8');
const payload = html.match(/const encodedCore="([A-Za-z0-9+/=]+)"/);
assert.ok(payload, 'build the workshop with python3 editor/build.py');
const wasm = await WebAssembly.compile(Buffer.from(payload[1], 'base64'));
const cases = JSON.parse(await readFile(new URL('../verification/passage-cases.json', import.meta.url)));

for (const sample of cases) {
  test(sample.name, async () => {
    const { exports: core } = await WebAssembly.instantiate(wasm);
    core.clear();
    for (const piece of sample.pieces) assert.equal(core.add(...piece), 1);
    if (sample.invalidPiece) assert.equal(core.add(...sample.invalidPiece), 0);
    const position = () => [core.position(0), core.position(1), core.position(2)];
    const before = position();
    assert.equal(core.connection(0, 1), sample.status);
    assert.equal(Boolean(core.walk(1)), sample.forward);
    if (sample.forward) {
      assert.equal(core.position(0), sample.status);
      assert.equal(core.walk(-1), 1);
    }
    assert.deepEqual(position(), before);
  });
}

test('a fresh instance starts facing forward before the first reset', async () => {
  const { exports: core } = await WebAssembly.instantiate(wasm);
  assert.equal(core.add(0, 0, 0, 2, 0, 0), 1);
  assert.equal(core.walk(1), 1);
  assert.equal(core.position(1), 1);
  assert.equal(core.position(2), 1);
});

test('a wall at the current level takes precedence over a height gap in either order', async () => {
  const wall = [1024, 0, 0, 1, 0, 1];
  const upper = [1024, 0, 2, 1, 3, 0];
  for (const neighbors of [[wall, upper], [upper, wall]]) {
    const { exports: core } = await WebAssembly.instantiate(wasm);
    core.clear();
    for (const piece of [[0, 0, 0, 1, 0, 0], ...neighbors]) assert.equal(core.add(...piece), 1);
    assert.equal(core.connection(0, 1), -2);
    assert.equal(core.walk(1), 0);
  }
});

const routes = JSON.parse(await readFile(new URL('../verification/movement-routes.json', import.meta.url)));
for (const route of routes) {
  test('passage route: ' + route.name, async () => {
    const {exports: core} = await WebAssembly.instantiate(wasm);
    // Each label is one piece. Connect successive endpoints at the turn of the floor trace.
    let x = 0, y = 0;
    const headings = [[1, 0], [0, -1], [-1, 0], [0, 1]];
    for (let i = 0; i < route.cells.length; i++) {
      const start = Math.min(i, route.cells.length - 2);
      const [ax, ay] = route.cells[start], [bx, by] = route.cells[start + 1];
      const heading = 4 * headings.findIndex(([dx, dy]) => bx - ax === dx && by - ay === dy);
      assert.ok(heading >= 0);
      const entryWall = route.wallAfter === i - 1 ? 1 : 0;
      assert.equal(core.add(x, y, heading, 1, route.cells[i][2], entryWall), 1);
      x += core.vector(heading, 0);
      y += core.vector(heading, 1);
    }
    for (const move of route.moves) {
      const before = core.position(0);
      assert.equal(Boolean(core.walk(move.input)), before !== move.arrive);
      assert.equal(core.position(0), move.arrive);
    }
  });
}

test('packaged bend selection respects wrap, direct priority and ambiguous exits', async () => {
  const {exports: core} = await WebAssembly.instantiate(wasm);
  for (let h = 0; h < 16; h++) {
    for (let other = 0; other < 16; other++) {
      const distance = Math.min((h - other + 16) % 16, (other - h + 16) % 16);
      assert.equal(core.painted_continuation(h, 1 << other), distance <= 2 ? other : -1);
      assert.equal(core.painted_continuation(h, (1 << h) | (1 << other)), h);
    }
    const fork = (1 << ((h + 2) % 16)) | (1 << ((h + 14) % 16));
    assert.equal(core.painted_continuation(h, fork), -1);
    assert.equal(core.painted_continuation(h, 0), -1);
  }
});
