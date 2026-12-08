// Exercise the bundled event handlers with an in-memory DOM. Rendering and browser
// file-picker behavior are outside the scope of these tests.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const html = await readFile(new URL('../target/Passage Workshop.html', import.meta.url), 'utf8');
const script = html.match(/<script>([\s\S]*)<\/script>/)[1];
const noop = () => {};
async function workshop() {
  let fills = 0;
  const context = new Proxy({fill: () => fills++}, {get: (obj, key) => obj[key] ?? noop});
  function element() {
    return {
      child: {}, clientWidth: 252, clientHeight: 172, value: '', textContent: '',
      getContext: () => context, getBoundingClientRect: () => ({left: 0, top: 0}),
      setPointerCapture: noop, releasePointerCapture: noop, setAttribute: noop,
      replaceChildren: noop, add: noop, querySelector() { return this.child; }
    };
  }
  const nodes = new Map([...html.matchAll(/ id="([^"]+)"/g)].map(([, id]) => [id, element()]));
  const get = id => nodes.get(id);
  const tools = ['floor', 'wall', 'smart', 'marker', 'erase'].map(tool => ({...element(), dataset: {tool}}));
  const document = {getElementById: get, querySelectorAll: () => tools, addEventListener: noop};
  const globals = {
    document, window: {devicePixelRatio: 1}, atob, WebAssembly, structuredClone,
    Option: class {}, ResizeObserver: class { observe() {} },
    Path2D: class { moveTo() {} lineTo() {} closePath() {} }
  };
  await runInNewContext(script, globals);
  assert.equal(get('state').textContent, '0 floor squares · 0 walls');

  function selectFile(contents) {
    const file = get('file');
    file.files = [{size: 100, text: () => contents}];
    file.value = 'painting.json';
    return file.onchange({target: file});
  }

  function clickCell(x, y) {
    // At 252 × 172, the 24 × 16 sheet has 10 px cells and a 6 px border.
    const event = {button: 0, pointerId: 1, clientX: 6 + x * 10, clientY: 6 + y * 10};
    get('paintCanvas').onpointerdown(event);
    get('paintCanvas').onpointerup(event);
  }
  function hoverCell(x, y) {
    fills = 0;
    get('paintCanvas').onpointermove({pointerId: 1, clientX: 6 + x * 10, clientY: 6 + y * 10});
    return fills;
  }
  return {get, selectFile, clickCell, hoverCell, tools};
}

const saved = floors => JSON.stringify({version: 3, floors, walls: []});
const empty = saved([]);

test('the file input resets after a painted import and the latest selection wins', async () => {
  const {get, selectFile} = await workshop();
  let finishFirst;
  const slow = selectFile(new Promise(resolve => { finishFirst = resolve; }));
  await selectFile(saved([{x: 512, y: 512, h: 0, note: 'recent'}]));
  assert.equal(get('file').value, '');
  finishFirst(empty);
  await slow;
  assert.equal(get('state').textContent, '1 floor squares · 0 walls');
  await selectFile(empty);
  assert.equal(get('state').textContent, '0 floor squares · 0 walls');
});

test('floor and room brushes keep new diagonal footprints on the sheet', async () => {
  const {get, selectFile, clickCell, hoverCell, tools} = await workshop();
  get('fine').onclick();
  assert.equal(hoverCell(0.5, 0.5), 0);
  assert.equal(hoverCell(1.5, 1.5), 1);
  clickCell(0.5, 0.5);
  assert.equal(get('state').textContent, '0 floor squares · 0 walls');
  tools.find(t => t.dataset.tool === 'smart').onclick();
  clickCell(0.5, 0.5);
  assert.equal(get('state').textContent, '0 floor squares · 0 walls');
  tools.find(t => t.dataset.tool === 'floor').onclick();
  clickCell(1.5, 1.5);
  assert.equal(get('state').textContent, '1 floor squares · 0 walls');
  // Older workshop exports can already have a diamond on an outermost center.
  await selectFile(saved([{x: 512, y: 512, h: 2, centered: true, note: 'legacy'}]));
  assert.equal(get('notice').textContent, 'Painted map imported.');
  assert.equal(get('state').textContent, '1 floor squares · 0 walls');
});

for (const version of [2, 3]) {
  test(`painted v${version} rejects duplicate edges without changing map or history`, async () => {
    const {get, selectFile} = await workshop();
    const wall = [[0, 0], [1024, 0]];
    const reverse = [...wall].reverse();
    const other = [[0, 0], [0, 1024]];
    const load = (walls, generatedWalls) =>
      selectFile(JSON.stringify({version, floors: [], walls, generatedWalls}));
    await load([reverse]);
    assert.equal(get('notice').textContent, 'Painted map imported.');
    await load([reverse, other]);
    get('undo').onclick(); // Both undo and redo are available at this point.
    for (const duplicate of [wall, reverse]) {
      await load([wall, duplicate]);
      assert.equal(get('notice').textContent, 'Import failed. Duplicate painted wall.');
      assert.equal(get('state').textContent, '0 floor squares · 1 walls');
    }
    const key = '0,0/1024,0';
    await load([wall, other], [key, key]);
    assert.equal(get('notice').textContent, 'Import failed. Invalid generated room wall.');
    get('redo').onclick();
    assert.equal(get('state').textContent, '0 floor squares · 2 walls');
    get('undo').onclick();
    get('undo').onclick();
    assert.equal(get('state').textContent, '0 floor squares · 0 walls');
  });
}

const routes = JSON.parse(await readFile(new URL('../verification/movement-routes.json', import.meta.url)));
// Painted v3 has a single level. Run only traces it can represent without losing information.
for (const route of routes.filter(r => r.cells.every(cell => cell[2] === 0))) {
  test('painted route: ' + route.name, async () => {
    const {get, selectFile} = await workshop();
    const floors = route.cells.map(([x, y], i) =>
      ({x: x * 1024 + 512, y: y * 1024 + 512, h: 0, note: 'Node ' + i}));
    const walls = [];
    if (route.wallAfter !== undefined) {
      const a = floors[route.wallAfter], b = floors[route.wallAfter + 1];
      const mx = (a.x + b.x) / 2, my = (a.y + b.y) / 2;
      const dx = (b.x - a.x) / 2, dy = (b.y - a.y) / 2;
      walls.push([[mx - dy, my + dx], [mx + dy, my - dx]]);
    }
    await selectFile(JSON.stringify({version: 3, floors, walls}));
    get('play').onclick();
    assert.equal(get('notice').textContent, 'Node 0');
    for (const move of route.moves) {
      if (move.paintedTurn) get(move.paintedTurn).onclick();
      get(move.input === 1 ? 'paintForward' : 'paintBack').onclick();
      assert.equal(get('notice').textContent, move.paintedNotice ?? 'Node ' + move.arrive);
    }
    if (route.paintedAfterLeftTurn !== undefined) {
      get('turnLeft').onclick();
      get('paintForward').onclick();
      assert.equal(get('notice').textContent, 'Node ' + route.paintedAfterLeftTurn);
    }
  });
}

for (const {name, notice, fork, wallAhead} of [
  {name: 'follows a single shallow bend', notice: 'Upper'},
  {name: 'waits at a fork', notice: 'Passage blocked.', fork: true},
  {name: 'stops at a wall ahead of an open shallow bend', notice: 'Wall.', wallAhead: true}
]) {
  test('painted forward ' + name, async () => {
    const {get, selectFile} = await workshop();
    const tile = (x, y, note) => ({x, y, note, h: 2, centered: true});
    const floors = [tile(512, 1536, 'Start'), tile(1536, 1536, 'Bend'), tile(2560, 512, 'Upper')];
    if (fork) floors.push(tile(2560, 2560, 'Lower'));
    // At x = 2048 the diagonal crosses y = 1024, above the wall.
    const walls = wallAhead ? [[[2048, 1280], [2048, 2304]]] : [];
    await selectFile(JSON.stringify({version: 3, floors, walls}));
    assert.equal(get('notice').textContent, 'Painted map imported.');
    get('play').onclick();
    get('paintForward').onclick();
    assert.equal(get('notice').textContent, 'Bend');
    assert.equal(get('snapLabel').textContent, 'Facing E');
    get('paintForward').onclick();
    assert.equal(get('notice').textContent, notice);
    if (wallAhead) {
      assert.equal(get('snapLabel').textContent, 'Facing E');
      get('paintBack').onclick();
      assert.equal(get('notice').textContent, 'Start');
      get('paintForward').onclick();
      assert.equal(get('notice').textContent, 'Bend');
      get('rotateFacing').onclick();
      get('paintForward').onclick();
      assert.equal(get('notice').textContent, 'Upper');
    }
  });
}
