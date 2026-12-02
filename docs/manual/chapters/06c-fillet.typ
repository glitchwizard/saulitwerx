#import "../template.typ": *

= Rounding and bevelling edges <ch-fillet>

#for-developers[This chapter calls the geometry engine, `swx-kernel`, from Rust. It needs OpenCascade and the `occt` build feature (@ch-install).]

#idx("fillet")#idx("chamfer")
Sharp edges are rare on real parts. They cut hands, chip easily, and crack under load. So designers soften them, in one of two ways:

- A #term[fillet] rounds an edge into a smooth curve, like the corners of a phone. Its size is a _radius_: the radius of the curve that replaces the edge.
- A #term[chamfer] cuts an edge off at an angle, leaving a narrow flat face, like the bevel on the edge of a tabletop. Its size is a _distance_: how far the cut reaches back along each of the two faces that meet at the edge. It can also reach back further on one face than the other (@sec-chamfer-sizes).

Both work on edges of a solid you already have. You pick the edges, give one size, and get back a new solid with those edges softened (@fig-edges).

#image-row(
  (
    // modes-target.png: see chapter 7 (extrude_modes); the same 40 × 25 × 10 mm block
    ("img/modes-target.png", "Block: 40 × 25 × 10 mm", "A plain rectangular block with sharp edges"),
    // cargo run -p swx-kernel --features occt --example fillet_chamfer -- edges
    // swx-qa render --step edges/edges-<name>.step --size 900x700 -o docs/manual/img/edges-<name>.png
    ("img/edges-fillet.png", "Fillet 5 mm, 4 edges", "The block with its four upright corners rounded"),
    ("img/edges-chamfer.png", "Chamfer 5 mm, 4 edges", "The block with its four upright corners cut off at 45 degrees"),
    ("img/edges-all.png", "Fillet 2 mm, all edges", "The block with every edge softly rounded, like a bar of soap"),
  ),
  caption: [One block, three ways to soften its edges. The fillet and the chamfer take the same four upright corner edges and the same size, 5 mm. The last picture rounds every edge at once. Each picture is scaled to fill its frame.],
) <fig-edges>

*In Saulitwerx today:* the geometry engine can fillet edges with one radius, and chamfer them with one distance, the same on both faces. A fillet of one edge can also change its radius from one end to the other (@sec-fillet-variable). You can also round where two sets of faces meet (@sec-fillet-faces), or round the top of a rib right across (@sec-fillet-full-round). A chamfer can take two different distances, or a distance and an angle (@sec-chamfer-sizes). You give the edges or faces, and for an uneven chamfer the face to measure from, by their numbers in the solid (@sec-topology), so your program finds them first. A fillet or a chamfer isn't recorded in a part's history yet.

== Fillet and chamfer edges <sec-fillet>

