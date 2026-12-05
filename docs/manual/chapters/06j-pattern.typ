#import "../template.typ": *

= Mirroring, patterning and splitting bodies <ch-pattern>

#for-developers[This chapter calls the geometry engine, `swx-kernel`, from Rust. It needs OpenCascade and the `occt` build feature (@ch-install).]

#idx("mirror")
#idx("pattern")
#idx("split")
Many parts repeat themselves. A bracket is often the same on the left as on the right. A cover plate has a row of screw holes, a grille has a grid of slots, a flange has bolt holes spaced evenly round a circle. You could model every copy by hand, measuring where each one goes, but one wrong number spoils the part, and changing the hole size means changing every copy.

Two kinds of operation do the repeating for you:

- A #term[mirror] makes the reflection of a body across a flat plane, the #term(key: "mirror plane")[mirror plane], as a looking-glass would. Model half of a symmetric part, mirror it, and join the two halves: the part is symmetric by construction.
- A #term[pattern] makes evenly spaced copies of a body. A #term(key: "rectangular pattern")[rectangular pattern] places them in rows and columns. A #term(key: "circular pattern")[circular pattern] turns them round an axis, like the numbers on a clock face. A #term(key: "path pattern")[path pattern] spreads them along a path of lines and arcs, such as a row of slots that follows a bend.

A third operation goes the other way. A #term[split] cuts one body into pieces along a flat plane, so that parts which must match, such as the two jaws of a clamp, can be made as one and then divided.

Both work on whole bodies (@sec-bodies). To pattern a hole, you pattern the solid that drills it, a pin, and cut all the copies from the part in one `combine` call. To pattern a boss, you pattern the boss and join the copies.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example mirror_pattern -- shapes
    // swx-qa render --step shapes/<name>.step --size 900x700 -o docs/manual/img/<name>.png
    ("img/mirror-bracket.png", "Mirror: a bracket", "A U-shaped bracket: a flat base with an upright wall at each end, made by mirroring an L-shaped half"),
    ("img/pattern-grid.png", "Rectangular: a grid of holes", "A flat rectangular plate with six round holes in two rows of three"),
    ("img/pattern-flange.png", "Circular: a bolt circle", "A round flange with six holes spaced evenly round a circle near its edge"),
  ),
  caption: [What the three operations are for. The bracket is half a part and its mirror image, joined. The grid and the bolt circle are each one pin, patterned and cut from the part. Each picture is scaled to fill its frame.],
) <fig-patterns>

*In Saulitwerx today:* the geometry engine can mirror a body across any plane; copy it in a straight line, a grid, round an axis or along a flat path; and split it with a plane, or divide its faces along one. Each call gives back new shapes and leaves the original alone; you join or cut the copies yourself with `combine` (@sec-bodies). A rectangular or circular pattern can also be centered on the original, skip copies, or be spaced by the angle between copies (@sec-pattern-options). You can't pattern a feature, such as a hole with its settings, or follow a path that leaves its plane yet. Mirrors, patterns and splits aren't recorded in a part's history.

== Mirror a body <sec-mirror>

A mirror needs the body and the mirror plane. The plane is a `Workplane` (@sec-work): Saulitwerx uses its origin and its normal, the direction that points straight out of it, and ignores its X direction. A point on the plane stays where it is; a point 10 mm in front of the plane lands 10 mm behind it.

Mirroring keeps every size and turns the shape left for right, the way your left hand is the mirror image of your right. If half the part touches the mirror plane, the two halves meet there, and `union` joins them into one body.

== Pattern a body in rows and columns <sec-pattern-rect>

A rectangular pattern needs a direction, a count and a spacing, the distance from one copy to the next. That makes a row. Give a second direction, count and spacing, and each copy in the row is repeated along it too: a grid.

The counts include the original. A count of 3 gives the body where it is and two copies beyond it; a grid of 3 by 2 gives 6 bodies. Copy number 0 is always the original, unmoved. The copies come in rows: all of the second direction for the first place along the first direction, then all of it for the next.

The directions don't need to be at right angles, and their length doesn't matter: only the way they point counts. A negative spacing copies the other way.

== Pattern a body round an axis <sec-pattern-circ>

A circular pattern needs an axis (@sec-revolve), a count and a total angle, in radians. The copies turn about the axis by the right-hand rule: point your right thumb along the axis, and your fingers curl the way the copies go.

The total angle decides how they are spread:

- *A full turn*, 2π (360°), spaces the copies evenly round the whole circle, without the last one landing on the first. Six copies are 60° apart.
- *Less than a full turn* spreads them from the start to the total angle, with the last copy on it. Three copies over 90° land at 0°, 45° and 90°.

#image-row(
  (
    ("img/pattern-flange.png", "Full turn, 6 copies", "A round flange with six holes spaced evenly all round it"),
    ("img/pattern-quarter.png", "90°, 3 copies", "The same flange with only three holes, spread over a quarter of the circle, the first and last a quarter-turn apart"),
  ),
  caption: [The same hole, patterned about the flange's center with two total angles. A full turn spreads the copies evenly; a smaller angle puts the last copy on it.],
) <fig-pattern-angles>

== Mirror and pattern a part <sec-mirror-pattern-task>

