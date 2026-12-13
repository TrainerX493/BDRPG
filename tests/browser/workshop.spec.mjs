// Real-browser checks for the built Passage Workshop page. tests/workshop-ui.mjs covers the same
// logic in a fake DOM; these catch what only a browser shows: wasm loading, layout, pointer
// events and what the canvas actually draws.
import { test, expect } from '@playwright/test';

const page_url = '/Passage%20Workshop.html';
const cols = 24, rows = 16; // editor/painter.js

// Fail any test whose page throws or logs an error. The list stays null when the page never
// opened, such as when the browser failed to start, so that failure is reported alone.
let problems = null;
test.beforeEach(async ({ page }) => {
  problems = [];
  page.on('pageerror', error => problems.push(error.message));
  page.on('console', message => message.type() === 'error' && problems.push(message.text()));
  await page.goto(page_url);
  // The app reports a failed load (such as bad wasm) only in #notice, so read both: a failure then
  // shows its reason instead of a bare "Loading map".
  const state = page.locator('#state'), notice = page.locator('#notice');
  await expect
    .poll(async () => ({ state: await state.textContent(), notice: await notice.textContent() }), {
      message: 'the workshop loads an empty map with no notice',
    })
    .toEqual({ state: '0 floor squares · 0 walls', notice: '' });
});

test.afterEach(() => {
  const seen = problems;
  problems = null;
  if (seen) expect(seen, 'page errors').toEqual([]);
});

// The point at the centre of grid cell (x, y), in page coordinates. The painter fits the grid
// inside the canvas with a 6px margin and centres it (painter.js render).
async function cellPoint(page, x, y) {
  const box = await page.locator('#paintCanvas').boundingBox();
  const scale = Math.min((box.width - 12) / cols, (box.height - 12) / rows);
  const left = box.x + (box.width - cols * scale) / 2, top = box.y + (box.height - rows * scale) / 2;
  return [left + (x + 0.5) * scale, top + (y + 0.5) * scale];
}

// The colour the canvas drew at the centre of grid cell (x, y), as '#rrggbb'. A half-cell x
// gives the edge between two cells.
async function cellColour(page, x, y) {
  const [px, py] = await cellPoint(page, x, y);
  return page.locator('#paintCanvas').evaluate((canvas, [px, py]) => {
    const box = canvas.getBoundingClientRect();
    const sx = Math.floor((px - box.left) * canvas.width / box.width);
    const sy = Math.floor((py - box.top) * canvas.height / box.height);
    const [r, g, b] = canvas.getContext('2d').getImageData(sx, sy, 1, 1).data;
    return '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('');
  }, [px, py]);
}

// Moving the pointer off the canvas clears the hover highlight, so only the map is drawn. If a
// colour check below fails with a slightly different colour, look at the hover first.
async function leaveCanvas(page) {
  await page.mouse.move(0, 0);
}

const floor = '#afccac', paper = '#f5f3e7', wall = '#31483d', player = '#9a4828'; // painter.js render

test('dragging the floor brush paints squares, and undo removes them', async ({ page }) => {
  const canvas = page.locator('#paintCanvas');
  await leaveCanvas(page);
  const before = await canvas.screenshot();
  await page.mouse.move(...await cellPoint(page, 4, 4));
  await page.mouse.down();
  for (let x = 5; x <= 7; x++) await page.mouse.move(...await cellPoint(page, x, 4), { steps: 4 });
  await page.mouse.up();

  await expect(page.locator('#state')).toHaveText('4 floor squares · 0 walls');
  await leaveCanvas(page);
  for (let x = 4; x <= 7; x++) expect(await cellColour(page, x, 4), `cell ${x},4 (hover cleared)`).toBe(floor);
  expect(await cellColour(page, 8, 4), 'cell 8,4 (hover cleared)').toBe(paper);

  await expect(page.locator('#undo')).toBeEnabled();
  await page.locator('#undo').click();
  await expect(page.locator('#state')).toHaveText('0 floor squares · 0 walls');
  await expect(page.locator('#redo')).toBeEnabled();
  await leaveCanvas(page);
  for (let x = 4; x <= 7; x++) expect(await cellColour(page, x, 4), `cell ${x},4 (hover cleared)`).toBe(paper);
  expect(await canvas.screenshot()).toEqual(before);
});

test('the wall brush places a wall on a click', async ({ page }) => {
  await page.locator('#paintTools [data-tool="wall"]').click();
  await expect(page.locator('#paintTools [data-tool="wall"]')).toHaveAttribute('aria-pressed', 'true');
  // Click between two cells so the nearest edge is unambiguous.
  const [x, y] = await cellPoint(page, 4, 4);
  const [right] = await cellPoint(page, 5, 4);
  await page.mouse.click((x + right) / 2, y);
  await expect(page.locator('#state')).toHaveText('0 floor squares · 1 walls');
  // The wall sits on the edge between cells 4 and 5, not elsewhere.
  await leaveCanvas(page);
  expect(await cellColour(page, 4.5, 4), 'edge 4.5,4 (hover cleared)').toBe(wall);
});

test('playtest starts on a painted square and returns to editing', async ({ page }) => {
  await page.mouse.click(...await cellPoint(page, 4, 4));
  await expect(page.locator('#state')).toHaveText(/^1 floor squares/);
  await page.locator('#play').click();
  await expect(page.locator('#play')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#paintWalk')).toBeVisible();
  // The player starts on the painted square.
  await expect.poll(() => cellColour(page, 4, 4), { message: 'player at cell 4,4' }).toBe(player);
  await page.locator('#edit').click();
  await expect(page.locator('#paintTools')).toBeVisible();
});
