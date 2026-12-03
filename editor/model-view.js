// Plan coordinates are X/Z. The mesh uses Y for height and one unit per grid square.
function paintedMesh(floors, walls, footprint, unit) {
  const faces = [];
  for (const floor of floors.values()) {
    const points = footprint(floor).map(([x, z]) => [x / unit, 0, z / unit]);
    faces.push({group: 'Floors', points});
  }
  const caps=new Map();
  for (const [[ax, az], [bx, bz]] of walls.values()) {
    const dx = bx - ax, dz = bz - az, length = Math.hypot(dx, dz);
    const nx = -dz / length * .045, nz = dx / length * .045;
    const base = [
      [ax / unit + nx, 0, az / unit + nz], [bx / unit + nx, 0, bz / unit + nz],
      [bx / unit - nx, 0, bz / unit - nz], [ax / unit - nx, 0, az / unit - nz]
    ];
    const top = base.map(([x, , z]) => [x, 1.5, z]);
    faces.push({group: 'Walls', points: top}, {group: 'Walls', points: [...base].reverse()});
    for (let i = 0; i < 4; i++) {
      const j = (i + 1) % 4;
      const face={group:'Walls',points:[base[i],base[j],top[j],top[i]]};
      if(i%2===0){faces.push(face);continue;}
      // Two collinear segments share an internal cap; omit both copies.
      const cap=[base[i].join(','),base[j].join(',')].sort().join('/');
      if(caps.has(cap))caps.delete(cap);else caps.set(cap,face);
    }
  }
  return faces.concat([...caps.values()]);
}

function createModelView(build) {
  const el = id => document.getElementById(id);
  const panel = el('modelView'), canvas = el('meshCanvas'), ctx = canvas.getContext('2d');
  let faces = [], dirty = true;
  function draw() {
    if (!panel.open || panel.hidden) return;
    if (dirty) {
      faces = build();
      dirty = false;
    }
    const w = canvas.clientWidth, h = canvas.clientHeight, dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    el('exportObj').disabled = !faces.length;
    if (!faces.length) {
      ctx.fillStyle = '#485c50';
      ctx.font = '14px system-ui';
      ctx.textAlign = 'center';
      ctx.fillText('Paint a floor or wall to see it here.', w / 2, h / 2);
      return;
    }
    const yaw = Number(el('modelAngle').value) * Math.PI / 180;
    const cos = Math.cos(yaw), sin = Math.sin(yaw);
    let left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity;
    const projected = faces.map(({group, points}) => {
      let depth = 0;
      const shape = points.map(([x, y, z]) => {
        const front = x * sin + z * cos;
        depth += front;
        const px = x * cos - z * sin, py = front * .5 - y * Math.sqrt(.75);
        left = Math.min(left, px);
        right = Math.max(right, px);
        top = Math.min(top, py);
        bottom = Math.max(bottom, py);
        return [px, py];
      });
      const horizontal = points.every(p => p[1] === points[0][1]);
      const floor = group === 'Floors';
      const color = floor ? '#b6c8a9' :
          horizontal      ? '#d2ceae' :
          Math.abs(points[0][0] - points[1][0]) > Math.abs(points[0][2] - points[1][2]) ?
                       '#758777' :
                       '#96a38a';
      return {shape, depth, layer: floor ? 0 : horizontal ? (points[0][1] > 0 ? 3 : 1) : 2, color};
    });
    projected.sort((a, b) => a.layer - b.layer || a.depth - b.depth);
    const scale =
        Math.min((w - 36) / Math.max(.1, right - left), (h - 32) / Math.max(.1, bottom - top));
    ctx.translate((w - (left + right) * scale) / 2, (h - (top + bottom) * scale) / 2);
    ctx.scale(scale, scale);
    ctx.lineWidth = .7 / scale;
    ctx.lineJoin = 'round';
    for (const {shape, color} of projected) {
      ctx.beginPath();
      ctx.moveTo(...shape[0]);
      for (const pt of shape.slice(1)) ctx.lineTo(...pt);
      ctx.closePath();
      ctx.fillStyle = color;
      ctx.fill();
      ctx.strokeStyle = '#657969';
      ctx.stroke();
    }
  }
  el('exportObj').onclick = () => {
    const geometry = build(), lines = ['# BDRPG painted map, Y up, grid units'];
    let index = 1, group = '';
    const vertexIds = new Map();
    for (const face of geometry) {
      if (group !== face.group) {
        group = face.group;
        vertexIds.clear();
        lines.push('o ' + group);
      }
      const indices = face.points.map(pt => {
        const vertex = pt.map(v => Number(v.toFixed(6))).join(' ');
        if (!vertexIds.has(vertex)) {
          vertexIds.set(vertex, index++);
          lines.push('v ' + vertex);
        }
        return vertexIds.get(vertex);
      });
      lines.push('f ' + indices.join(' '));
    }
    const url = URL.createObjectURL(new Blob([lines.join('\n') + '\n'], {type: 'text/plain'}));
    const a = document.createElement('a');
    a.href = url;
    a.download = 'painted-dungeon.obj';
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  };
  panel.ontoggle = draw;
  el('modelAngle').oninput = draw;
  new ResizeObserver(draw).observe(canvas);
  return () => {
    dirty = true;
    draw();
  };
}