#task-intro(
  goal: [Mirror half a bracket into a whole one, drill a grid of six holes from one pin, and drill six holes round a flange, then three over a quarter turn.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`:
  #term-block("cargo run -p swx-kernel --features occt --example mirror_pattern -- shapes")
  It prints one or two lines for each part, five errors on purpose, then the files it wrote:
  #term-block(label: "Output", "half 5000.00 mm³; mirror image 5000.00 mm³, x 30..60\nbracket 10000.00 mm³, 1 body\ngrid: 6 copies at (10,10) (10,30) (30,10) (30,30) (50,10) (50,30)\ngrid plate 11151.77 mm³, 12 faces\nfull turn: 6 copies, every 60°\nflange 37799.64 mm³, 9 faces\nquarter turn: 3 copies at 0° 45° 90°\nzero normal -> error: invalid input: mirror plane normal must be non-zero\ncount 0 -> error: invalid input: pattern count 1 must be at least 1\nzero direction -> error: invalid input: pattern direction 1 must be non-zero\nspacing NaN -> error: invalid input: pattern spacing 1 must be finite, got [NaN]\nangle 400° -> error: invalid input: pattern total angle must be in (0, 2π]\n    radians, got 6.981317007977318\n…  (the geometry engine's file reports)\nwrote shapes/mirror-half.step\nwrote shapes/mirror-bracket.step\nwrote shapes/pattern-grid.step\nwrote shapes/pattern-flange.step\nwrote shapes/pattern-quarter.step")
  One long line is wrapped here to fit the page.]],
  [Read the first two lines. The half bracket, a 30 mm base with an upright at its left end, runs from x = 0 to 30. The mirror plane stands at x = 30, so its mirror image runs from 30 to 60, with the upright at the far end. Joined, they make one body of twice the volume.],
  [Read the `grid` lines. The pin was at (10, 10). Three along X every 20 mm and two along Y every 20 mm give six places, listed row by row. Cut from the 60 × 40 × 5 mm plate, each hole 6 mm across takes π × 3² × 5 = 141.37 mm³: 12000 − 6 × 141.37 = 11151.77 mm³.],
  [Read the `full turn` and `flange` lines. Six copies of a hole 8 mm across, 30 mm from the center, land 60° apart. The flange, 80 mm across and 8 mm thick, keeps 37799.64 mm³.],
  [Read the `quarter turn` line. With 90° as the total angle, three copies land at 0°, 45° and 90°.],
  [Read the errors. Each one is caught before the geometry engine is called, and nothing is made.],
  [#block(breakable: false)[Draw the bracket:
  #term-block("target/release/swx-qa render --step shapes/mirror-bracket.step -o bracket.png")
  Open `bracket.png`. You should see the bracket of @fig-mirror. Draw the other files the same way.]],
)

#result[A symmetric bracket from half its shape, and three hole patterns from one pin each.]

#image-equation(
  (
    // swx-qa render --step shapes/mirror-half.step --size 900x700 -o docs/manual/img/mirror-half.png
    ("img/mirror-half.png", "Half: an L-shaped base and upright, 30 mm long"),
    ("img/mirror-bracket.png", "Half and its mirror image: a U-shaped bracket"),
  ),
  ("→",),
  caption: [Mirrored across the plane x = 30 at the open end, the half becomes a bracket 60 mm long, the same at both ends.],
) <fig-mirror>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/mirror_pattern.rs`. It does three things.

#steps(
  [#block(breakable: false)[*Mirror the half and join it.* The plane is given by a point on it and its normal:
  ```rust
  let plane = Workplane { origin: [30.0, 0.0, 0.0],
                          x_dir: [0.0, 1.0, 0.0],
                          normal: [1.0, 0.0, 0.0] };
  let other = k.mirror(&half, &plane)?;
  let bracket = k.union(&half, &other)?;
  ```]],
  [#block(breakable: false)[*Pattern the pin in a grid and cut it.* The first direction, count and spacing come first; the second, as `(direction, count, spacing)`, is optional:
  ```rust
  let pins = k.pattern_rectangular(&pin, [1.0, 0.0, 0.0], 3, 20.0,
                                   Some(([0.0, 1.0, 0.0], 2, 20.0)))?;
  let grid = k.combine(BooleanOp::Cut, &plate, &pins)?;
  ```]],
  [#block(breakable: false)[*Pattern the bolt hole round the axis and cut it.* The total angle is in radians; `TAU` is a full turn:
  ```rust
  let z = Axis { origin: [0.0, 0.0, 0.0], dir: [0.0, 0.0, 1.0] };
  let bolts = k.pattern_circular(&bolt, z, 6, TAU)?;
  let ring = k.combine(BooleanOp::Cut, &flange, &bolts)?;
  ```]],
)
]

#tip(title: [Patterning a boss instead of a hole])[To add copies rather than cut them, join them: `combine(BooleanOp::Union, &part, &copies)`. Copies that don't touch the part, or each other, stay separate bodies (@sec-bodies).]

#caution(title: [Copies that overlap])[Nothing stops two copies from landing on top of each other, for example with a spacing smaller than the body. Cutting overlapping pins makes one bigger, odd-shaped hole. Check the spacing against the size of what you are copying.]

== Center a pattern, leave copies out, or set the angle between copies <sec-pattern-options>

#idx("pattern, midplane")
#idx("pattern, skipped copies")
The plain patterns above always start at the original and run one way from it. Three options change that.

*Center the pattern on the original.* Often the body you model sits where the middle of the pattern should be: the center hole of a grid, or the top bolt of an arc of bolts. A #term(key: "midplane pattern")[midplane pattern] spreads the copies on both sides of the original instead of only beyond it, so the original stays in the middle. Three copies 15 mm apart land at −15, 0 and +15 mm, not at 0, 15 and 30 mm. With an even count there is no exact middle, so the extra copy goes on the positive side: four copies land at −15, 0, +15 and +30 mm. In a grid you choose midplane for each direction on its own.

*Leave copies out.* A grid of vent holes may need a gap for a label, a boss or a screw. Name the copies you don't want, and the pattern skips them: they become #term(key: "skipped copy")[skipped copies]. A copy is named by its place in the grid, `(i, j)`: i counts along the first direction and j along the second, both from 0. The original can't be skipped.

*Set the angle between copies.* A circular pattern normally takes the total angle and works out the spacing. Sometimes you know the spacing instead: holes 25° apart, however many there are. Give the angle between neighboring copies, the #term(key: "step angle")[step angle], and the count. The copies must not go all the way round and land on each other: the count less one, times the step, must stay under a full turn. A negative step goes the other way round.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example pattern_options -- shapes
    // swx-qa render --step shapes/<name>.step --size 900x700 -o docs/manual/img/<name>.png
    ("img/pattern-one-side.png", "Without midplane", "A rectangular plate with nine holes in a 3 by 3 grid that starts at the middle of the plate and runs toward one corner"),
    ("img/pattern-centered.png", "With midplane", "The same plate with the same nine holes, now centered on the middle of the plate"),
  ),
  caption: [One pin at the middle of an 80 × 50 mm plate, patterned 3 × 3. Without midplane the grid starts at the pin and runs off to one side; with midplane in both directions the pin is the middle hole.],
) <fig-pattern-midplane>

