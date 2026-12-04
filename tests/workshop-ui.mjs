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