#task-intro(
  goal: [Round the four corners of a block, bevel them instead, and round every edge at once.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `edges`:
  #term-block("cargo run -p swx-kernel --features occt --example fillet_chamfer -- edges")]
  It prints the block, the edges it picked, one line for each result, then four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block              10000.00 mm³   6 faces  12 edges\nupright edges: [0, 2, 4, 6]\nfillet r 5          9785.40 mm³  10 faces  24 edges\nchamfer 5           9500.00 mm³  10 faces  24 edges\nfillet all, r 2     9753.19 mm³  26 faces  56 edges\nr 15 -> error: kernel failure: fillet failed\nno edges -> error: invalid input: the edge list is empty\na face -> error: invalid input: expected an edge, got face 0\nr 0 -> error: invalid input: fillet radius must be finite and > 0, got 0\n…  (the geometry engine's file reports)\nwrote edges/edges-fillet.step\nwrote edges/edges-chamfer.step\nwrote edges/edges-all.step")],
  [Read the second line. Of the block's 12 edges, numbers 0, 2, 4 and 6 are the four that stand upright at its corners.],
  [Read the `fillet r 5` line. Each corner lost a 5 × 5 mm square less a quarter circle, 5.37 mm², over the block's 10 mm height. Four corners make 214.60 mm³. Each rounded corner is a new face, so the block now has 10.],
  [Read the `chamfer 5` line. Each corner lost a triangle with two 5 mm sides, 12.5 mm², so four corners take 500 mm³. The new faces are flat.],
  [Read the `r 15` line. A 15 mm fillet doesn't fit: on the block's 25 mm side, the two rounded corners would need 15 + 15 = 30 mm. The geometry engine can't build it and says so. The block is unchanged.],
  [Draw the filleted block:
  #term-block("target/release/swx-qa render --step edges/edges-fillet.step -o edges-fillet.png")
  Open `edges-fillet.png`. You should see the block of @fig-edges with its four corners rounded. Draw the other files the same way.],
)

#result[Three softened blocks, each made by one call. The block itself is left as it was.]

=== How the sample is built

The program is `crates/swx-kernel/examples/fillet_chamfer.rs`. It does two things.

#steps(
  [*Find the edges.* An edge is a `SubShape` of kind `Edge`, numbered from 0. To find the upright ones, the sample asks for each edge's bounding box (@sec-extrude-history). An upright edge's box has no width and no depth, only height:
  ```rust
  let bb = k.sub_shape_bounding_box(&block, edge)?;
  if bb.max[0] - bb.min[0] < 1e-6 && bb.max[1] - bb.min[1] < 1e-6 {
      corners.push(edge);
  }
  ```],
  [#block(breakable: false)[*Fillet or chamfer them.* `fillet` takes the solid, a list of edges and a radius; `chamfer` takes the same with a distance. Every edge in the list gets the same size:
  ```rust
  let rounded = k.fillet(&block, &corners, 5.0)?;
  let bevelled = k.chamfer(&block, &corners, 5.0)?;
  let soft = k.fillet(&block, &all, 2.0)?;
  ```]],
)

#tip(title: [Round many edges in one call])[Give all the edges that should be rounded in one list, as the sample does for `all`. Where the rounded edges meet at a corner, the geometry engine blends them into one smooth corner. Listing an edge twice is harmless; it counts once.]

#caution(title: [The numbers change])[A fillet or a chamfer makes new faces and edges, so the result is numbered afresh: the block had 12 edges, the filleted one has 24. Edge 0 of the result may be a different edge. To soften more edges later, find them again in the new solid.]

== Chamfer with two sizes <sec-chamfer-sizes>

#idx("chamfer")#idx("reference face")
An even chamfer cuts back the same distance on both faces, at 45° where they meet square. Sometimes you want it uneven: a long, shallow lead-in on the top of a part so a mating part slides on, or a bevel at a set angle to match a tool. Then one number isn't enough, and the chamfer needs to know which face each number belongs to. That face is the #term[reference face]: one of the two faces that meet at the edge.

You can size an uneven chamfer in two ways:

- *Two distances.* The first is measured on the reference face, the second on the other face.
- *A distance and an angle.* The distance is measured on the reference face. The angle is between the reference face and the new sloping face, so a smaller angle makes a flatter bevel. Where the faces meet square, the setback on the other face is the distance times the tangent of the angle: 6 mm at 30° reaches 3.46 mm down the side.

Swap the reference face and the same two numbers give a different part (@fig-chamfer-sizes).

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example chamfer_sizes -- edges
    // swx-qa render --step edges/chamfer-<name>.step --size 900x700 -o docs/manual/img/chamfer-<name>.png
    ("img/chamfer-equal.png", "Even, 3 mm", "The block with its near top edge bevelled evenly, 3 mm on the top and 3 mm down the side"),
    ("img/chamfer-top.png", "6 and 3 mm, top first", "The block with a wide, shallow bevel: 6 mm across the top and 3 mm down the side"),
    ("img/chamfer-side.png", "6 and 3 mm, side first", "The block with a tall, steep bevel: 3 mm across the top and 6 mm down the side"),
    ("img/chamfer-angle.png", "6 mm at 30°, top first", "The block with a shallow bevel: 6 mm across the top at 30 degrees to it, 3.46 mm down the side"),
  ),
  caption: [Four chamfers on the same edge of the 40 × 25 × 10 mm block: where the top meets the long side nearest you. The middle two use the same two distances, 6 and 3 mm, measured from different reference faces.],
) <fig-chamfer-sizes>