#image-row(
  (
    // swx-qa render --step shapes/pattern-skipped.step --size 900x700 -o docs/manual/img/pattern-skipped.png
    ("img/pattern-skipped.png", "Six copies skipped", "A rectangular plate with a grid of 22 holes, seven along and four across, with a plain area in the middle where six holes are left out"),
    // swx-qa render --step shapes/pattern-arc-centered.step --size 900x700 -o docs/manual/img/pattern-arc-centered.png
    ("img/pattern-arc-centered.png", "Midplane round an axis", "A round flange with five holes spread over a third of a turn, the original hole in the middle of them"),
  ),
  caption: [Left: a 7 × 4 vent grid with a 3 × 2 block skipped, leaving room for a label. Right: five bolt holes over 120°, centered on the original at 90°, so they land at 30°, 60°, 90°, 120° and 150°.],
) <fig-pattern-options>

#task-intro(
  goal: [Center a grid on its middle hole, leave a gap in a vent grid, center an arc of bolt holes, and space bolt holes by the angle between them.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`:
  #term-block("cargo run -p swx-kernel --features occt --example pattern_options -- shapes")]
  It prints where the copies landed for each pattern, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "one side: 9 copies at (40,25) (40,35) (40,45) (55,25) (55,35) (55,45)\n    (70,25) (70,35) (70,45)\nmidplane: 9 copies at (25,15) (25,25) (25,35) (40,15) (40,25) (40,35)\n    (55,15) (55,25) (55,35)\nrow of 4, midplane: (25,25) (40,25) (55,25) (70,25)\nvent: 7 × 4 = 28 places, 6 skipped, 22 copies\nvent plate 16889.82 mm³, 28 faces\n120°, midplane: 5 copies at 30° 60° 90° 120° 150°\n25° apart: 90° 115° 140° 165°\n25° apart, midplane: 65° 90° 115° 140°\nskip the original -> error: invalid input: skipped copy (0, 0) is the\n    original, which can't be skipped\nskip (7, 0) -> error: invalid input: skipped copy (7, 0) is outside the\n    7 × 4 pattern\nstep 0 -> error: invalid input: pattern step angle must be finite and\n    non-zero, got 0\n5 copies 90° apart -> error: invalid input: pattern copies span\n    6.283185307179586 radians; (count − 1)·|step| must be below 2π\n…  (the geometry engine's file reports)\nwrote shapes/pattern-one-side.step\nwrote shapes/pattern-centered.step\nwrote shapes/pattern-skipped.step\nwrote shapes/pattern-arc-centered.step")
  Six long lines are wrapped here to fit the page.],
  [Read the `one side` and `midplane` lines. The pin is at (40, 25), the middle of the plate. Without midplane the nine copies run from it to (70, 45); with midplane they run from (25, 15) to (55, 35), and the pin is the middle one. They come row by row, as before.],
  [Read the `row of 4` line. Four copies have no middle one, so with midplane the pin, at x = 40, is the second, and the extra copy is on the positive side, at x = 70.],
  [Read the `vent` lines. Seven holes along X and four along Y make 28 places. Skipping copies 2 to 4 along X in rows 1 and 2 leaves 22 holes. Each hole 6 mm across takes 141.37 mm³ from the 80 × 50 × 5 mm plate: 20000 − 22 × 141.37 = 16889.82 mm³.],
  [Read the `120°` line. Five copies over 120° are 30° apart, as without midplane, but centered on the original hole at 90°.],
  [Read the two `25° apart` lines. Given the step instead of the total, four copies land 25° apart: from the original onward, or, with midplane, one before it and two after.],
  [Read the errors. They are caught before the geometry engine is called, and nothing is made. Five copies 90° apart would span 360°, so the last would land on the first.],
  [#block(breakable: false)[Draw the vent plate:
  #term-block("target/release/swx-qa render --step shapes/pattern-skipped.step -o vent.png")
  Open `vent.png`. You should see the left-hand plate of @fig-pattern-options. Draw the other files the same way.]],
)

#result[A grid centered on its middle hole, a vent grid with a gap, and bolt holes placed round the original or by the angle between them.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/pattern_options.rs`. A rectangular pattern with options takes each direction as a `PatternDirection`: the direction, the count, the spacing and whether to center it:

```rust
let across = PatternDirection { dir: [1.0, 0.0, 0.0], count: 3,
                                spacing: 15.0, midplane: true };
let up = PatternDirection { dir: [0.0, 1.0, 0.0], count: 3,
                            spacing: 10.0, midplane: true };
let pins = k.pattern_rectangular_dirs(&pin, across, Some(up))?;
```
]

#block(breakable: false)[
`pattern_rectangular_skip` takes the same directions and a list of `(i, j)` places to leave out; here `row` and `col` are the vent's two directions, `col` already wrapped in `Some`. Without a second direction, j is always 0:

```rust
let skip = [(2, 1), (3, 1), (4, 1), (2, 2), (3, 2), (4, 2)];
let holes = k.pattern_rectangular_skip(&pin, row, col, &skip)?;
```
]

#block(breakable: false)[
Round an axis, `pattern_circular_midplane` takes the same total angle as `pattern_circular`, and `pattern_circular_step` the step angle and the midplane choice. Both angles are in radians:

```rust
let arc = k.pattern_circular_midplane(&bolt, z, 5, 120f64.to_radians())?;
let apart = k.pattern_circular_step(&bolt, z, 4, 25f64.to_radians(), false)?;
```
]

#tip(title: [Which copy is the original?])[Without midplane, copy `(0, 0)` is the original. With midplane in a direction of count c, the original is copy ⌊(c − 1) ÷ 2⌋ in that direction: copy 1 of 3, copy 1 of 4. Count from there when you choose copies to skip.]

== Pattern a body along a path <sec-pattern-path>

A path pattern needs the body, a path, the workplane the path is drawn on, and a count. The path is the same kind a sweep follows (@sec-sweep): a chain of lines and arcs, end to end, on one workplane.

The copies are spread at equal distances measured _along_ the path, round its bends, not in a straight line. The count includes the original: copy 0 is the body where it is, and the last copy sits at the path's end. Seven copies on a path 101.42 mm long are 101.42 ÷ 6 = 16.90 mm apart.

Each copy is moved by the distance from the path's start to its place on the path. So put the body at the start of the path, and every copy lands on the path. A body 5 mm to one side of the start gives copies 5 mm to the same side of the path.

