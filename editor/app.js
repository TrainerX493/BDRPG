(async () => {
  const $ = id => document.getElementById(id);
  const bytes = Uint8Array.from(atob(encodedCore), ch => ch.charCodeAt(0));
  const {instance} = await WebAssembly.instantiate(bytes);
  const core = instance.exports;
  const unit = 1024;
  const end =
      p => [p.x + core.vector(p.heading, 0) * p.length, p.y + core.vector(p.heading, 1) * p.length];
  function piece(name, start, heading, length, width, level = 0) {
    return {name, x: start[0], y: start[1], heading, length, width, level, walls: 0, text: ''};
  }
  const hall = piece('Entry hall', [0, 0], 0, 4, 3);
  const gallery = piece('East gallery', end(hall), 0, 3, 1);
  const walk = piece('Lantern walk', end(gallery), 2, 5, 1, 1);
  const lodge = piece('Lookout', end(walk), 0, 3, 2, 1);
  lodge.text = 'The lanterns mark the way home.';
  let pieces = [hall, gallery, walk, lodge];
  let selected = 2, playing = false, paths = [];
  const undoStack = [], redoStack = [];
  function snapshot() {
    return {pieces: structuredClone(pieces), selected};
  }
  function remember(before) {
    undoStack.push(before);
    if (undoStack.length > 50) undoStack.shift();
    redoStack.length = 0;
  }
  function restore(from, to) {
    if (playing || !from.length) return;
    to.push(snapshot());
    ({pieces, selected} = from.pop());
    compile();
    refresh();
    notice('Map updated.');
  }
  $('undo').onclick = () => painting() ? painter.undo() : restore(undoStack, redoStack);
  $('redo').onclick = () => painting() ? painter.redo() : restore(redoStack, undoStack);
  const notice = message => {
    $('notice').textContent = message;
  };
  const painting=()=>$('mapType').value==='paint';
  const painter=createPainter(core,notice);
  function showMap(kind){
    painter.cancel();
    $('mapType').value=kind;
    const paint=painting();
    $('mapTitle').textContent=paint?'Dungeon painter':'Lantern Galleries';
    for(const id of ['plan','inspector','pieceLegend'])$(id).hidden=paint;
    for(const id of ['paintCanvas','brushes','paintHint','modelView'])$(id).hidden=!paint;
    if(!paint)$('snapLabel').textContent='45° SNAP';
    setMode(false);
  }
  $('mapType').onchange=e=>showMap(e.target.value);
  function validate(map) {
    if (map.version !== 1 || !Array.isArray(map.pieces) || !map.pieces.length ||
        map.pieces.length > 128)
      throw Error('Expected a version 1 passage map with 1–128 pieces.');
    const within = (n, low, high) => Number.isInteger(n) && n >= low && n <= high;
    for (const p of map.pieces) {
      if (!p || typeof p.name !== 'string' || !p.name.trim() || p.name.length > 80 ||
          typeof p.text !== 'string' || p.text.length > 2000 || !within(p.x, -1e6, 1e6) ||
          !within(p.y, -1e6, 1e6) || !within(p.level, -16, 16) || !within(p.heading, 0, 15) ||
          !within(p.length, 1, 24) || !within(p.width, 1, 6) || !within(p.walls, 0, 3))
        throw Error('A piece has invalid coordinates, dimensions or properties.');
    }
  }
  function compile() {
    core.clear();
    for (const p of pieces)
      if (!core.add(p.x, p.y, p.heading, p.length, p.level, p.walls))
        throw Error('Invalid passage.');
    faces = layout();
  }
  function status(i, side) {
    const other = core.connection(i, side);
    if (other < 0) return ['Free end', 'Wall', 'Height gap', 'Ambiguous'][~other];
    return pieces[i].level === pieces[other].level ? 'Level join' : 'Steps';
  }
  function options(select, values) {
    select.replaceChildren(...values.map(([label, value]) => new Option(label, value)));
  }
  for (const [id, max] of [['length', 24], ['width', 6]])
    options($(id), Array.from({length: max}, (_, i) => [i + 1, i + 1]));
  options($('level'), Array.from({length: 33}, (_, i) => [String(i - 16), i - 16]));
  const angles=Array.from({length:8},(_,i)=>[i*45+'°',i*2]);
  function refresh() {
    const index = playing ? core.position(0) : selected;
    const p = pieces[index];
    options($('piece'), pieces.map((s, i) => [s.name, i]));
    $('piece').value = index;
    $('piece').disabled = playing;
    $('undo').disabled = playing || !undoStack.length;
    $('redo').disabled = playing || !redoStack.length;
    $('length').value = p.length;
    $('width').value = p.width;
    $('level').value = p.level;
    options($('angle'),angles);
    if(p.heading%2){
      const legacy=new Option(p.heading*22.5+'° (imported)',p.heading);
      legacy.disabled=true;$('angle').add(legacy);
    }
    $('angle').value = p.heading;
    $('boundary').value = p.walls & 2;
    $('entry').textContent = status(index, 0);
    $('exit').textContent = status(index, 1);
    $('properties').hidden = playing;
    $('walking').hidden = !playing;
    $('read').hidden = !playing || !p.text || core.position(1) !== p.length - 1;
    $('edit').setAttribute('aria-pressed', String(!playing));
    $('play').setAttribute('aria-pressed', String(playing));
    $('state').textContent = playing ? p.name + ' · level ' + p.level : pieces.length + ' pieces';
    draw();
  }
  const plus = (a, b, amount = 1) => [a[0] + b[0] * amount, a[1] + b[1] * amount];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
  const cross = (a, b) => a[0] * b[1] - a[1] * b[0];
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const delta = (a, b) => [a[0] - b[0], a[1] - b[1]];

  function face(p, side) {
    const point = side ? end(p) : [p.x, p.y];
    const angle = -p.heading * Math.PI / 8;
    const sign = side ? 1 : -1;
    const dir = [sign * Math.cos(angle), sign * Math.sin(angle)];
    const normal = [-dir[1], dir[0]];
    const corners = [1, -1].map(k => plus(point.map(n => n / unit), normal, k * p.width / 2));
    if (p.heading % 4 === 0) {
      for (const pt of corners) {
        for (let axis = 0; axis < 2; axis++) pt[axis] = Math.round(pt[axis] + 1e-9);
      }
    }
    return {dir, normal, corners, center: mid(...corners), mouth: corners};
  }

  function shareOpening(a, b, p, q) {
    let seam;
    const turn = cross(a.dir, b.dir);
    const half = Math.min(p.width, q.width) / 2;
    // Keep a cardinal face on its tile boundary and fit the angled throat to that face.
    if ((p.heading % 4 === 0) !== (q.heading % 4 === 0)) {
      const fixed = p.heading % 4 === 0 ? a : b;
      const moving = fixed === a ? b : a;
      const width = fixed === a ? p.width : q.width;
      const offset = dot(delta(moving.center, fixed.center), fixed.normal);
      const center = plus(
          fixed.center, fixed.normal,
          Math.max(half - width / 2, Math.min(width / 2 - half, offset)));
      seam = [1, -1].map(k => plus(center, fixed.normal, k * half));
      if (fixed === b) seam.reverse();
    } else if (Math.abs(turn) < 1e-6) {
      const rangeA = a.corners.map(c => dot(c, a.normal));
      const rangeB = b.corners.map(c => dot(c, a.normal));
      const center = dot(a.center, a.normal);
      seam = [Math.min(rangeA[0], rangeB[1]), Math.max(rangeA[1], rangeB[0])].map(
          n => plus(a.center, a.normal, n - center));
    } else {
      seam = [1, -1].map(k => {
        const u = plus(a.center, a.normal, k * half), v = plus(b.center, b.normal, -k * half);
        const run = cross(delta(v, u), b.dir) / turn;
        // Limit the miter on tight turns so it stays inside the adjacent pieces.
        const limit = Math.min(p.length, q.length) * .4;
        return plus(u, a.dir, Math.max(-limit, Math.min(limit, run)));
      });
    }
    for (const [f, width, ends] of [[a, p.width, seam], [b, q.width, [...seam].reverse()]]) {
      f.mouth = ends;
      if (width === half * 2)
        f.corners = ends;
      else if (Math.abs(turn) > 1e-6 && (p.heading % 4 === 0) === (q.heading % 4 === 0))
        f.corners = ends.map((pt, j) => plus(pt, f.normal, (j ? -1 : 1) * (width / 2 - half)));
    }
  }

  function layout() {
    const faces = pieces.map(p => [face(p, 0), face(p, 1)]);
    for (const [i, p] of pieces.entries()) {
      for (const side of [0, 1]) {
        const j = core.connection(i, side);
        if (j <= i) continue;
        const entry = core.connection(j, 0) === i ? 0 : 1;
        shareOpening(faces[i][side], faces[j][entry], p, pieces[j]);
      }
    }
    // A wider room can slide its opening along the wall to preserve the corridor heading.
    for (const [i, p] of pieces.entries()) {
      if (p.heading % 4 === 0) continue;
      for (const side of [0, 1]) {
        const j = core.connection(i, side);
        if (j < 0 || pieces[j].heading % 4 !== 0 || pieces[j].width <= p.width) continue;
        const wall = faces[j][core.connection(j, 0) === i ? 0 : 1];
        const here = faces[i][side], from = mid(...faces[i][1 - side].mouth);
        const incidence = dot(here.dir, wall.dir);
        if (incidence >= -1e-6) continue;
        const along = dot(delta(wall.center, from), wall.dir) / incidence;
        const target = plus(from, here.dir, along);
        const travel = (pieces[j].width - p.width) / 2;
        const offset =
            Math.max(-travel, Math.min(travel, dot(delta(target, wall.center), wall.normal)));
        const center = plus(wall.center, wall.normal, offset);
        wall.mouth = [1, -1].map(k => plus(center, wall.normal, k * p.width / 2));
        here.corners = here.mouth = [...wall.mouth].reverse();
      }
    }
    return faces;
  }

  let faces = [];
  const canvas = $('plan'), ctx = canvas.getContext('2d');
  function draw() {
    const w = canvas.clientWidth, h = canvas.clientHeight, dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const corners = faces.flat(1).flatMap(f => f.corners);
    if (!corners.length) return;
    const xs = corners.map(c => c[0]), ys = corners.map(c => c[1]);
    const left = Math.min(...xs) - 1, right = Math.max(...xs) + 1;
    const top = Math.min(...ys) - 1.5, bottom = Math.max(...ys) + 1.5;
    const scale = Math.min(w / (right - left), h / (bottom - top));
    const ox = (w - (left + right) * scale) / 2, oy = (h - (top + bottom) * scale) / 2;
    const screen = pt => [ox + pt[0] * scale, oy + pt[1] * scale];
    function line(a, b, color, width = 1) {
      ctx.beginPath();
      ctx.moveTo(...screen(a));
      ctx.lineTo(...screen(b));
      ctx.strokeStyle = color;
      ctx.lineWidth = width;
      ctx.stroke();
    }
    const grid = Math.max(1, Math.ceil(7 / scale));
    for (let x = Math.ceil(-ox / scale / grid) * grid; x <= (w - ox) / scale; x += grid)
      line([x, -oy / scale], [x, (h - oy) / scale], '#cdd2c2');
    for (let y = Math.ceil(-oy / scale / grid) * grid; y <= (h - oy) / scale; y += grid)
      line([-ox / scale, y], [(w - ox) / scale, y], '#cdd2c2');
    ctx.font = '12px monospace';
    ctx.textAlign = 'left';
    ctx.fillStyle = '#556b5c';
    ctx.fillText('↑ N', 16, 24);
    const active = playing ? core.position(0) : selected;
    paths = faces.map(([a, b], i) => {
      const shape = new Path2D();
      const points = [...a.corners, ...b.corners].map(screen);
      shape.moveTo(...points[0]);
      for (const pt of points.slice(1)) shape.lineTo(...pt);
      shape.closePath();
      ctx.fillStyle = i === active ? '#c8dac8' : '#f7f5e6';
      ctx.fill(shape);
      ctx.save();
      ctx.clip(shape);
      const p = pieces[i];
      if (p.heading % 4 === 0) {
        const minX = Math.min(...[...a.corners, ...b.corners].map(pt => pt[0]));
        const maxX = Math.max(...[...a.corners, ...b.corners].map(pt => pt[0]));
        const minY = Math.min(...[...a.corners, ...b.corners].map(pt => pt[1]));
        const maxY = Math.max(...[...a.corners, ...b.corners].map(pt => pt[1]));
        for (let x = Math.ceil(minX); x <= maxX; x++) line([x, minY], [x, maxY], '#d2d5c5');
        for (let y = Math.ceil(minY); y <= maxY; y++) line([minX, y], [maxX, y], '#d2d5c5');
      } else {
        for (let k = 1; k < p.length; k++) {
          const t = k / p.length;
          line(
              plus(a.corners[0], delta(b.corners[1], a.corners[0]), t),
              plus(a.corners[1], delta(b.corners[0], a.corners[1]), t), '#d2d5c5');
        }
      }
      ctx.restore();
      return shape;
    });
    for (const [i, [a, b]] of faces.entries()) {
      line(a.corners[0], b.corners[1], '#334d43', 2);
      line(a.corners[1], b.corners[0], '#334d43', 2);
      for (const [side, f] of [a, b].entries()) {
        const other = core.connection(i, side);
        if (other < 0) {
          line(...f.corners, other === -1 ? '#69766a' : '#b15b3f', other === -1 ? 1.5 : 4);
          continue;
        }
        for (let j = 0; j < 2; j++) line(f.corners[j], f.mouth[j], '#334d43', 2);
        if (other < i) continue;
        const c = mid(...f.mouth);
        if (pieces[other].level !== pieces[i].level) {
          for (const d of [-.08, 0, .08]) {
            const span = delta(f.mouth[0], c);
            const center = plus(c, f.dir, d);
            line(plus(center, span, .82), plus(center, span, -.82), '#9e7636', 2);
          }
        } else {
          ctx.beginPath();
          ctx.arc(...screen(c), 3, 0, 2 * Math.PI);
          ctx.fillStyle = '#528572';
          ctx.fill();
        }
      }
      if (scale >= 17) {
        const [x, y] = screen(mid(...[a, b].map(f => mid(...f.corners))));
        ctx.font = '12px system-ui';
        ctx.textAlign = 'center';
        ctx.fillStyle = '#253e32';
        ctx.fillText(
            pieces[i].name, x, y + pieces[i].width * scale / 2 + 22,
            Math.max(scale * pieces[i].length, 32));
      }
    }
    if (playing) {
      const [a, b] = faces[active].map(f => mid(...f.mouth));
      const pos = plus(a, delta(b, a), (core.position(1) + .5) / pieces[active].length);
      ctx.save();
      ctx.translate(...screen(pos));
      ctx.rotate(Math.atan2(b[1] - a[1], b[0] - a[0]));
      if (core.position(2) < 0) ctx.rotate(Math.PI);
      const r = Math.max(5, Math.min(11, scale * .35));
      ctx.beginPath();
      ctx.moveTo(r, 0);
      ctx.lineTo(-r, r * .7);
      ctx.lineTo(-r, -r * .7);
      ctx.closePath();
      ctx.fillStyle = '#bd6738';
      ctx.fill();
      ctx.strokeStyle = '#fff';
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.restore();
    }
  }
  canvas.onclick = e => {
    if (playing) return;
    const rect = canvas.getBoundingClientRect();
    ctx.save();
    ctx.resetTransform();
    const hit = paths.findLastIndex(
        p => ctx.isPointInPath(p, (e.clientX - rect.left), (e.clientY - rect.top)));
    ctx.restore();
    if (hit >= 0) {
      selected = hit;
      refresh();
    }
  };
  $('piece').onchange = e => {
    selected = Number(e.target.value);
    refresh();
  };
  function change(property, value) {
    const p = pieces[selected], before = snapshot(), oldEnd = end(p);
    if (p[property] === value) return;
    p[property] = value;
    const shift = delta(end(p), oldEnd);
    if (shift[0] || shift[1]) {
      const moved = new Set([selected]);
      let previous = selected, next = core.connection(selected, 1);
      while (next >= 0) {
        if (moved.has(next)) {
          pieces = before.pieces;
          refresh();
          return notice('This edit would break a closed loop.');
        }
        moved.add(next);
        const q = pieces[next];
        q.x += shift[0];
        q.y += shift[1];
        if (Math.max(Math.abs(q.x), Math.abs(q.y)) > 1e6) {
          pieces = before.pieces;
          refresh();
          return notice('Map limit reached.');
        }
        const entry = core.connection(next, 0) === previous ? 0 : 1;
        previous = next;
        next = core.connection(next, 1 - entry);
      }
    }
    remember(before);
    compile();
    refresh();
    notice('Map updated.');
  }
  for (const id of ['length', 'width']) $(id).onchange = e => change(id, Number(e.target.value));
  $('level').onchange = e => change('level', Number(e.target.value));
  $('angle').onchange = e => change('heading', Number(e.target.value));
  $('boundary').onchange = e =>
      change('walls', (pieces[selected].walls & 1) | Number(e.target.value));
  $('append').onclick = () => {
    const p = pieces[selected];
    if (status(selected, 1) !== 'Free end')
      return notice('Select a piece with a free exit to extend it.');
    const start = end(p);
    if (pieces.length === 128 || start.some(v => Math.abs(v) > 1e6))
      return notice('Map limit reached.');
    remember(snapshot());
    pieces.push(piece('Passage ' + (pieces.length + 1), start, (Math.round(p.heading/2)*2)%16, 3, 1, p.level));
    selected = pieces.length - 1;
    compile();
    refresh();
    notice('Passage added.');
  };
  function setMode(mode) {
    if(painting()){playing=false;painter.mode(mode);return;}
    playing = mode;
    compile();
    refresh();
    notice(
        mode ? 'Walk to the lookout to read its inscription.' :
               'Select a piece to edit its joins.');
  }
  $('edit').onclick = () => setMode(false);
  $('play').onclick = () => setMode(true);
  function move(input) {
    const old = core.position(0), side = core.position(2) * input > 0 ? 1 : 0;
    const moved = core.walk(input);
    refresh();
    notice(
        moved ? (pieces[core.position(0)].level !== pieces[old].level ? 'Crossed the steps.' : '') :
                status(old, side) + '.');
  }
  $('forward').onclick = () => move(1);
  $('back').onclick = () => move(-1);
  $('read').onclick = () => notice(pieces[core.position(0)].text);
  document.addEventListener('keydown', e => {
    if (painting()){
      if(['INPUT','TEXTAREA','SELECT'].includes(e.target.tagName))return;
      painter.key(e);return;
    }
    if (!playing && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
      e.preventDefault();
      if (e.shiftKey)
        restore(redoStack, undoStack);
      else
        restore(undoStack, redoStack);
      return;
    }
    if (!playing || e.altKey || e.ctrlKey || e.metaKey) return;
    const input = {ArrowUp: 1, w: 1, ArrowDown: -1, s: -1}[e.key];
    if (input) {
      e.preventDefault();
      move(input);
    }
  });
  $('save').onclick = () => {
    const url = URL.createObjectURL(
        new Blob([JSON.stringify(painting()?painter.save():{version: 1, pieces}, null, 2)], {type: 'application/json'}));
    const a = document.createElement('a');
    a.href = url;
    a.download = painting()?'painted-dungeon.json':'lantern-galleries.json';
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  };
  let latestImport = 0;
  $('file').onchange = async e => {
    const file = e.target.files[0];
    if (!file) return;
    const request = ++latestImport;
    e.target.value = '';
    try {
      if (file.size > 1024 * 1024) throw Error('Map file is too large.');
      const contents = await file.text();
      if (request !== latestImport) return;
      const map = JSON.parse(contents);
      if(map.version===2||map.version===3){
        painter.load(map);showMap('paint');notice('Painted map imported.');return;
      }
      validate(map);
      remember(snapshot());
      pieces = map.pieces;
      selected = 0;
      showMap('passages');
      notice('Map imported.');
    } catch (err) {
      if (request === latestImport) notice('Import failed. ' + err.message);
    }
  };
  new ResizeObserver(draw).observe(canvas);
  compile();
  refresh();
  showMap('paint');
})().catch(err => {
  document.getElementById('notice').textContent = 'Could not open the workshop. ' + err.message;
});