#task-intro(
  goal: [Bevel one edge of a block evenly, with two distances from each face in turn, and with a distance and an angle.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `edges`:
  #term-block("cargo run -p swx-kernel --features occt --example chamfer_sizes -- edges")
  It prints the block, the faces and the edge it found, one line for each chamfer, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block                  10000.00 mm³\ntop face 5, side face 3, edge 11\nequal 3                 9820.00 mm³  slope y 22..25  z 7..10\n6 and 3, top first      9640.00 mm³  slope y 19..25  z 7..10\n6 and 3, side first     9640.00 mm³  slope y 22..25  z 4..10\n6 at 30°, top first     9584.31 mm³  slope y 19..25  z 6.54..10\n6 and 30 -> error: kernel failure: chamfer failed\n6 at 90° -> error: invalid input: chamfer angle must be finite and\n    strictly between 0 and π/2, got 1.5707963267948966\nbottom face -> error: invalid input: face 4 does not bound edge 11\nboth faces -> error: invalid input: edge 11 is listed with two\n    different faces (3 and 5)\n…  (the geometry engine's file reports)\nwrote edges/chamfer-equal.step\nwrote edges/chamfer-top.step\nwrote edges/chamfer-side.step\nwrote edges/chamfer-angle.step")
  Two long error lines are wrapped here to fit the page.]],
  [Read the second line. The top of the block is face 5, the long side at y = 25 is face 3, and the edge where they meet is edge 11.],
  [Read the `slope` part of each chamfer line. It is where the new sloping face lies: how far it reaches across the top (in y, from the edge at 25) and down the side (in z, from the top at 10). The even chamfer reaches 3 mm each way.],
  [Compare the two `6 and 3` lines. With the top as reference face, the slope reaches 6 mm across the top (y 19..25) and 3 mm down the side (z 7..10). With the side as reference face, it is the other way round. Both take away the same 360 mm³: a triangle of 6 × 3 ÷ 2 = 9 mm² along the 40 mm edge.],
  [Read the `6 at 30°` line. The slope reaches 6 mm across the top and 3.46 mm down the side, to z = 6.54.],
  [Draw the chamfers:
  #term-block("target/release/swx-qa render --step edges/chamfer-top.step -o chamfer-top.png")
  Open `chamfer-top.png`. You should see the second block of @fig-chamfer-sizes. Draw the other files the same way.],
)

#result[One edge bevelled four ways. The block itself is left as it was.]

=== How the sample is built

The program is `crates/swx-kernel/examples/chamfer_sizes.rs`. It does three things.

#steps(
  [#block(breakable: false)[*Find the faces and the edge.* The sample finds the top and the side by their bounding boxes, the way @sec-fillet found the upright edges. The edge it wants is the one both faces list as theirs (@sec-topology):
  ```rust
  let top_edges = k.adjacent(&block, top, TopoKind::Edge)?;
  let edge = k.adjacent(&block, side, TopoKind::Edge)?
      .into_iter()
      .find(|e| top_edges.contains(e))
      .expect("shared edge");
  ```]],
  [*Pair the edge with its reference face.* An `EdgeOnFace` holds an edge and the face to measure from. The face must be one of the two that meet at the edge:
  ```rust
  let on_top = EdgeOnFace { edge, face: top };
  let on_side = EdgeOnFace { edge, face: side };
  ```],
  [#block(breakable: false)[*Give the size, and chamfer.* `ChamferSize::TwoDistances` takes `d1` (on the reference face) and `d2` (on the other face). `ChamferSize::DistanceAngle` takes a `distance` and an `angle` in radians, so convert degrees with `to_radians()`:
  ```rust
  let two = ChamferSize::TwoDistances { d1: 6.0, d2: 3.0 };
  let angled = ChamferSize::DistanceAngle {
      distance: 6.0,
      angle: 30f64.to_radians(),
  };
  let from_top = k.chamfer_asymmetric(&block, &[on_top], two)?;
  let from_side = k.chamfer_asymmetric(&block, &[on_side], two)?;
  ```]],
)