There are two calls, and they differ in which way the copies face:

- `pattern_path` only moves the copies. Every copy faces the same way as the original, however the path turns.
- `pattern_path_aligned` also turns each copy as the path turns: by as much as the path has turned since its start, about the workplane's normal. A slot that lies along the path at its start lies along it at every copy.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example path_pattern -- shapes
    // swx-qa render --step shapes/<name>.step --size 900x700 -o docs/manual/img/<name>.png
    ("img/path-pattern-straight.png", "pattern_path: same direction", "A square plate with seven small slots in an L-shaped row round one corner; every slot points the same way"),
    ("img/path-pattern-aligned.png", "pattern_path_aligned: following the path", "The same plate and row of slots, but each slot lies along the row: the slots on the second leg are turned a quarter turn, and the one on the bend half that"),
  ),
  caption: [One slot, patterned seven times along a path with a bend, and cut from a plate. On the left the copies keep the slot's direction; on the right they turn with the path.],
) <fig-path-pattern>

#task-intro(
  goal: [Pattern a slot along a path with a bend, once keeping its direction and once following the path, cut both from a plate, and see the errors.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`:
  #term-block("cargo run -p swx-kernel --features occt --example path_pattern -- shapes")
  It prints the path's length, where each copy landed and how much room it takes along X and Y, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "path 101.42 mm long\nsame direction: 7 copies\n  (10.0,15.0) 8.0×3.0\n  (26.9,15.0) 8.0×3.0\n  (43.8,15.0) 8.0×3.0\n  (59.1,20.9) 8.0×3.0\n  (65.0,36.2) 8.0×3.0\n  (65.0,53.1) 8.0×3.0\n  (65.0,70.0) 8.0×3.0\nplate 31160.00 mm³\nfollowing the path: 7 copies\n  (10.0,15.0) 8.0×3.0\n  (26.9,15.0) 8.0×3.0\n  (43.8,15.0) 8.0×3.0\n  (59.1,20.9) 7.8×7.8\n  (65.0,36.2) 3.0×8.0\n  (65.0,53.1) 3.0×8.0\n  (65.0,70.0) 3.0×8.0\nplate 31160.00 mm³\ncount 0 -> error: invalid input: pattern count must be at least 1\nempty path -> error: invalid input: pattern path is empty\ngap -> error: invalid input: pattern path: segment 1 doesn't meet segment 0\n    within 0.0000001\ncircle path -> error: invalid input: pattern path: circles (closed paths)\n    are not supported\n…  (the geometry engine's file reports)\nwrote shapes/path-pattern-straight.step\nwrote shapes/path-pattern-aligned.step")
  Two long lines are wrapped here to fit the page.]],
  [Read the `path` line. The path runs 35 mm along X, a quarter circle of 20 mm radius (31.42 mm), then 35 mm along Y: 101.42 mm in all.],
  [Read the `same direction` lines. The slot, 8 × 3 mm, sits at the path's start, (10, 15). Three copies fall on the first straight, one halfway round the bend at (59.1, 20.9), and three on the second straight, the last at the path's end, (65, 70). Every copy is still 8.0 mm along X and 3.0 mm along Y: none has turned.],
  [Read the `following the path` lines. The copies sit in the same places, but the one on the bend is turned 45°, so the box round it is square (8 × cos 45° + 3 × sin 45° = 7.8 mm each way), and the last three are turned a quarter turn: 3.0 × 8.0 mm.],
  [Read the two `plate` lines. Each slot cuts 8 × 3 × 5 = 120 mm³ from the 80 × 80 × 5 mm plate, turned or not: 32000 − 7 × 120 = 31160 mm³.],
  [Read the errors. They are caught before the geometry engine is called, and nothing is made. The path messages say "pattern path". A pattern's path is checked by the same rules as a sweep's (@sec-sweep-mistakes).],
  [#block(breakable: false)[Draw the two plates:
  #term-block("target/release/swx-qa render --step shapes/path-pattern-aligned.step -o aligned.png")
  Open `aligned.png`. You should see the right-hand plate of @fig-path-pattern. Draw `path-pattern-straight.step` the same way.]],
)

#result[A row of slots round a bend, from one slot, in two styles.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/path_pattern.rs`. The path is a list of `Segment2` pieces on the XY plane, as for a sweep:

```rust
let path = [
    Segment2::Line { start: [10.0, 15.0], end: [45.0, 15.0] },
    Segment2::Arc { center: [45.0, 35.0], radius: 20.0,
                    start_angle: -FRAC_PI_2, end_angle: 0.0 },
    Segment2::Line { start: [65.0, 35.0], end: [65.0, 70.0] },
];
let straight = k.pattern_path(&slot, &Workplane::XY, &path, 7)?;
let aligned = k.pattern_path_aligned(&slot, &Workplane::XY, &path, 7)?;
let plate_aligned = k.combine(BooleanOp::Cut, &plate, &aligned)?;
```
]

#tip(title: [Copies on a corner])[Where two pieces of the path meet at a sharp corner, a copy that lands exactly on the corner faces along the piece that ends there, not the one that starts there. A count of 2 puts the copies on the path's two ends only.]

== Leave copies out of a ring or a path, or space copies along a path <sec-pattern-gaps>

#idx("pattern, skipped copies")
#idx("pattern, spacing along a path")
A grid is not the only pattern that needs a gap, and a path pattern does not always have to fill its path. Two more options cover that.

*Leave copies out of a ring or a path.* A bolt circle may need a gap where a lug or a cable passes, and a row of slots may need one where it crosses a rib. As in a grid (@sec-pattern-options), name the copies you don't want, and the pattern leaves them out. Here a copy is named by one number, k, its place in the plain pattern, counted from 0: in a ring, k counts round the axis from the original; along a path, it counts from the path's start. The copies that are left keep their places, so a ring of eight with one left out has seven holes 45° apart and a gap where the eighth would be. The original, copy 0, can't be skipped.

