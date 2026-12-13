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

test('clear resets a populated world, including the player', async () => {
  const { exports: core } = await WebAssembly.instantiate(wasm);
  core.clear();
  assert.equal(core.add(0, 0, 0, 3, 0, 0), 1);
  assert.equal(core.walk(1), 1);
  assert.equal(core.position(1), 1);
  core.clear();
  assert.equal(core.add(0, 0, 0, 3, 0, 0), 1);
  assert.deepEqual([core.position(0), core.position(1)], [0, 0]);
});

test('painted_continuation rejects headings outside 0 to 15', async () => {
  const { exports: core } = await WebAssembly.instantiate(wasm);
  for (const wanted of [16, 17, 255, 256]) {
    assert.equal(core.painted_continuation(wanted, 0), -1, `heading ${wanted}, no exits`);
    assert.equal(core.painted_continuation(wanted, 0xffff), -1, `heading ${wanted}, every exit`);
  }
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
    // Each label is one piece ending at its cell. It starts where the piece of the previous
    // cell, or of the junction named in branchFrom, ends, so turns sit at the cell they turn at.
    // wallAfter names a list neighbor natively but a parent piece here, so they never mix.
    assert.ok(route.wallAfter === undefined || route.branchFrom === undefined);
    const parent = i => route.branchFrom?.[i] ?? i - 1;
    const heading = (a, b) => {
      const [ax, ay] = route.cells[a], [bx, by] = route.cells[b];
      const h = [0, 2, 4, 6, 8, 10, 12, 14].find(
          h => Math.sign(core.vector(h, 0)) === bx - ax && Math.sign(core.vector(h, 1)) === by - ay);
      assert.ok(h !== undefined, `cells ${a} and ${b} are not neighbors`);
      return h;
    };
    const ends = [];
    for (let i = 0; i < route.cells.length; i++) {
      const h = i === 0 ? heading(0, 1) : heading(parent(i), i);
      const [x, y] = i === 0 ? [0, 0] : ends[parent(i)];
      const entryWall = route.wallAfter === i - 1 ? 1 : 0;
      assert.equal(core.add(x, y, h, 1, route.cells[i][2], entryWall), 1);
      ends.push([x + core.vector(h, 0), y + core.vector(h, 1)]);
    }
    for (const move of route.moves) {
      const before = core.position(0);
      const arrive = move.passageArrive ?? move.arrive;
      assert.equal(Boolean(core.walk(move.input)), before !== arrive);
      assert.equal(core.position(0), arrive);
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

// The Browser Workshop's bend rule from 76022fc:editor/painter.js:413-419, replaced in 83a209d.
// The bends filter and its check are verbatim; -1 stands for 'Passage blocked.'
// The rule ran only when the wanted heading had no exit.
function legacyContinuation(wanted, exitMask) {
  const exits = () => [...Array(16).keys()].filter(h => exitMask & (1 << h));
  const bends =
      exits().filter(h => Math.min((h - wanted + 16) % 16, (wanted - h + 16) % 16) <= 2);
  if (bends.length !== 1) {
    return -1;
  }
  return bends[0];
}

test('painted_continuation matches the legacy bend rule on all 524,288 inputs', async () => {
  const {exports: core} = await WebAssembly.instantiate(wasm);
  let compared = 0;
  for (let wanted = 0; wanted < 16; wanted++) {
    for (let exitMask = 0; exitMask < 1 << 16; exitMask++) {
      if (exitMask & (1 << wanted)) continue;
      const wasmResult = core.painted_continuation(wanted, exitMask);
      const legacyResult = legacyContinuation(wanted, exitMask);
      if (wasmResult !== legacyResult)
        assert.fail(`wanted ${wanted}, exits 0x${exitMask.toString(16).padStart(4, '0')}: ` +
                    `Wasm ${wasmResult}, legacy ${legacyResult}`);
      compared++;
    }
  }
  assert.equal(compared, 524288);
});