#tip(title: [Many edges, one size])[`chamfer_asymmetric` takes a list, like `chamfer`. Every edge in it gets the same size, each measured from its own reference face. Listing the same edge and face twice is harmless; it counts once.]

#caution(title: [Angles are in radians])[The angle must be strictly between 0 and π/2 (90°). Typing `30.0` means 30 radians and is refused; write `30f64.to_radians()`, or 0.5236.]

== Round with a changing radius <sec-fillet-variable>

#idx("fillet")#idx("variable fillet")
A constant fillet is the same size all along its edge. Sometimes the rounding should grow instead: a handle that is gentle at one end and generous where the hand rests, or a blend that must be small where it meets a narrow part and large where there is room. A #term[variable fillet] does this. You give a radius for each end of the edge, and the radius changes evenly from one to the other along the way (@fig-fillet-variable).

The geometry engine needs to know which end is which. An edge runs between two #term(key: "vertex")[vertices], its end points. You name one of them as the _start_: the first radius belongs there, and the second radius to the other end.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example fillet_variable -- edges
    // swx-qa render --step edges/fillet-<name>.step --size 900x700 -o docs/manual/img/fillet-<name>.png
    ("img/fillet-constant.png", "Before: constant 5 mm", "The block with its near top edge rounded evenly, 5 mm all along"),
    ("img/fillet-variable.png", "After: 2 mm to 8 mm", "The block with its near top edge rounded 8 mm at the end nearest the viewer, narrowing evenly to 2 mm at the far end"),
  ),
  caption: [The same edge of the 40 × 25 × 10 mm block, rounded two ways: with one 5 mm radius, and with a radius that grows from 2 mm at the far end (x = 0) to 8 mm at the near end (x = 40). The faint ripples on the curved face come from the picture tool's triangles, not from the part.],
) <fig-fillet-variable>

#task-intro(
  goal: [Round one edge of a block from 2 mm at one end to 8 mm at the other, and compare it with a constant fillet.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `edges`:
  #term-block("cargo run -p swx-kernel --features occt --example fillet_variable -- edges")
  It prints the block, the edge and its two ends, one line for each fillet, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block                  10000.00 mm³   6 faces\nedge 11: vertex 2 at x = 0, vertex 6 at x = 40\nconstant r 5            9785.40 mm³   7 faces\n2 at x = 0, 8 at 40     9753.28 mm³   7 faces\n2 at x = 40, 8 at 0     9753.28 mm³   7 faces\n2 to 12 -> error: kernel failure: fillet failed\nwrong vertex -> error: invalid input: vertex 1 is not on edge 11\na face -> error: invalid input: a variable fillet needs an edge and a\n    vertex, got Face 0 and Vertex 2\n0 to 8 -> error: invalid input: fillet start radius must be finite and\n    > 0, got 0\n…  (the geometry engine's file reports)\nwrote edges/fillet-constant.step\nwrote edges/fillet-variable.step")
  Two long error lines are wrapped here to fit the page.]],
  [Read the second line. The edge is number 11: the top edge of the long side at y = 25, running from vertex 2 at x = 0 to vertex 6 at x = 40.],
  [Read the `constant r 5` line. A 5 mm fillet along the 40 mm edge takes away 214.60 mm³, as in @sec-fillet, and adds one curved face.],
  [Read the two variable lines. Starting at vertex 2 puts 2 mm at x = 0 and 8 mm at x = 40; starting at vertex 6 swaps the ends. Both take away the same 246.72 mm³. That is a little more than the constant 5 mm fillet, although 5 mm is the average radius: the material a rounding takes away grows with the square of its radius, so the large end takes more than the small end saves.],
  [Read the `2 to 12` line. The side of the block is only 10 mm tall, so a 12 mm rounding can't fit on it. The geometry engine says so, and the block is unchanged.],
  [Draw the variable fillet:
  #term-block("target/release/swx-qa render --step edges/fillet-variable.step -o fillet-variable.png")
  Open `fillet-variable.png`. You should see the right-hand block of @fig-fillet-variable, with the 8 mm end (x = 40) nearest you.],
)

