# r1c117_tick.rs

R1c input. SHA-256: `dd460c0d12aa2ea48730008c8f768a689d7c7d9c0931c3bd15b5e96516033794`. Read the [replay instructions](README.md).

```rust
// Append to desktop/src/workspace/elevation.rs in disposable R1c export.
#[test]
fn r1c117_tick_sweep() {
    for ticks in -327680_i32..=327670 {
        let level = Elevation::from_tenths(ticks).unwrap();
        let actual = number(level);
        let band = (f64::from(ticks) / 10.).round() / 10.;
        assert!((actual * 100. - f64::from(ticks)).abs() < 1e-9);
        assert_eq!(
            band_label(level)
                .strip_prefix("Band ")
                .unwrap()
                .parse::<f64>()
                .unwrap(),
            band
        );
        let text = format!("{actual:+.2}");
        assert_eq!(parse(&text), (ticks.abs() <= 120).then_some(level));
        if ticks.abs() <= 120 {
            let minus = text.replace('-', "−");
            assert_eq!(parse(&minus), Some(level));
            assert!(parse(&(minus + "0")).is_none());
            for direction in [-1, 1] {
                assert_eq!(
                    step(level, direction).unwrap().tenths(),
                    (ticks + 10 * direction).clamp(-120, 120)
                );
            }
        }
    }
    for bad in [
        "NaN",
        "--0.1",
        "-+0.1",
        "∞",
        "1.21",
        "−1.21",
        "-0.001",
        "1e-1",
        "1..0",
        "2147483648.0",
        "1 0",
        "0x1",
        "0,11",
    ] {
        assert!(parse(bad).is_none(), "{bad}");
    }
}
```