*Space copies along a path.* A plain path pattern spreads its copies over the whole path, so the distance between them depends on the path's length. Often you know the distance instead: a slot every 15 mm, however long the path is. Give the #term(key: "path spacing")[path spacing], the distance between neighboring copies measured along the path, and the count. The copies then stop where the count runs out, which may be short of the path's end. They must not run past it: the count less one, times the spacing, must be no more than the path's length. As before, the copies can keep the body's direction or turn with the path.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example pattern_gaps -- shapes
    // swx-qa render --step shapes/<name>.step --size 900x700 -o docs/manual/img/<name>.png
    ("img/pattern-ring-gap.png", "A ring with a gap", "A round flange with seven bolt holes 45 degrees apart, and a plain place on the left where an eighth hole is left out"),
    ("img/pattern-path-gap.png", "A path with a gap", "A square plate with six small slots in an L-shaped row round one corner, with no slot on the bend"),
  ),
  caption: [Left: eight bolt holes round a flange with copy 2, at 180°, left out. Right: the seven slots of @fig-path-pattern with copy 3, the one on the bend, left out.],
) <fig-pattern-gaps>

#image-row(
  (
    ("img/pattern-path-spaced.png", "15 mm apart, same direction", "A square plate with six slots 15 mm apart along an L-shaped path, all pointing the same way, ending part way up the second leg"),
    ("img/pattern-path-spaced-aligned.png", "15 mm apart, following the path", "The same six slots, each turned to lie along the path, the two on the bend at an angle"),
  ),
  caption: [Six slots 15 mm apart along the 101.42 mm path. They stop 75 mm along it, part way up the second straight, instead of reaching its end.],
) <fig-pattern-spaced>

#task-intro(
  goal: [Leave a gap in a bolt circle and in a row of slots, and space slots a set distance apart along a path, keeping their direction and following the path.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`. It prints where the copies landed for each pattern, four errors on purpose, then the files it wrote:
  #term-block("cargo run -p swx-kernel --features occt --example pattern_gaps -- shapes")]
  #term-block(label: "Output", "ring of 8, copy 2 skipped: 90° 135° 225° 270° 315° 0° 45°\nflange 37397.52 mm³\npath, copy 3 skipped: 6 copies\n  (10.0,15.0) 8.0×3.0\n  (26.9,15.0) 8.0×3.0\n  (43.8,15.0) 8.0×3.0\n  (65.0,36.2) 8.0×3.0\n  (65.0,53.1) 8.0×3.0\n  (65.0,70.0) 8.0×3.0\nplate 31280.00 mm³\n15 mm apart: 6 copies\n  (10.0,15.0) 8.0×3.0\n  (25.0,15.0) 8.0×3.0\n  (40.0,15.0) 8.0×3.0\n  (54.6,17.4) 8.0×3.0\n  (64.0,28.7) 8.0×3.0\n  (65.0,43.6) 8.0×3.0\nplate 31280.00 mm³\n15 mm apart, following the path: 6 copies\n  (10.0,15.0) 8.0×3.0\n  (25.0,15.0) 8.0×3.0\n  (40.0,15.0) 8.0×3.0\n  (54.6,17.4) 8.5×6.5\n  (64.0,28.7) 5.4×8.5\n  (65.0,43.6) 3.0×8.0\nplate 31280.00 mm³\nskip copy 0 -> error: invalid input: skipped copy 0 is the original, which\n    can't be skipped\nskip copy 8 of 8 -> error: invalid input: skipped copy 8 is outside the\n    pattern of 8 copies\nspacing 0 -> error: invalid input: pattern spacing must be finite and > 0,\n    got 0\n8 copies 15 mm apart -> error: invalid input: pattern copies span 105 along\n    the path, which is only 101.41592653589794 long\n…  (the geometry engine's file reports)\nwrote shapes/pattern-ring-gap.step\nwrote shapes/pattern-path-gap.step\nwrote shapes/pattern-path-spaced.step\nwrote shapes/pattern-path-spaced-aligned.step")
  Four long lines are wrapped here to fit the page.],
  [Read the `ring of 8` line. The original bolt hole is at the top, 90°. Eight copies round a full turn are 45° apart, so copy 2 would be at 180°. It is missing, and the other seven keep their places, in order. Each hole 8 mm across and 8 mm deep takes 402.12 mm³ from the flange: 40212.39 − 7 × 402.12 = 37397.52 mm³.],
  [Read the `path, copy 3 skipped` lines. They are the seven copies of @sec-pattern-path without the fourth, the one halfway round the bend at (59.1, 20.9). The plate loses six slots instead of seven: 32000 − 6 × 120 = 31280 mm³.],
  [Read the `15 mm apart` lines. The first three copies are 15 mm apart on the first straight, which is 35 mm long. The fourth, 45 mm along the path, is 10 mm round the bend, and the fifth 25 mm round it. The sixth is 75 mm along, 8.6 mm up the second straight. The path goes on for another 26.4 mm, but the count has run out.],
  [Read the `following the path` lines. The copies sit in the same places, but each is turned as far as the path has turned: about 29° and 72° on the bend, so their boxes are no longer 8 × 3 mm, and a quarter turn on the second straight, 3.0 × 8.0 mm.],
  [Read the errors. They are caught before the geometry engine is called, and nothing is made. Eight copies 15 mm apart would span 7 × 15 = 105 mm, but the path is only 101.42 mm long.],
  [#block(breakable: false)[Draw the flange:
  #term-block("target/release/swx-qa render --step shapes/pattern-ring-gap.step -o ring.png")
  Open `ring.png`. You should see the left-hand flange of @fig-pattern-gaps. Draw the other files the same way.]],
)

#result[A bolt circle and a row of slots with a gap, and slots a set distance apart along a bend, in both styles.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/pattern_gaps.rs`. `pattern_circular_skip` takes the same axis, count and total angle as `pattern_circular`, then the list of copies to leave out:

```rust
let bolts = k.pattern_circular_skip(&bolt, z, 8, TAU, &[2])?;
```
]

#block(breakable: false)[
#set par(justify: false)
Along a path, `pattern_path_skip` does the same for `pattern_path`. The two spacing calls take the spacing, in millimeters, in place of spreading the copies over the whole path. The path is the one in @sec-pattern-path:

```rust
let gapped = k.pattern_path_skip(&slot, &xy, &path, 7, &[3])?;
let spaced = k.pattern_path_spacing(&slot, &xy, &path, 6, 15.0)?;
let turned = k.pattern_path_aligned_spacing(&slot, &xy, &path, 6, 15.0)?;
```
]