#result[One edge rounded with a radius that changes along it. The block itself is left as it was.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/fillet_variable.rs`. It does two things.

#steps(
  [*Find the edge and its ends.* The sample finds the edge by its bounding box, as @sec-fillet does. `adjacent` lists the edge's two vertices (@sec-topology), and the sample tells them apart by where they are:
  ```rust
  for v in k.adjacent(s, edge, TopoKind::Vertex)? {
      if (k.sub_shape_bounding_box(s, v)?.min[0] - x).abs() < 1e-6 {
          return Ok(v);
      }
  }
  ```],
  [*Round it.* `fillet_variable` takes the solid, one edge, the start vertex, the radius at the start and the radius at the other end:
  ```rust
  let growing = k.fillet_variable(&block, edge, left, 2.0, 8.0)?;
  ```],
)
]

#tip(title: [Equal radii])[Give the same radius at both ends and you get the constant fillet of @sec-fillet. A variable fillet rounds one edge per call; to round several edges, call it once for each, finding the next edge again in the new solid.]

#caution(title: [Edges that flow on])[If the edge runs smoothly into the next one, as the edges round a filleted corner do, the geometry engine would have to round the whole smooth chain, so it refuses. Use a variable fillet on edges with a sharp corner at each end.]

== Round where two sets of faces meet <sec-fillet-faces>

#idx("fillet")#idx("face fillet")
So far you have picked the edges to round. Often it is easier to say which _faces_ should be blended: "round where the top meets the sides". A #term[face fillet] does exactly that. You give two sets of faces and one radius, and every edge where a face of the first set meets a face of the second is rounded, as a plain fillet would round it (@fig-fillet-faces). Edges between faces of the same set, and every other edge, stay sharp.

Faces are easier to find than edges: a flat face is the only one in its plane, while each of its edges has to be found by both of its ends. And the set says what you mean, so you don't have to list every edge one by one.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example fillet_faces -- edges
    // swx-qa render --step edges/faces-<name>.step --size 900x700 -o docs/manual/img/faces-<name>.png
    ("img/faces-one-side.png", "Top and the far end, 3 mm", "The block with only the short edge at the far end of its top rounded"),
    ("img/faces-all-sides.png", "Top and all four sides, 3 mm", "The block with all four edges round its top rounded, while its four upright corners stay sharp"),
  ),
  caption: [Two face fillets of the 40 × 25 × 10 mm block, both 3 mm. On the left, the first set is the top face and the second the end face at x = 0: they share one edge. On the right, the second set holds all four sides, so all four top edges are rounded. The upright corners are edges between two sides, both in the same set, so they stay sharp.],
) <fig-fillet-faces>

#task-intro(
  goal: [Round the edges where a block's top meets one side, then all four sides.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `edges`:
  #term-block("cargo run -p swx-kernel --features occt --example fillet_faces -- edges")
  It prints the block, its faces, one line for each result, five errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block                10000.00 mm³   6 faces\ntop face 5, sides [0, 1, 2, 3]\ntop + 1 side, r 3     9951.71 mm³   7 faces\ntop + 4 sides, r 3    9759.27 mm³  10 faces\nrib on plate          6240.00 mm³  12 faces\nrib sides 8 and 10, top 11\nfull round            6188.50 mm³  10 faces\ntop + bottom -> error: invalid input: the two face sets share no edge\nface in both -> error: invalid input: face 5 is in both face sets\nr 15 -> error: kernel failure: fillet failed\nnot parallel -> error: invalid input: the side faces are not parallel\n    planes facing away from each other\nsame face twice -> error: invalid input: face 8 is given twice\n…  (the geometry engine's file reports)\nwrote edges/faces-one-side.step\nwrote edges/faces-all-sides.step\nwrote edges/rib-square.step\nwrote edges/rib-full-round.step")
  One long error line is wrapped here to fit the page. The `rib` lines, and the last two errors, belong to @sec-fillet-full-round.]],
  [Read the second line. The top is face 5, and the four sides are faces 0 to 3.],
  [Read the `top + 1 side` line. The top and the end face at x = 0 share one edge, 25 mm long. Rounding it with 3 mm takes away 48.29 mm³ and adds one curved face, just as `fillet` on that edge would.],
  [Read the `top + 4 sides` line. Now the top meets every side, so all four top edges are rounded: four new curved faces, 10 faces in all.],
  [Read the first three errors. The top and the bottom share no edge, so there is nothing to round. A face can't be in both sets. And 15 mm is more than the 10 mm side can hold, so the geometry engine refuses it, and the block is unchanged.],
  [Draw the block with all four top edges rounded:
  #term-block("target/release/swx-qa render --step edges/faces-all-sides.step -o faces-all-sides.png")
  Open `faces-all-sides.png`. You should see the right-hand block of @fig-fillet-faces.],
)

