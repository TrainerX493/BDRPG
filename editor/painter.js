function createPainter(core, notice) {
  const $ = id => document.getElementById(id);
  const canvas = $('paintCanvas'), ctx = canvas.getContext('2d');
  const unit = 1024, cols = 24, rows = 16;
  const vectors = Array.from({length: 16}, (_, i) => [core.vector(i, 0), core.vector(i, 1)]);
  const gridVectors =
      vectors.map(([x, y], h) => h % 4 === 2 ? [Math.sign(x) * unit, Math.sign(y) * unit] : [x, y]);
  const pointKey = ([x, y]) => x + ',' + y;
  const shifted = ([x, y], h, steps = gridVectors) => [x + steps[h][0], y + steps[h][1]];
  const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
  const edgeKey = (a, b) => [pointKey(a), pointKey(b)].sort().join('/');
  const cross = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  const floors = new Map(), walls = new Map(), generated = new Set();
  const past = [], future = [];
  const updateModel = createModelView(() => paintedMesh(floors, walls, footprint, unit));
  let tool = 'floor', diagonalBrush = false, stroke = null, hover = null, player = null,
      heading = 0;
  let scale = 1, ox = 0, oy = 0;
  const hints = {
    smart:
        'Drag between opposite corners to fill a room. Release to build its outer walls. G rotates the room by 45°.',
    floor: 'Drag to paint floor squares. Paint adjacent rows to make a room.',
    wall: 'Click a grid edge for one wall, or drag from a corner to draw a wall.',
    erase: 'Drag across floors to erase them. Aim at a wall to erase the boundary.',
    marker: 'Enter a label, then click a painted floor to place a marker.'
  };
  const save = () => ({
    version: 3,
    floors: [...floors.values()].map(f => ({...f})),
    generatedWalls: [...generated],
    walls: [...walls.values()].map(e => e.map(p => [...p]))
  });
  function apply(map) {
    floors.clear();
    walls.clear();
    generated.clear();
    for (const key of map.generatedWalls ?? []) generated.add(key);
    for (const f of map.floors) floors.set(pointKey([f.x, f.y]), {...f});
    for (const [a, b] of map.walls) walls.set(edgeKey(a, b), [a, b]);
    updateModel();
  }
  function remember(before) {
    past.push(before);
    if (past.length > 50) past.shift();
    future.length = 0;
  }
  function history(from, to) {
    if (player || stroke || !from.length) return;
    to.push(save());
    apply(from.pop());
    render();
    notice('');
  }
  const inside = ([x, y]) => x >= 0 && y >= 0 && x <= cols * unit && y <= rows * unit;
  const insideFloor = ([x, y]) =>
      x >= unit / 2 && y >= unit / 2 && x <= (cols - .5) * unit && y <= (rows - .5) * unit;
  function load(map) {
    const validPoint = p =>
        Array.isArray(p) && p.length === 2 && p.every(Number.isSafeInteger) && inside(p);
    if (!Array.isArray(map.floors) || map.floors.length > 2048 || !Array.isArray(map.walls) ||
        map.walls.length > 4096)
      throw Error('Invalid painted map size.');
    const seen = new Set();
    for (const f of map.floors) {
      if (!f || !validPoint([f.x, f.y]) || !insideFloor([f.x, f.y]) || !Number.isInteger(f.h) ||
          f.h < 0 || f.h > 15 || typeof f.note !== 'string' || f.note.length > 160 ||
          seen.has(pointKey([f.x, f.y])))
        throw Error('Invalid painted floor.');
      if (f.centered !== undefined &&
          (f.centered !== true || f.h % 4 !== 2 || f.x % unit !== unit / 2 ||
           f.y % unit !== unit / 2))
        throw Error('Invalid centered tile.');
      seen.add(pointKey([f.x, f.y]));
    }
    const keys = new Set();
    for (const wall of map.walls) {
      if (!Array.isArray(wall) || wall.length !== 2 || !wall.every(validPoint) ||
          ![...vectors, ...gridVectors].some(
              ([x, y]) => wall[0][0] + x === wall[1][0] && wall[0][1] + y === wall[1][1]))
        throw Error('Invalid painted wall.');
      const key = edgeKey(...wall);
      if (keys.has(key)) throw Error('Duplicate painted wall.');
      keys.add(key);
    }
    if (map.generatedWalls !== undefined &&
        (!Array.isArray(map.generatedWalls) || map.generatedWalls.length > map.walls.length ||
         new Set(map.generatedWalls).size !== map.generatedWalls.length ||
         map.generatedWalls.some(key => !keys.has(key))))
      throw Error('Invalid generated room wall.');
    cancel();
    remember(save());
    apply(map);
  }
  const cell = p => p.map(n => (Math.floor(n / unit) + .5) * unit);
  const corner = p => p.map(n => Math.round(n / unit) * unit);
  function nearestFloor(p) {
    let best, limit = Infinity;
    for (const f of floors.values()) {
      const center = [f.x, f.y], d = distance(p, center);
      if (d >= limit || d > unit) continue;
      const corners = footprint(f);
      if (corners.every((pt, i) => cross(pt, corners[(i + 1) % 4], p) <= 1e-6)) {
        best = center;
        limit = d;
      }
    }
    return best;
  }
  function brushHeading(dx, dy) {
    const offset = diagonalBrush ? 2 : 0;
    const angle = Math.atan2(-dy, dx) * 8 / Math.PI;
    return (Math.round((angle - offset) / 4) * 4 + offset + 16) % 16;
  }
  function basis(diagonal, centered = true) {
    const steps = centered ? gridVectors : vectors;
    return diagonal ? [steps[14], steps[2]] : [vectors[0], vectors[4]];
  }
  function offset(origin, u, v, i, j) {
    return [origin[0] + i * u[0] + j * v[0], origin[1] + i * u[1] + j * v[1]];
  }
  function indexAlong(p, origin, axis) {
    return Math.round(
        ((p[0] - origin[0]) * axis[0] + (p[1] - origin[1]) * axis[1]) /
        (axis[0] * axis[0] + axis[1] * axis[1]));
  }
  function tileCorners(p, diagonal, centered = true) {
    const [u, v] = basis(diagonal, centered);
    return [[-.5, -.5], [.5, -.5], [.5, .5], [-.5, .5]].map(([i, j]) => offset(p, u, v, i, j));
  }
  function footprint(f) {
    if (f.h % 4 === 0 || f.h % 4 === 2) return tileCorners([f.x, f.y], f.h % 4 === 2, !!f.centered);
    const a = -f.h * Math.PI / 8, u = [Math.cos(a) * unit, Math.sin(a) * unit], v = [u[1], -u[0]];
    return [[-.5, -.5], [.5, -.5], [.5, .5], [-.5, .5]].map(
        ([i, j]) => offset([f.x, f.y], u, v, i, j));
  }
  function wallAnchor(p) {
    let best = corner(p), limit = unit * .46;
    function consider(pt) {
      const d = distance(p, pt);
      if (d < limit && inside(pt)) {
        limit = d;
        best = pt;
      }
    }
    for (const ends of walls.values()) ends.forEach(consider);
    for (const f of floors.values()) {
      if (f.h % 4 !== 2 || distance([f.x, f.y], p) > unit * 1.3) continue;
      footprint(f).forEach(consider);
    }
    return best;
  }
  function nearestEdge(p) {
    if (diagonalBrush) {
      const start = wallAnchor(p);
      const candidates =
          [2, 6, 10, 14].map(h => [start, shifted(start, h)]).filter(edge => inside(edge[1]));
      candidates.sort((a, b) => wallDistance(p, a) - wallDistance(p, b));
      return candidates[0];
    }
    const c = cell(p), dx = p[0] - c[0], dy = p[1] - c[1];
    if (Math.abs(dx) > Math.abs(dy)) {
      const x = c[0] + Math.sign(dx) * unit / 2;
      return [[x, c[1] - unit / 2], [x, c[1] + unit / 2]];
    }
    const y = c[1] + (dy >= 0 ? 1 : -1) * unit / 2;
    return [[c[0] - unit / 2, y], [c[0] + unit / 2, y]];
  }
  function wallDistance(p, [a, b]) {
    const dx = b[0] - a[0], dy = b[1] - a[1];
    const t =
        Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)));
    return distance(p, [a[0] + dx * t, a[1] + dy * t]);
  }
  function markFloor(p, h) {
    const key = pointKey(p);
    if (!insideFloor(p) || floors.has(key) || floors.size >= 2048) return;
    const floor = {x: p[0], y: p[1], h, note: '', ...(h % 4 === 2 ? {centered: true} : {})};
    if (!footprint(floor).every(inside)) return;
    floors.set(key, floor);
    stroke.changed = true;
  }
  function markWall(a, b) {
    const k = edgeKey(a, b);
    if (!inside(a) || !inside(b)) return;
    if (generated.delete(k)) stroke.changed = true;
    if (walls.has(k) || walls.size >= 4096) return;
    walls.set(k, [a, b]);
    stroke.changed = true;
  }
  function erase(p) {
    let best = null, limit = unit * .22;
    for (const [k, wall] of walls) {
      const d = wallDistance(p, wall);
      if (d < limit) {
        limit = d;
        best = k;
      }
    }
    if (best) {
      walls.delete(best);
      generated.delete(best);
      stroke.changed = true;
      return;
    }
    const floor = nearestFloor(p);
    if (floor) {
      floors.delete(pointKey(floor));
      stroke.changed = true;
    }
  }
  function roomCells(pointer) {
    const origin = stroke.last, [u, v] = basis(diagonalBrush);
    const bounded = pointer.map((n, k) => Math.max(0, Math.min((k ? rows : cols) * unit, n)));
    const width = indexAlong(bounded, origin, u), height = indexAlong(bounded, origin, v);
    const cells = [];
    for (let i = Math.min(0, width); i <= Math.max(0, width); i++) {
      for (let j = Math.min(0, height); j <= Math.max(0, height); j++) {
        const p = offset(origin, u, v, i, j);
        const corners = tileCorners(p, diagonalBrush);
        if (insideFloor(p) && corners.every(inside)) cells.push({p, corners});
      }
    }
    return cells;
  }

  function planRoom(pointer) {
    const cells = roomCells(pointer);
    const room = new Set(cells.map(({p}) => pointKey(p)));
    const additions = new Map(), removals = new Set();
    for (const {p, corners} of cells) {
      const f = floors.get(pointKey(p));
      if (f && f.h % 4 !== (diagonalBrush ? 2 : 0)) continue;
      for (let i = 0; i < 4; i++) {
        const a = corners[i], b = corners[(i + 1) % 4], key = edgeKey(a, b);
        const across = pointKey([a[0] + b[0] - p[0], a[1] + b[1] - p[1]]);
        if (room.has(across) || floors.has(across)) {
          if (generated.has(key)) removals.add(key);
        } else if (!walls.has(key)) {
          additions.set(key, [a, b]);
        }
      }
    }
    // At an angled doorway the two tiles need not share an entire edge.
    for (const {p, corners} of cells) {
      for (let h = 0; h < 16; h += 2) {
        const neighbor = shifted(p, h), f = floors.get(pointKey(neighbor));
        if (!f || f.h % 4 !== (diagonalBrush ? 0 : 2)) continue;
        for (const outline of [corners, footprint(f)]) {
          for (let n = 0; n < 4; n++) {
            const a = outline[n], b = outline[(n + 1) % 4];
            if (!intersects(p, neighbor, a, b)) continue;
            const key = edgeKey(a, b);
            additions.delete(key);
            if (generated.has(key)) removals.add(key);
          }
        }
      }
    }
    return {cells, additions, removals};
  }

  function commitRoom({cells, additions, removals}) {
    const newCells = cells.filter(({p}) => !floors.has(pointKey(p)));
    if (floors.size + newCells.length > 2048 ||
        walls.size - removals.size + additions.size > 4096) {
      notice('This room would exceed the map limit. Try a smaller area.');
      return;
    }
    for (const {p} of newCells) markFloor(p, diagonalBrush ? 2 : 0);
    for (const key of removals) {
      walls.delete(key);
      generated.delete(key);
    }
    for (const [key, edge] of additions) {
      walls.set(key, edge);
      generated.add(key);
    }
    if (removals.size || additions.size) stroke.changed = true;
  }

  function track(p) {
    if (tool === 'smart') {
      stroke.room = planRoom(p);
      return;
    }
    if (tool === 'marker') return;
    if (tool === 'erase') {
      const a = stroke.last, steps = Math.max(1, Math.ceil(distance(a, p) / (unit * .25)));
      for (let i = 1; i <= steps; i++) erase(a.map((n, k) => n + (p[k] - n) * i / steps));
      stroke.last = p;
      return;
    }
    for (let step = 0; step < cols + rows + 2; step++) {
      const a = stroke.last, dx = p[0] - a[0], dy = p[1] - a[1];
      const h = brushHeading(dx, dy);
      const b = shifted(a, h);
      if (distance(p, a) - distance(p, b) < unit * .025 ||
          !(tool === 'floor' ? insideFloor(b) : inside(b)))
        break;
      if (tool === 'floor')
        markFloor(b, h);
      else
        markWall(a, b);
      stroke.last = b;
      stroke.moved = true;
    }
  }
  function world(e) {
    const r = canvas.getBoundingClientRect();
    return [(e.clientX - r.left - ox) / scale * unit, (e.clientY - r.top - oy) / scale * unit];
  }
  function cancel() {
    if (stroke) {
      apply(stroke.before);
      stroke = null;
      render();
    }
    hover = null;
  }
  canvas.onpointerdown = e => {
    if (player || stroke || e.button !== 0) return;
    const p = world(e);
    if (!inside(p)) return;
    const start = tool === 'floor' || tool === 'smart' ? cell(p) :
        tool === 'wall'                                ? wallAnchor(p) :
                                                         p;
    stroke = {id: e.pointerId, before: save(), last: start, down: p, changed: false, moved: false};
    canvas.setPointerCapture(e.pointerId);
    if (tool === 'smart') stroke.room = planRoom(p);
    if (tool === 'floor') markFloor(start, diagonalBrush ? 2 : 0);
    if (tool === 'erase') erase(p);
    if (tool === 'marker') {
      const tile = nearestFloor(p);
      if (tile) {
        const f = floors.get(pointKey(tile)), note = $('markerText').value.trim();
        if (f.note !== note) {
          f.note = note;
          stroke.changed = true;
        }
      } else
        notice('Paint a floor square here first.');
    }
    hover = p;
    render();
  };
  canvas.onpointermove = e => {
    if (player || (stroke && stroke.id !== e.pointerId)) return;
    hover = world(e);
    if (stroke) track(hover);
    render();
  };
  canvas.onpointerup = e => {
    if (!stroke || stroke.id !== e.pointerId) return;
    const p = world(e);
    if (tool !== 'wall' || distance(p, stroke.down) > unit * .16) track(p);
    if (tool === 'smart') commitRoom(stroke.room);
    if (tool === 'wall' && !stroke.moved) markWall(...nearestEdge(stroke.down));
    if (stroke.changed) {
      remember(stroke.before);
      updateModel();
    }
    stroke = null;
    canvas.releasePointerCapture(e.pointerId);
    render();
  };
  canvas.onpointercancel = canvas.onlostpointercapture = e => {
    if (stroke?.id === e.pointerId) cancel();
  };
  canvas.onpointerleave = () => {
    if (!stroke) {
      hover = null;
      render();
    }
  };

  function intersects(a, b, c, d) {
    if ([0, 1].some(
            k => Math.max(a[k], b[k]) < Math.min(c[k], d[k]) ||
                Math.max(c[k], d[k]) < Math.min(a[k], b[k])))
      return false;
    return cross(a, b, c) * cross(a, b, d) <= 0 && cross(c, d, a) * cross(c, d, b) <= 0;
  }
  function blocked(a, b) {
    for (const [c, d] of walls.values())
      if (intersects(a, b, c, d)) return true;
    return false;
  }
  function destination(h) {
    const p = shifted(player, h), target = floors.get(pointKey(p)),
          source = floors.get(pointKey(player));
    if (h % 4 !== 2) return target ? p : null;
    if (target && (source.centered || target.centered)) return p;
    const old = shifted(player, h, vectors), legacy = floors.get(pointKey(old));
    return legacy && !legacy.centered && !source.centered ? old : null;
  }
  function exits() {
    return vectors.map((_, h) => h).filter(h => {
      const p = destination(h);
      return p && !blocked(player, p);
    });
  }
  function turn(sign) {
    heading = (heading + sign * 4 + 16) % 16;
    notice('');
    render();
  }
  function move(sign) {
    const wanted = (heading + (sign < 0 ? 8 : 0)) % 16;
    const ahead = destination(wanted) ?? shifted(player, wanted);
    if (blocked(player, ahead)) {
      notice('Wall.');
      return;
    }
    let next = wanted;
    if (!destination(wanted)) {
      // Follow a single shallow bend. A side exit at a square corner needs a deliberate turn.
      const exitMask = exits().reduce((mask, h) => mask | (1 << h), 0);
      next = core.painted_continuation(wanted, exitMask);
      if (next < 0) {
        notice('Passage blocked.');
        return;
      }
    }
    player = destination(next);
    heading = (Math.round(next / 2) * 2 + (sign < 0 ? 8 : 0)) % 16;
    notice(floors.get(pointKey(player)).note);
    render();
  }
  function mode(play) {
    cancel();
    player = null;
    if (play && floors.size) {
      const f = floors.values().next().value;
      player = [f.x, f.y];
      heading = exits().find(h => h % 4 === 0) ?? 4;
      notice(f.note);
    } else
      notice(play ? 'Paint a floor before starting playtest.' : '');
    render();
  }
  function toggle() {
    if (stroke) return;
    if (player) {
      heading = (heading + (heading % 4 === 0 ? 2 : 14)) % 16;
      notice('');
    } else
      diagonalBrush = !diagonalBrush;
    render();
  }
  $('fine').onclick = $('rotateFacing').onclick = toggle;
  document.querySelectorAll('[data-tool]').forEach(btn => btn.onclick = () => {
    cancel();
    tool = btn.dataset.tool;
    notice('');
    render();
  });
  $('turnLeft').onclick = () => turn(1);
  $('turnRight').onclick = () => turn(-1);
  $('paintBack').onclick = () => move(-1);
  $('paintForward').onclick = () => move(1);
  function key(e) {
    const k = e.key.toLowerCase();
    if ((e.ctrlKey || e.metaKey) && k === 'z') {
      e.preventDefault();
      if (e.shiftKey)
        history(future, past);
      else
        history(past, future);
      return;
    }
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (k === 'escape' && stroke) {
      e.preventDefault();
      cancel();
      return;
    }
    if (k === 'g' && !e.repeat) {
      e.preventDefault();
      toggle();
      return;
    }
    if (player) {
      const commands = {
        w: () => move(1),
        arrowup: () => move(1),
        s: () => move(-1),
        arrowdown: () => move(-1),
        a: () => turn(1),
        arrowleft: () => turn(1),
        d: () => turn(-1),
        arrowright: () => turn(-1)
      };
      if (commands[k]) {
        e.preventDefault();
        commands[k]();
      }
    }
  }
  function render() {
    if (canvas.hidden) return;
    $('paintTools').hidden = !!player;
    $('paintWalk').hidden = !player;
    $('brushes').querySelector('h2').textContent = player ? 'Explore' : 'Paint';
    $('undo').disabled = !!player || !past.length;
    $('redo').disabled = !!player || !future.length;
    $('edit').setAttribute('aria-pressed', String(!player));
    $('play').setAttribute('aria-pressed', String(!!player));
    $('fine').setAttribute('aria-pressed', String(diagonalBrush));
    $('snapLabel').textContent = player ?
        'Facing ' + ['E', 'NE', 'N', 'NW', 'W', 'SW', 'S', 'SE'][heading / 2] :
        diagonalBrush ? 'NE · SE · SW · NW' :
                        'N · E · S · W';
    document.querySelectorAll('[data-tool]')
        .forEach(b => b.setAttribute('aria-pressed', String(b.dataset.tool === tool)));
    $('noteField').hidden = tool !== 'marker';
    $('paintHint').textContent = player ?
        'W/S walks forward or back. A/D turns 90°. G rotates between cardinal and diagonal facing.' :
        hints[tool];
    $('state').textContent = floors.size + ' floor squares · ' + walls.size + ' walls';
    const w = canvas.clientWidth, h = canvas.clientHeight, dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    scale = Math.min((w - 12) / cols, (h - 12) / rows);
    if (scale <= 0) return;
    ox = (w - cols * scale) / 2;
    oy = (h - rows * scale) / 2;
    ctx.translate(ox, oy);
    ctx.scale(scale, scale);
    ctx.fillStyle = '#f5f3e7';
    ctx.fillRect(0, 0, cols, rows);
    function fillTile(points, color) {
      ctx.beginPath();
      ctx.moveTo(points[0][0] / unit, points[0][1] / unit);
      for (const [x, y] of points.slice(1)) ctx.lineTo(x / unit, y / unit);
      ctx.closePath();
      ctx.fillStyle = color;
      ctx.fill();
    }
    for (const f of floors.values()) fillTile(footprint(f), '#afccac');
    ctx.beginPath();
    for (let x = 0; x <= cols; x++) {
      ctx.moveTo(x, 0);
      ctx.lineTo(x, rows);
    }
    for (let y = 0; y <= rows; y++) {
      ctx.moveTo(0, y);
      ctx.lineTo(cols, y);
    }
    ctx.lineWidth = .7 / scale;
    ctx.strokeStyle = '#adb6a5';
    ctx.stroke();
    function line(a, b, color, width) {
      ctx.beginPath();
      ctx.moveTo(a[0] / unit, a[1] / unit);
      ctx.lineTo(b[0] / unit, b[1] / unit);
      ctx.lineWidth = width / scale;
      ctx.strokeStyle = color;
      ctx.lineCap = 'round';
      ctx.stroke();
    }
    if (stroke?.room) {
      for (const {corners} of stroke.room.cells) fillTile(corners, '#51866370');
      for (const [a, b] of stroke.room.additions.values()) line(a, b, '#386d53', 2);
    }
    for (const [key, [a, b]] of walls) {
      if (!stroke?.room?.removals.has(key)) line(a, b, '#31483d', 3.5);
    }
    for (const f of floors.values())
      if (f.note) {
        ctx.beginPath();
        ctx.arc(f.x / unit, f.y / unit, .17, 0, Math.PI * 2);
        ctx.fillStyle = '#9b631b';
        ctx.fill();
      }
    if (hover && !player && !stroke && inside(hover)) {
      if (tool === 'wall')
        line(...nearestEdge(hover), '#af7443', 3);
      else {
        const placing = tool === 'floor' || tool === 'smart';
        const center = placing ? cell(hover) : nearestFloor(hover) || cell(hover);
        const corners = tileCorners(center, diagonalBrush);
        if (!placing || corners.every(inside)) fillTile(corners, '#42786845');
      }
    }
    if (player) {
      ctx.save();
      ctx.translate(player[0] / unit, player[1] / unit);
      ctx.rotate(-heading * Math.PI / 8);
      ctx.beginPath();
      ctx.moveTo(.39, 0);
      ctx.lineTo(-.25, -.25);
      ctx.lineTo(-.25, .25);
      ctx.closePath();
      ctx.fillStyle = '#9a4828';
      ctx.fill();
      ctx.restore();
    }
  }
  new ResizeObserver(render).observe(canvas);
  return {
    save,
    load,
    cancel,
    mode,
    key,
    undo: () => history(past, future),
    redo: () => history(future, past)
  };
}