#tip(title: [How many copies fit?])[With a spacing, the most copies that fit on a path of length L are ⌊L ÷ spacing⌋ + 1: on the 101.42 mm path, 15 mm apart, that is 6 + 1 = 7. A copy may land exactly on the path's end.]

== Leave copies out of any ring or path pattern <sec-pattern-gaps-all>

#idx("pattern, skipped copies")
@sec-pattern-gaps left copies out of the two plainest patterns: a ring over a total angle, and a path pattern that keeps the body's direction. Every other circular and path pattern can leave copies out too: a ring given the angle between copies, centered or not; a path pattern that turns with the path; and both path patterns given a spacing.

The rule for naming copies is the same everywhere: a copy's number, k, is its place in the same pattern with nothing left out, counted from 0. The copies that are left keep their places and their order.

One thing changes with midplane. A centered ring starts at the copy furthest round one way, not at the original, so copy 0 is the first copy of the fan and the original is in the middle: copy ⌊(count − 1) ÷ 2⌋, which is copy 3 of 7. That copy can't be skipped, and copy 0 can. Without midplane, as everywhere else, the original is copy 0.

#tip(title: [Find the numbers first])[To see which copy is which, make the pattern once without gaps and print where each copy lands, as the sample's first `fan` line does. Then name the ones you don't want. An empty list leaves nothing out, and naming a copy twice is the same as naming it once.]

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example pattern_gap_options -- shapes
    // swx-qa render --step shapes/<name>.step --size 900x700 -o docs/manual/img/<name>.png
    ("img/pattern-fan-gaps.png", "Centered fan, two gaps", "A round flange with five bolt holes in an arc near one edge: a middle hole, a gap on each side of it, then two holes at each end"),
    ("img/pattern-aligned-gap.png", "Following the path, one gap", "A square plate with six slots in an L-shaped row; the slots on the second leg lie along it, and there is no slot on the bend"),
  ),
  caption: [Left: seven bolt holes 20° apart, centered on the top hole, with copies 2 and 4, the holes either side of the top one, left out. Right: the seven slots of @fig-path-pattern that turn with the path, with copy 3, the one on the bend, left out.],
) <fig-pattern-gaps-all>

#task-intro(
  goal: [Leave gaps in a centered fan of bolt holes, in a row of slots that turns with its path, and in slots spaced 15 mm apart, in both styles.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`:
  #term-block("cargo run -p swx-kernel --features occt --example pattern_gap_options -- shapes")
  It prints where the copies landed for each pattern and how much of each part is left, three errors on purpose, then the files it wrote:]
  #term-block(label: "Output", "fan of 7, 20° apart, midplane: 30° 50° 70° 90° 110° 130° 150°\ncopies 2 and 4 skipped: 30° 50° 90° 130° 150°\nflange 38201.77 mm³\nfollowing the path, copy 3 skipped: 6 copies\n  (10.0,15.0) 8.0×3.0\n  (26.9,15.0) 8.0×3.0\n  (43.8,15.0) 8.0×3.0\n  (65.0,36.2) 3.0×8.0\n  (65.0,53.1) 3.0×8.0\n  (65.0,70.0) 3.0×8.0\nplate 31280.00 mm³\n15 mm apart, copies 3 and 4 skipped: 4 copies\n  (10.0,15.0) 8.0×3.0\n  (25.0,15.0) 8.0×3.0\n  (40.0,15.0) 8.0×3.0\n  (65.0,43.6) 8.0×3.0\nplate 31520.00 mm³\n15 mm apart, following the path, copies 3 and 4 skipped: 4 copies\n  (10.0,15.0) 8.0×3.0\n  (25.0,15.0) 8.0×3.0\n  (40.0,15.0) 8.0×3.0\n  (65.0,43.6) 3.0×8.0\nplate 31520.00 mm³\nskip copy 3 of the fan -> error: invalid input: skipped copy 3 is the\n    original, which can't be skipped\nskip copy 0 along the path -> error: invalid input: skipped copy 0 is the\n    original, which can't be skipped\nskip copy 6 of 6 -> error: invalid input: skipped copy 6 is outside the\n    pattern of 6 copies\n…  (the geometry engine's file reports)\nwrote shapes/pattern-fan-gaps.step\nwrote shapes/pattern-aligned-gap.step\nwrote shapes/pattern-spaced-gaps.step\nwrote shapes/pattern-spaced-aligned-gaps.step")
  Three long lines are wrapped here to fit the page.],
  [Read the two `fan` lines. The first shows the whole fan: seven holes 20° apart, centered on the original at the top, 90°, so they run from 30° to 150°. Copy 0 is the hole at 30°. The second line is the same fan without copies 2 and 4, at 70° and 110°: the original now has a gap on each side. Each hole takes 402.12 mm³ from the flange: 40212.39 − 5 × 402.12 = 38201.77 mm³.],
  [Read the `following the path` lines. They are the seven turned slots of @sec-pattern-path without copy 3, the one on the bend. The three on the second straight are still turned a quarter turn: 3.0 × 8.0 mm.],
  [Read the two `15 mm apart` blocks. They are the six slots of @sec-pattern-gaps without copies 3 and 4, the two on the bend. The four that are left keep their places, so the last is still 75 mm along the path, at (65.0, 43.6). Only its turn differs between the two styles. The plate loses four slots: 32000 − 4 × 120 = 31520 mm³.],
  [Read the errors. They are caught before the geometry engine is called, and nothing is made. In the centered fan, copy 3 is the original, so it can't be skipped. Along a path the original is copy 0, and six copies end at copy 5.],
  [#block(breakable: false)[Draw the flange:
  #term-block("target/release/swx-qa render --step shapes/pattern-fan-gaps.step -o fan.png")
  Open `fan.png`. You should see the left-hand flange of @fig-pattern-gaps-all. Draw the other files the same way.]],
)

#result[A centered fan of bolt holes with a gap either side of the top one, and rows of slots with their bends left clear, by count and by spacing, in both styles.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/pattern_gap_options.rs`. Each call takes the same values as the pattern it leaves copies out of, then the list of copies to skip. `pattern_circular_step_skip` follows `pattern_circular_step`, with the step in radians and the midplane choice:

```rust
let step = 20f64.to_radians();
let fan = k.pattern_circular_step_skip(&bolt, z, 7, step, true, &[2, 4])?;
```
]