#result[The edges where two groups of faces meet, rounded with one radius, without listing a single edge.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/fillet_faces.rs`. It does two things.

#steps(
  [*Find the faces.* A flat face of a block is the only face in its plane, so the sample finds each one by its bounding box: the face whose box has no thickness at, say, z = 10 is the top.],
  [*Round between them.* `fillet_faces` takes the solid, the two sets and the radius:
  ```rust
  let all_sides = k.fillet_faces(&block, &[top], &sides, 3.0)?;
  ```],
)
]

#tip(title: [Which set is which])[The two sets play the same part. Swap them and you get the same solid. A face listed twice in one set counts once.]

== Round the top of a rib <sec-fillet-full-round>

#idx("fillet")#idx("full round")#idx("rib")
A #term[rib] is a thin wall that stands on a part to stiffen it, like the ridges under a plastic lid. Its top is usually rounded right across, side to side, so nothing catches on it and the plastic flows well in the mold. Two fillets on the two top edges would only do that if their radii were exactly half the rib's thickness. A #term[full round] does it for you: you name the two sides and the face between them, and the geometry engine replaces that middle face with a half cylinder that meets both sides smoothly (@fig-fillet-full-round). You don't give a radius. It is always half the distance between the sides.

The faces have to be laid out the way a rib's are:

- the two sides are flat, parallel, and face away from each other, like the two faces of a wall;
- the middle face is flat, square to both sides, and touches each of them along an edge;
- the sides reach at least the radius below the middle face, so there is room for the round.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example fillet_faces -- edges
    // swx-qa render --step edges/rib-<name>.step --size 900x700 -o docs/manual/img/rib-<name>.png
    ("img/rib-square.png", "Before: flat top", "A flat plate with a thin upright rib running across its middle; the top of the rib is flat with sharp edges"),
    ("img/rib-full-round.png", "After: full round", "The same plate and rib, with the top of the rib rounded into a half cylinder from one side to the other"),
  ),
  caption: [A rib 4 mm thick and 12 mm tall on a 40 × 30 × 4 mm plate, before and after a full round of its top. The round has a radius of 2 mm, half the rib's thickness. The plate and the lower part of the rib don't change.],
) <fig-fillet-full-round>

#task-intro(
  goal: [Round the top of a rib that stands on a plate.],
  needs: [The sample's output from @sec-fillet-faces.],
  time: [5 minutes.],
)

