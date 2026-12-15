# Shared edge: real native pixel readback

These are identical source rectangles from matched stock PNGs. Crops are enlarged 8× with nearest-neighbor only.
The editor already uses linear filtering. Normal diagonal pixel stepping is not a physical gap.

The centered texel labels identify the reference rays in a 768×432 texture. In the oblique views these labels refer
to the same points on the wall, reprojected into the changed camera view. Any unchanged crops are controls.

## Standard 1366×768 at 1.5×

### Centered #5 North

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (998,345) | ![Before](samples/regular/0000-304-348-before.png) | ![After](samples/regular/0000-304-348-after.png) |
| (460,343) | (1117,341) | ![Before](samples/regular/0000-460-343-before.png) | ![After](samples/regular/0000-460-343-after.png) |
| (463,348) | (1120,345) | ![Before](samples/regular/0000-463-348-before.png) | ![After](samples/regular/0000-463-348-after.png) |

### Left oblique (−23.33°)

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (1143,346) | ![Before](samples/regular/0003-304-348-before.png) | ![After](samples/regular/0003-304-348-after.png) |
| (460,343) | (1285,358) | ![Before](samples/regular/0003-460-343-before.png) | ![After](samples/regular/0003-460-343-after.png) |
| (463,348) | (1288,363) | ![Before](samples/regular/0003-463-348-before.png) | ![After](samples/regular/0003-463-348-after.png) |

### Right oblique (+23.33°)

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (829,363) | ![Before](samples/regular/0021-304-348-before.png) | ![After](samples/regular/0021-304-348-after.png) |
| (460,343) | (972,343) | ![Before](samples/regular/0021-460-343-before.png) | ![After](samples/regular/0021-460-343-after.png) |
| (463,348) | (975,346) | ![Before](samples/regular/0021-463-348-before.png) | ![After](samples/regular/0021-463-348-after.png) |


## Native diagnostic 1760×1000, near one-to-one

### Centered #5 North

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (1280,450) | ![Before](samples/near_one_to_one/0000-304-348-before.png) | ![After](samples/near_one_to_one/0000-304-348-after.png) |
| (460,343) | (1436,445) | ![Before](samples/near_one_to_one/0000-460-343-before.png) | ![After](samples/near_one_to_one/0000-460-343-after.png) |
| (463,348) | (1439,450) | ![Before](samples/near_one_to_one/0000-463-348-before.png) | ![After](samples/near_one_to_one/0000-463-348-after.png) |

### Left oblique (−23.33°)

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (1470,451) | ![Before](samples/near_one_to_one/0003-304-348-before.png) | ![After](samples/near_one_to_one/0003-304-348-after.png) |
| (460,343) | (1655,467) | ![Before](samples/near_one_to_one/0003-460-343-before.png) | ![After](samples/near_one_to_one/0003-460-343-after.png) |
| (463,348) | (1659,473) | ![Before](samples/near_one_to_one/0003-463-348-before.png) | ![After](samples/near_one_to_one/0003-463-348-after.png) |

### Right oblique (+23.33°)

| Centered texel | Window pixel | R1c crop | R1d crop |
|---|---|---|---|
| (304,348) | (1061,473) | ![Before](samples/near_one_to_one/0021-304-348-before.png) | ![After](samples/near_one_to_one/0021-304-348-after.png) |
| (460,343) | (1247,447) | ![Before](samples/near_one_to_one/0021-460-343-before.png) | ![After](samples/near_one_to_one/0021-460-343-after.png) |
| (463,348) | (1250,451) | ![Before](samples/near_one_to_one/0021-463-348-before.png) | ![After](samples/near_one_to_one/0021-463-348-after.png) |

