//! Pitch rotates the camera's forward and up axes. Each screen row has a
//! constant vertical ray component, but its plan rays differ from other rows.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Pitch {
    sin: f64,
    cos: f64,
}

impl Pitch {
    pub(super) fn new(angle: f64) -> Option<Self> {
        (angle != 0.).then(|| {
            let (sin, cos) = angle.sin_cos();
            Self { sin, cos }
        })
    }

    fn guides(self, frame: &Frame, [dx, dy, dz]: [f64; 3], x_face: bool, scale: f64) -> GuideBands {
        let (normal, horizontal, vertical) = if x_face {
            (dx, frame.cos, -frame.sin * self.sin)
        } else {
            (dz, frame.sin, frame.cos * self.sin)
        };
        let [tx, ty] = frame.texels_per_pixel;
        // Both image axes vary depth on a pitched wall. Bound the height
        // change across the physical pixel, fading at vanishing directions.
        let change = horizontal.abs() * tx + vertical.abs() * ty;
        let remaining = normal.abs() - change / (2. * frame.focal);
        if remaining <= 0. {
            return GuideBands::new(0.);
        }
        let change_y =
            (dy * horizontal).abs() * tx + (self.cos * normal - dy * vertical).abs() * ty;
        GuideBands::new(remaining / (scale * change_y))
    }
}

impl Frame {
    pub(super) fn project_pitched(
        &mut self,
        block: Block,
        material: Material,
        profile: Option<Profile>,
        pitch: Pitch,
    ) {
        let [width, height] = self.image.size;
        let [x, y, z] = self.eye;
        let [x0, low, z0] = [block.min[0] - x, block.min[1] - y, block.min[2] - z];
        let [x1, high, z1] = [block.max[0] - x, block.max[1] - y, block.max[2] - z];
        let (cx, cy, cz) = ((x0 + x1) * 0.5, (low + high) * 0.5, (z0 + z1) * 0.5);
        let (rx, ry, rz) = ((x1 - x0) * 0.5, (high - low) * 0.5, (z1 - z0) * 0.5);
        let forward = self.sin * cx - self.cos * cz;
        let reach = self.sin.abs() * rx + self.cos.abs() * rz;
        let depth = pitch.cos * forward + pitch.sin * cy;
        let extent = pitch.cos * reach + pitch.sin.abs() * ry;
        let near = (depth - extent).max(0.);
        let far = (depth + extent).min(self.far);
        if near > far || far <= 0. {
            return;
        }
        let side = self.cos * cx + self.sin * cz;
        let radius = self.cos.abs() * rx + self.sin.abs() * rz;
        let left = side - radius;
        let right = side + radius;
        if span(left, right, near, far, width, self.focal).is_empty() {
            return;
        }
        let down = pitch.sin * forward - pitch.cos * cy;
        let half = pitch.sin.abs() * reach + pitch.cos * ry;
        let rows = span(down - half, down + half, near, far, height, self.focal);
        let (color, wall) = match material {
            Material::Wall(color) => (color, true),
            Material::Other(color) => (color, false),
        };
        let side_color = color.lerp_to_gamma(VOID, 0.2);
        let cut = match profile {
            Some(Profile::Wall { foot, crest }) => Some(WallCut::new(foot, crest, self.eye)),
            _ => None,
        };
        let incline = match profile {
            Some(Profile::Surface(plane, checker)) => {
                Some((plane, checker, plane.height_at(self.eye[plane.axis]) - y))
            }
            _ => None,
        };
        for row in rows {
            let s = (height as f64 * 0.5 - row as f64 - 0.5) / self.focal;
            let f = pitch.cos - s * pitch.sin;
            let dy = pitch.sin + s * pitch.cos;
            let (ny, fy) = slab(low, high, dy);
            if low == high && !matches!(profile, Some(Profile::Facet(_))) {
                // Every pixel hitting the same flat floor or tread in this row has
                // the same depth. Clip its true horizontal span and shade it once.
                if ny <= 0. || ny >= self.far {
                    continue;
                }
                let x = self.sin * f * ny;
                let z = -self.cos * f * ny;
                let (lx, rx) = slab(x0 - x, x1 - x, self.cos);
                let (lz, rz) = slab(z0 - z, z1 - z, self.sin);
                let cols = span(lx.max(lz), rx.min(rz), ny, ny, width, self.focal);
                let base = if dy < 0. {
                    color
                } else {
                    color.lerp_to_gamma(VOID, 0.55)
                };
                let fog = ny / self.far;
                let shade = base.lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
                for col in cols {
                    let i = row * width + col;
                    if self.depth[i] > ny {
                        self.depth[i] = ny;
                        self.image.pixels[i] = shade;
                    }
                }
                continue;
            }
            let (nf, ff) = slab(forward - reach, forward + reach, f);
            let start = ny.max(nf).max(0.);
            let end = fy.min(ff).min(self.far);
            if end < start || end <= 0. {
                continue;
            }
            for col in span(left, right, start, end, width, self.focal) {
                let i = row * width + col;
                if self.depth[i] <= start {
                    continue;
                }
                let [sx, sz] = self.rays[col];
                let dx = self.sin * f + sx;
                let dz = -self.cos * f + sz;
                let (nx, fx) = slab(x0, x1, dx);
                let (nz, fz) = slab(z0, z1, dz);
                let entry = nx.max(nz).max(ny);
                let exit = fx.min(fz).min(fy);
                if entry > exit || exit <= 0. || entry >= self.depth[i] {
                    continue;
                }
                let mut distance = entry;
                let mut face = if nx.max(nz) >= ny {
                    Face::Vertical
                } else if dy > 0. {
                    Face::Bottom
                } else {
                    Face::Top
                };
                let mut base = color;
                if let Some(Profile::Facet(facet)) = profile {
                    let Some(hit) = facet.hit(self.eye, [dx, dy, dz]) else {
                        continue;
                    };
                    (distance, face) = hit;
                } else if let Some(cut) = cut {
                    let along = if cut.axis == 0 { dx } else { dz };
                    match cut.hit(nx.max(nz).max(0.), fx.min(fz), dy, along) {
                        Some(hit) => (distance, face) = hit,
                        None => continue,
                    }
                } else if let Some((plane, checker, offset)) = incline {
                    let along = if plane.axis == 0 { dx } else { dz };
                    let relative = dy - along * plane.grade;
                    if relative == 0. {
                        continue;
                    }
                    distance = offset / relative;
                    if !(entry..=exit).contains(&distance) {
                        continue;
                    }
                    face = if relative < 0. {
                        Face::Top
                    } else {
                        Face::Bottom
                    };
                    base = checker.at(self.eye[plane.axis] + along * distance);
                }
                if distance <= 0. || distance >= self.depth[i] {
                    continue;
                }
                let shade = match face {
                    Face::Top => base,
                    Face::Bottom => base.lerp_to_gamma(VOID, 0.55),
                    Face::Vertical => {
                        let x_face = nx > nz;
                        let color = if x_face { side_color } else { color };
                        let level = (y + dy * distance) / self.elevation_increment;
                        let scale = distance / (self.focal * self.elevation_increment);
                        if wall {
                            pitch
                                .guides(self, [dx, dy, dz], x_face, scale)
                                .shade(color, level)
                        } else {
                            courses(color, level, scale)
                        }
                    }
                };
                self.depth[i] = distance;
                let fog = distance / self.far;
                self.image.pixels[i] = shade.lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
            }
        }
    }
}