#steps(
  [Look again at the output of `fillet_faces` from @sec-fillet-faces. Find the `rib on plate` line: the plate and the rib together make 6240.00 mm³ and 12 faces.],
  [Read the next line. The rib's sides are faces 8 and 10, and its top is face 11.],
  [Read the `full round` line. The round takes away 51.50 mm³: along the 30 mm rib, a 4 × 2 mm strip minus a half circle of radius 2 mm. The flat top is gone, and the ends of the round merge with the rib's end faces below them, so the part has 10 faces.],
  [Read the last two errors. The plate's bottom isn't parallel to the rib's side, so it can't be the second side. And the same face can't be both sides.],
  [Draw the rounded rib:
  #term-block("target/release/swx-qa render --step edges/rib-full-round.step -o rib-full-round.png")
  Open `rib-full-round.png`. You should see the right-hand part of @fig-fillet-full-round.],
)

#result[A rib whose top is rounded right across, with a radius set by the rib itself.]

#block(breakable: false)[
=== How the sample is built

#steps(
  [*Build the part.* A 40 × 30 × 4 mm plate and a 4 × 30 × 12 mm rib standing on it, joined with `union` (@ch-solids).],
  [*Find the three faces*, by their planes as before: the rib's sides at x = 18 and x = 22, and its top at z = 16.],
  [*Round it.* `fillet_full_round` takes the solid, the first side, the middle face and the second side:
  ```rust
  let rounded = k.fillet_full_round(&part, rib_left, rib_top, rib_right)?;
  ```],
)
]

#caution(title: [Only the rib changes])[The full round reshapes only the block between the two sides, from the middle of the round up to the top, and only over the length of the top face. A taller wall at the end of the rib, or a block standing next to it, is left as it was.]

== Common mistakes <sec-fillet-mistakes>

#set par(justify: false)

- *A size too large for the part.* The rounding or the bevel has to fit on both faces next to each edge, and must not run into the next one: `kernel failure: fillet failed` (or `chamfer failed`). Make it smaller than the narrowest face it touches, and less than half of it where two softened edges share that face.
- *An empty list.* `invalid input: the edge list is empty`. Give at least one edge.
- *A face or a vertex in the list.* Only edges can be rounded: `invalid input: expected an edge, got face 0`. Ask for edges with `TopoKind::Edge`, or turn a face into its edges with `adjacent` (@sec-topology).
- *An edge number from another solid.* `invalid input: edge index 12 is out of range: the shape has 12 edges`, or worse, the wrong edge. Find the edges in the solid you are softening.
- *A size of zero or less.* `invalid input: fillet radius must be finite and > 0, got 0` (or `fillet start radius`, `fillet end radius`, `chamfer distance`, `chamfer d1`, `chamfer d2`).
- *An uneven chamfer that doesn't fit.* Each setback must fit on its own face: `kernel failure: chamfer failed`. The sample's 30 mm on the 10 mm side is far too much.
- *An angle of 90° or more, or in degrees.* `invalid input: chamfer angle must be finite and strictly between 0 and π/2, got 1.5707963267948966`. Give radians, between 0 and π/2.
- *A reference face that doesn't touch the edge.* `invalid input: face 4 does not bound edge 11`. Use one of the two faces that `adjacent` lists for the edge.
- *The same edge with both faces.* `invalid input: edge 11 is listed with two different faces (3 and 5)`. Each edge gets one reference face; pick the one to measure the first distance on.
- *A variable fillet's start that isn't on its edge.* `invalid input: vertex 1 is not on edge 11`. Ask `adjacent` for the edge's two vertices and pick one (@sec-fillet-variable).
- *A face or a vertex where the edge goes.* `invalid input: a variable fillet needs an edge and a vertex, got Face 0 and Vertex 2`. The first is the edge, the second its start vertex.
- *A variable fillet too large at one end.* The larger radius must fit as a constant fillet would: `kernel failure: fillet failed`.
- *Face sets that don't meet.* `invalid input: the two face sets share no edge`. A face fillet rounds only edges between a face of one set and a face of the other. Opposite faces, like the top and the bottom, share none (@sec-fillet-faces).
- *A face in both sets.* `invalid input: face 5 is in both face sets`. Put each face in one set only.
- *Rib sides that aren't a rib's.* `invalid input: the side faces are not parallel planes facing away from each other`. A full round needs the two sides of a wall, flat and parallel, with the middle face between them (@sec-fillet-full-round).
- *The same face twice in a full round.* `invalid input: face 8 is given twice`. The two sides and the middle face are three different faces.
- *A middle face that isn't between the sides.* `invalid input: the center face is not perpendicular to the side faces`, or `the center face does not share an edge with face 10`. The middle face must be flat, square to both sides, and touch each of them along an edge.
- *A rib too short for its round.* `invalid input: the body is too short for a full round of radius 2: …`. The sides must reach at least half the rib's thickness below the middle face.