#block(breakable: false)[
#set par(justify: false)
The three path calls follow `pattern_path_aligned`, `pattern_path_spacing` and `pattern_path_aligned_spacing`. The plate, slot and path are those of @sec-pattern-path:

```rust
let aligned = k.pattern_path_aligned_skip(&slot, &xy, &path, 7, &[3])?;
let spaced =
    k.pattern_path_spacing_skip(&slot, &xy, &path, 6, 15.0, &[3, 4])?;
let turned =
    k.pattern_path_aligned_spacing_skip(&slot, &xy, &path, 6, 15.0, &[3, 4])?;
```
]

== Split a body with a plane <sec-split>

A split needs the body and the #term(key: "split plane")[split plane], a `Workplane`. As for a mirror, Saulitwerx uses the plane's origin and its normal, and ignores its X direction. The plane has no edges: it reaches as far as the body does.

`split` gives back two lists of bodies. The first holds the pieces on the side the normal points to, the second the pieces on the other side. Nothing is lost: the pieces' volumes add up to the whole.

A side can hold more than one piece. Cut a U-shaped bracket across both uprights and the side above holds two pieces, the tops of the uprights, while the side below holds one, the base with the stubs. Within a list, the pieces come in the order `bodies` gives them (@sec-bodies). A plane that misses the body leaves one list empty.

#image-equation(
  (
    // cargo run -p swx-kernel --features occt --example split_body -- shapes
    // swx-qa render --step shapes/split-clamp.step --size 900x700 -o docs/manual/img/split-clamp.png
    ("img/split-clamp.png", "A clamp block with a bore"),
    // swx-qa render --step shapes/split-jaws.step --size 900x700 -o docs/manual/img/split-jaws.png
    ("img/split-jaws.png", "Its two jaws, moved apart"),
  ),
  ("→",),
  caption: [A clamp block, 60 × 30 × 20 mm with a bore 20 mm across, split by the plane through the bore's axis. The sample moves one jaw 10 mm away so you can see the cut; the split itself leaves both where they were.],
) <fig-split>

#task-intro(
  goal: [Split a clamp block into two jaws, cut a bracket into three pieces, try a plane that misses, divide a block's faces without cutting it, and see the errors.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shapes`:
  #term-block("cargo run -p swx-kernel --features occt --example split_body -- shapes")
  It prints what each split gave, two errors on purpose, then the files it wrote:
  #term-block(label: "Output", "clamp 29716.81 mm³\nnormal side (back): 1 body, 14858.41 mm³\nother side (front): 1 body, 14858.41 mm³\nbracket at z = 10: 2 above, 1 below\nclamp at z = 50: 0 above, 1 below\nfaces 7 -> 12; bodies 1 -> 1\nvolume 29716.81 -> 29716.81 mm³; area 7828.32 -> 7828.32 mm²\nzero normal -> error: invalid input: split plane normal must be non-zero\norigin NaN -> error: invalid input: split plane origin must be finite,\n    got [NaN, 0.0, 0.0]\njaws apart: 2 bodies\n…  (the geometry engine's file reports)\nwrote shapes/split-clamp.step\nwrote shapes/split-jaws.step")
  One long line is wrapped here to fit the page.]],
  [Read the first three lines. The plane passes through the bore's axis at y = 15 with its normal along +Y, so the first list holds the back jaw and the second the front one. Each is exactly half the block.],
  [Read the `bracket` line. The plane z = 10 cuts through both uprights of a U-shaped bracket: two pieces above it, one below.],
  [Read the `clamp at z = 50` line. The clamp is only 20 mm tall, so the plane misses it: nothing above, the whole clamp below.],
  [Read the `faces` and `volume` lines. They come from dividing the faces without cutting; see *Divide faces without cutting*, below.],
  [Read the errors. Both are caught before the geometry engine is called, and nothing is made.],
  [#block(breakable: false)[Draw the jaws:
  #term-block("target/release/swx-qa render --step shapes/split-jaws.step -o jaws.png")
  Open `jaws.png`. You should see the right-hand picture of @fig-split.]],
)

#result[Two matching jaws from one block, and the pieces of a bracket, each side in its own list.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/split_body.rs`. A split takes the body and the plane, and gives back the two lists:

```rust
let plane = Workplane { origin: [30.0, 15.0, 0.0],
                        x_dir: [1.0, 0.0, 0.0],   // not used
                        normal: [0.0, 1.0, 0.0] };
let (back, front) = k.split(&clamp, &plane)?;
```

Saulitwerx has no command to move a body yet, so for the picture the sample moves the back jaw with a rectangular pattern of two, 10 mm apart, and keeps the second copy.
]

=== Divide faces without cutting

Sometimes you want the line, not the cut. `split_faces` takes the same plane, and divides every face the plane crosses along the line where they meet. The body stays whole: one body, the same volume and the same area, only more faces. Each piece is a split face (@sec-boolean-history).

In the sample, the plane z = 10 runs round the clamp at half its height. It crosses the four sides and the bore, so those five faces become ten, and the block's 7 faces become 12. A plane that crosses no face, or only touches the body along a face or an edge it already has, leaves the faces as they were.

#tip(title: [What the line is for])[Divided faces can be given to a later step one side at a time. A draft, for example, takes a list of faces (@ch-draft): divide the sides at a mold's parting line first, and you can tilt only the faces below it. Find their numbers with the topology report (@sec-topology).]

== Divide faces along a face <sec-split-by-face>

#idx("split, by a face")
A plane is straight and endless. Often the line you want isn't: a round pad on a top face, or a line that stops at a step. `split_faces_by_face` draws the line with a face of another shape instead, such as the round side of a cylinder or the top of a second block. Every face of your body that the tool face crosses is divided where they meet. As with `split_faces`, the body stays whole, with the same volume and area, and the shapes you gave it are unchanged.

The tool face is used as it is, not stretched: it marks a face only where it reaches. A face it crosses from one edge to another is divided in two. A face it reaches only partway into isn't divided, so it stays one face.

