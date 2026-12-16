# r1c117_guides.rs

R1c input. SHA-256: `093977a736d846743e56f2b3f4bab6e83124d6d96c25bb5eb2141f363178e039`. Read the [replay instructions](README.md).

```rust
// Append to desktop/src/preview/scene.rs in disposable R1c export.
#[test]
fn r1c117_guides() {
    let face = Color32::from_rgb(220, 190, 166);
    for pitch in [0.250, 0.251, 0.300] {
        for direction in [-1., 1.] {
            for degrees in [0f64, 42., 77.] {
                let angle = direction * degrees.to_radians();
                let near = WallGuides::new(pitch, 480., 1.5, [1., 1.], angle.cos(), angle.sin());
                let far = WallGuides::new(pitch, 480., 2000., [1., 1.], angle.cos(), angle.sin());
                for i in -20..=20 {
                    let y = f64::from(i) * pitch;
                    let c = near.shade(face, y, y - 0.9);
                    assert!(c.r() < face.r());
                    assert_eq!(c.r() < 143, i % 10 == 0);
                    assert_eq!(near.shade(face, y + 0.5 * pitch, y - 0.9), face);
                    assert_eq!(far.shade(face, y, y - 0.9), face);
                }
            }
            let grazing = WallGuides::new(pitch, 480., 1., [1., 1.], 0.0001, direction);
            assert_eq!(grazing.shade(face, 0., 0.), face);
        }
    }
}
```