#task-intro(
  goal: [Mark a circle on a block with a cylinder's side, a line partway round it with the top of a shorter block, and see what a face that misses does.],
  needs: [Saulitwerx built with OpenCascade (@ch-install).],
  time: [3 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program. It makes a block 60 × 30 × 20 mm and divides its faces three ways, then shows two errors on purpose:
  #term-block("cargo run -p swx-kernel --features occt --example split_by_face")
  #term-block(label: "Output", "cylinder side  faces 6 -> 8; bodies 1; volume 36000 mm³; area 7200 mm²\nshort top      faces 6 -> 7; bodies 1; volume 36000 mm³; area 7200 mm²\nmissing face   faces 6 -> 6; bodies 1; volume 36000 mm³; area 7200 mm²\nan edge -> error: invalid input: split_faces_by_face needs a face, got a\n    Edge sub-shape\nface 3 -> error: invalid input: face index 3 is out of range: the shape has\n    3 faces")
  Two long lines are wrapped here to fit the page.]],
  [Read the `cylinder side` line. A cylinder 20 mm across stands through the middle of the block. Its round side crosses the top and the bottom, and marks a circle on each: a disc and the rest, so the 6 faces become 8. Volume and area don't change.],
  [Read the `short top` line. The tool is the top face of a block 40 mm long, at half the block's height. It crosses the left end from edge to edge, so that face is divided. It reaches only partway along the front and the back, so those stay whole: 7 faces.],
  [Read the `missing face` line. The tool face is 100 mm away, crosses nothing, and the faces stay as they were.],
  [Read the errors. The tool must be a face, numbered in the tool shape: a cylinder has 3 faces, so face 3 doesn't exist. Both are caught before the geometry engine is called.],
)

#result[A block with a circle marked on its top and bottom, ready to be treated one region at a time, still one solid.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/split_by_face.rs`. It finds the cylinder's round side as its only face that isn't flat (`face_plane` refuses curved faces), then divides the block with it:

```rust
let post = k.make_cylinder([30.0, 15.0, -5.0], 10.0, 30.0)?;
let side = find_face(&k, &post, |f| k.face_plane(&post, f).is_err())?;
let circled = k.split_faces_by_face(&block, &post, side)?;
```
]

#caution(title: [Nothing to see yet])[`swx-qa render` draws the edges round a face's outline but not the new lines inside a face, so a divided block looks the same as the whole one. Count the faces, as the sample does, or list them with the topology report (@sec-topology).]

*In Saulitwerx today:* a face of another shape can divide faces, but not yet cut a body into pieces; `split` takes only a plane.

== Common mistakes <sec-pattern-mistakes>

#set par(justify: false)

- *A count of zero.* #raw("invalid input: pattern count 1 must be at least 1") (or `count 2`, or `pattern count` for a circular pattern). The count includes the original, so the smallest is 1, which gives the body alone.
- *A direction, normal or axis of length zero.* #raw("invalid input: pattern direction 1 must be non-zero"), #raw("mirror plane normal must be non-zero"), or #raw("pattern axis direction must be non-zero"). Give a direction that points somewhere, such as `[1.0, 0.0, 0.0]`.
- *A number that isn't a number.* #raw("invalid input: pattern spacing 1 must be finite, got [NaN]"). The same message names `mirror plane origin`, `pattern axis origin` or a direction when one of those holds an infinite value or NaN, usually the result of a division by zero earlier in your program.
- *An angle in degrees.* #raw("invalid input: pattern total angle must be in (0, 2π] radians, got 6.981317007977318"). The total angle is in radians: 360° is 2π, about 6.283. Convert with `to_radians()`. An angle of 0 or less is refused too.
- *Skipping the original, or a copy that isn't there.* #raw("invalid input: skipped copy (0, 0) is the original, which can't be skipped"), or #raw("skipped copy (7, 0) is outside the 7 × 4 pattern"). Places count from 0, so a row of 7 ends at 6. With midplane, the original is the middle copy, not `(0, 0)` (@sec-pattern-options).
- *Skipping the original, or a copy past the end, round an axis or along a path.* #raw("invalid input: skipped copy 0 is the original, which can't be skipped"), or #raw("skipped copy 8 is outside the pattern of 8 copies"). Copies count from 0, so a ring of 8 ends at copy 7 (@sec-pattern-gaps). In a centered ring the original is the middle copy, such as copy 3 of 7, and copy 0 is the first of the fan (@sec-pattern-gaps-all).
- *A path spacing of zero, or too many copies for the path.* #raw("invalid input: pattern spacing must be finite and > 0, got 0"), or #raw("pattern copies span 105 along the path, which is only 101.41592653589794 long"). Use fewer copies or a smaller spacing, or spread them over the whole path with `pattern_path`.
- *A step angle of zero, or one that goes all the way round.* #raw("invalid input: pattern step angle must be finite and non-zero, got 0"), or #raw("pattern copies span 6.283185307179586 radians; (count − 1)·|step| must be below 2π"). Five copies 90° apart would put the last on the first: use four, or a smaller step.
- *Expecting a midplane pattern with an even count to be balanced.* There is no middle copy, so the extra one goes on the positive side. Use an odd count for an even spread, or turn the direction round.
- *A path with a gap, a circle, or nothing in it.* #raw("invalid input: pattern path: segment 1 doesn't meet segment 0 within 0.0000001"), #raw("pattern path: circles (closed paths) are not supported"), or #raw("pattern path is empty"). A path pattern checks its path by the same rules as a sweep (@sec-sweep-mistakes). Join the pieces end to end, and use an arc instead of a whole circle.
- *A body away from the path's start.* The copies keep the body's offset from the start, so they follow a line beside the path. Put the body at the start of the path.
- *A split plane of length zero, or not a number.* #raw("invalid input: split plane normal must be non-zero"), or #raw("split plane origin must be finite, got [NaN, 0.0, 0.0]").
- *A tool face given as an edge, or numbered in the wrong shape.* #raw("invalid input: split_faces_by_face needs a face, got a Edge sub-shape"), or #raw("face index 3 is out of range: the shape has 3 faces"). Count the tool's faces, not your body's.
- *Expecting the tool face to reach further.* A tool face divides only what it crosses from edge to edge, and is never extended. Use a bigger tool shape, or a plane (`split_faces`).
- *Expecting one piece on each side.* A split gives a list for each side; a side can hold several pieces, or none when the plane misses the body. Check the lengths before taking a piece.
- *Expecting the copies to be joined.* A pattern gives back a list of separate shapes. Cut or join them with `combine` to change your part.
