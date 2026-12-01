#import "../template.typ": *

= Hollowing a part <ch-shell>

#for-developers[This chapter calls the geometry engine, `swx-kernel`, from Rust. It needs OpenCascade and the `occt` build feature (@ch-install).]

#idx("shell")
Many parts are hollow: a box for electronics, a tray, a cup, a cover. Making them solid would waste material, add weight, and in a molded or printed part cause sink marks and warping. You could model the inside as a second, smaller shape and cut it away, but there is a quicker way.

A #term[shell] hollows a solid in one step. It leaves walls of one thickness all round and takes away everything inside. The faces you choose to remove become the openings; they are the #term(key: "open face")[open faces]. A box with its top as the open face becomes a tray. Open the top and the bottom, and it becomes a frame. Open the top of a cylinder, and it becomes a cup (@fig-shells).

Usually the walls grow _inward_ from the faces of the solid. The outside of the part stays where it was, at the size you drew, and only the inside changes. That is what most designs need: the outside fits a space, and the walls are as thick as the material requires. When it's the inside that must fit, the walls can grow _outward_ instead (@sec-shell-outward), or sit astride the faces, half in and half out (@sec-shell-centered). And a wall that must be stronger than the rest, such as a floor or an end that takes screws, can have its own thickness (@sec-shell-varying). A part can even be hollow with no opening at all, like a float (@sec-shell-closed).

#image-row(
  (
    // modes-target.png: see chapter 7 (extrude_modes); the same 40 × 25 × 10 mm block
    ("img/modes-target.png", "Block: 40 × 25 × 10 mm", "A plain rectangular block"),
    // cargo run -p swx-kernel --features occt --example shell_parts -- shells
    // swx-qa render --step shells/shell-<name>.step --size 900x700 -o docs/manual/img/shell-<name>.png
    ("img/shell-tray.png", "Top open: a tray", "The block hollowed out with 2 mm walls and an open top, like a tray"),
    ("img/shell-frame.png", "Top and bottom open: a frame", "The block hollowed out with 2 mm walls, open at both top and bottom, so only a rectangular frame of four walls is left"),
    ("img/shell-cup.png", "Cylinder, top open: a cup", "A cylinder 30 mm across hollowed out with 2 mm walls and an open top, like a cup"),
  ),
  caption: [Shells with 2 mm walls. The tray and the frame are made from the same block, opened at one face and at two. The cup is a cylinder opened at its top. Each part keeps its outside size. Each picture is scaled to fill its frame.],
) <fig-shells>

*In Saulitwerx today:* the geometry engine can shell a solid inward, outward or centered on its faces, open at one or more faces. Inward walls can have different thicknesses on the faces you choose; outward and centered walls have one thickness. You give the faces by their numbers in the solid (@sec-topology), so your program finds them first. A part can also be sealed, hollow inside with no opening, with walls of one thickness grown inward. A shell isn't recorded in a part's history yet.

== Shell a solid <sec-shell>

#task-intro(
  goal: [Hollow a block into a tray and a frame, and a cylinder into a cup, all with 2 mm walls.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `shells`:
  #term-block("cargo run -p swx-kernel --features occt --example shell_parts -- shells")
  It prints the block and the faces it found, one line for each solid, then five errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block            10000.00 mm³   6 faces  outside 40 × 25 × 10 mm\ntop face 5, bottom face 4\ntray, wall 2      3952.00 mm³  11 faces  outside 40 × 25 × 10 mm\nframe, wall 2     2440.00 mm³  10 faces  outside 40 × 25 × 10 mm\ncylinder         21205.75 mm³   3 faces  outside 30 × 30 × 30 mm\ncup, wall 2       6339.73 mm³   5 faces  outside 30 × 30 × 30 mm\nwall 13 -> error: kernel failure: shell failed\nno faces -> error: invalid input: the face list is empty\nan edge -> error: invalid input: expected a face, got edge 0\nface 6 -> error: invalid input: face index 6 is out of range: the shape has 6 faces\nwall 0 -> error: invalid input: shell thickness must be finite and > 0, got 0\n…  (the geometry engine's file reports)\nwrote shells/shell-tray.step\nwrote shells/shell-frame.step\nwrote shells/shell-cup.step")]],
  [Read the second line. The block's top is face 5 and its bottom is face 4.],
  [Read the `tray` line. The outside is still 40 × 25 × 10 mm. The 2 mm walls leave a hollow 36 × 21 mm across and 8 mm deep, which is 6048 mm³ taken away. The tray has 11 faces: five outside, five inside, and the rim on top.],
  [Read the `frame` line. With the bottom open too, the hollow goes all the way through, 36 × 21 × 10 mm, and only the four walls are left.],
  [Read the `cup` line. The cylinder is 30 mm across and 30 mm tall. Its walls and floor are 2 mm thick, so the hollow is 26 mm across and 28 mm deep. The cup has 5 faces: the outside, the bottom, the inside wall, the floor and the rim.],
  [Read the `wall 13` line. The block is 25 mm wide, and two walls of 13 mm would need 26 mm. The geometry engine can't build it and says so. The block is unchanged.],
  [Draw the tray:
  #term-block("target/release/swx-qa render --step shells/shell-tray.step -o shell-tray.png")
  Open `shell-tray.png`. You should see the tray of @fig-shells. Draw the other files the same way.],
)

#result[A tray, a frame and a cup, each made by one call. The solids you started from are left as they were.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/shell_parts.rs`. It does two things.

#steps(
  [#block(breakable: false)[*Find the faces to open.* A face is a `SubShape` of kind `Face`, numbered from 0. The sample looks for the flat face whose outward normal points the way it wants, up for the top and down for the bottom. `face_plane` gives each flat face's normal (@sec-extrude-to-face), and refuses curved faces, which the sample skips:
  ```rust
  for index in 0..k.sub_shape_count(s, TopoKind::Face)? {
      let face = SubShape { kind: TopoKind::Face, index };
      if let Ok((_, n)) = k.face_plane(s, face) {
          if dot(n, normal) > 0.999_999 {
              return Ok(face);
          }
      }
  }
  ```]],
  [#block(breakable: false)[*Shell the solid.* `shell` takes the solid, a list of open faces and the wall thickness in mm:
  ```rust
  let tray = k.shell(&block, &[top], 2.0)?;
  let frame = k.shell(&block, &[top, bottom], 2.0)?;
  let cup = k.shell(&can, &[rim], 2.0)?;
  ```]],
)
]

#tip(title: [Choosing a wall thickness])[Pick the thickness your material and process need, then check that the part still has room for it: every wall comes off the inside, so a part 25 mm wide with 2 mm walls is 21 mm wide inside. Listing a face twice is harmless; it counts once.]

#caution(title: [The numbers change])[A shell makes new faces and edges, so the result is numbered afresh: the block had 6 faces, the tray has 11. To round the tray's rim or open another face later, find the faces again in the new solid.]

== Shell outward <sec-shell-outward>

#idx("shell, outward")
Sometimes the inside is what you know. A case must hold a circuit board 40 × 25 mm; a sleeve must slide over a tube; a box must hold a part you already modeled. Then you draw the inside, the space to keep free, and let the walls grow _outward_. The faces you drew become the inside faces, unchanged, and the part grows by one wall thickness on every side that isn't open. The open faces stay flush: the rim sits where they were.

`shell_toward` does both. It takes the same solid, open faces and thickness as `shell`, plus the side for the wall: `ShellSide::Inside`, which is the same as `shell`, or `ShellSide::Outside` (@fig-shell-sides). The corners of an outward wall are sharp, like the solid you started from.

#task-intro(
  goal: [Shell a block outward and inward and compare them, then make a cup round a cylinder.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its file in the `shells` folder:
  #term-block("cargo run -p swx-kernel --features occt --example shell_outward -- shells")
  It prints the block, the two trays and the cup, three errors on purpose, then the file it wrote:
  #term-block(label: "Output", "block            outside 40 × 25 × 10 mm\ntray, inside     outside 40 × 25 × 10 mm, walls 3952 mm³, hollow 6048 mm³,\n    11 faces\ntray, outside    outside 44 × 29 × 12 mm, walls 5312 mm³, hollow 10000 mm³,\n    11 faces\ncup, outside     outside 34 × 34 × 32 mm, 7847.70 mm³\nno faces -> error: invalid input: the face list is empty\nan edge -> error: invalid input: expected a face, got edge 0\nwall 0 -> error: invalid input: shell thickness must be finite and > 0, got 0\n…  (the geometry engine's file reports)\nwrote shells/shell-both-ways.step")
  Two long lines are wrapped here to fit the page.]],
  [Read the `tray, inside` line. It is the tray of @sec-shell: the outside is still 40 × 25 × 10 mm, and the hollow is 6048 mm³ (36 × 21 × 8 mm).],
  [Read the `tray, outside` line. Now the hollow is 10000 mm³, exactly the block you drew, and the outside has grown 2 mm on each side and 2 mm underneath: 44 × 29 × 12 mm. The top stays at the block's top, because it is open. Both trays have 11 faces.],
  [Read the `cup` line. The cylinder is 30 mm across and 30 mm tall. Shelled outward, the cup is 34 mm across and 32 mm tall, and the inside is the cylinder you drew.],
  [Read the errors. They are the same as for an inward shell (@sec-shell-mistakes), and they are caught before the geometry engine is called.],
  [#block(breakable: false)[Draw the two trays:
  #term-block("target/release/swx-qa render --step shells/shell-both-ways.step -o both-ways.png")
  Open `both-ways.png`. You should see @fig-shell-sides.]],
)

#result[A tray whose inside is the block you drew, and a cup whose inside is the cylinder, each made by one call.]

// cargo run -p swx-kernel --features occt --example shell_outward -- shells
// swx-qa render --step shells/shell-both-ways.step --size 1400x560 -o docs/manual/img/shell-both-ways.png
#shot(
  "img/shell-both-ways.png",
  width: 72%,
  caption: [The same 40 × 25 × 10 mm block, shelled with 2 mm walls and the top open, both ways, drawn at the same scale. Back right: inward, so the outside stays 40 × 25 × 10 mm and the hollow shrinks. Front left: outward, so the hollow stays 40 × 25 × 10 mm and the outside grows to 44 × 29 × 12 mm.],
  alt: "Two open trays side by side at the same scale. The tray at the front left is visibly larger than the one behind it on the right, with the same wall thickness.",
) <fig-shell-sides>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/shell_outward.rs`. It finds the top face as in @sec-shell, then shells the block both ways:

```rust
let inward  = k.shell_toward(&block, &[top], 2.0, ShellSide::Inside)?;
let outward = k.shell_toward(&block, &[top], 2.0, ShellSide::Outside)?;
```

Saulitwerx has no command to move a body yet, so for the picture the sample moves the outward tray 50 mm along X with a rectangular pattern of two, and keeps the second copy (@sec-pattern-rect).
]

#tip(title: [Which way?])[Ask which size the design fixes. If the part must fit _into_ something, shell inward. If something must fit _into_ the part, shell outward.]

== Center the wall on the faces <sec-shell-centered>

#idx("shell, centered")
Sometimes the faces you drew are neither the inside nor the outside but the middle of the wall. A sheet-metal cover, a molded skin or a printed shell is often drawn this way: you sketch the shape of the part and give the wall a thickness, and the material lies half on each side of the line. `ShellSide::Both` does that. Half the thickness goes inside the faces and half outside, so the part grows by half a wall on every side that isn't open, and the hollow shrinks by half a wall. The open faces stay where they were, and the outside corners are sharp (@fig-shell-three).

// cargo run -p swx-kernel --features occt --example shell_walls -- shells
// swx-qa render --step shells/shell-three-ways.step --size 1300x640 -o docs/manual/img/shell-three-ways.png
#shot(
  "img/shell-three-ways.png",
  width: 80%,
  caption: [The 40 × 25 × 10 mm block shelled with 2 mm walls and the top open, three ways, at one scale. Back right: inward (outside 40 × 25 × 10 mm). Middle: centered (outside 42 × 27 × 11 mm). Front left: outward (hollow 40 × 25 × 10 mm, outside 44 × 29 × 12 mm).],
  alt: "Three open trays in a diagonal row, each a little larger than the one behind it, all with the same wall thickness.",
) <fig-shell-three>

#task-intro(
  goal: [Shell a block three ways and compare them, make a centered cup, and give one end of a tray a thicker wall (@sec-shell-varying).],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its files in the `shells` folder:
  #term-block("cargo run -p swx-kernel --features occt --example shell_walls -- shells")
  It prints the block and the faces it found, three trays, a cup, three trays with walls of different thicknesses, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block             outside 40 × 25 × 10 mm; top face 5, right end face 1,\n    floor face 4\ntray, inside      outside 40 × 25 × 10 mm, walls 3952 mm³, hollow 6048 mm³\ntray, both        outside 42 × 27 × 11 mm, walls 4608 mm³, hollow 7866 mm³\ntray, outside     outside 44 × 29 × 12 mm, walls 5312 mm³, hollow 10000 mm³\ncup, both         outside 32 × 32 × 31 mm, 7074.87 mm³\nend 6             outside 40 × 25 × 10 mm, walls 4624 mm³, hollow 5376 mm³\nend 6, floor 3    outside 40 × 25 × 10 mm, walls 5296 mm³, hollow 4704 mm³\nno faces listed   outside 40 × 25 × 10 mm, walls 3952 mm³, hollow 6048 mm³\nopen face listed -> error: invalid input: face 5 is open and can't have a\n    wall thickness\nend twice -> error: invalid input: face 1 is given a thickness twice\nend 0 -> error: invalid input: face thickness must be finite and > 0, got 0\nend 39 -> error: kernel failure: shell_varying failed\n…  (the geometry engine's file reports)\nwrote shells/shell-three-ways.step\nwrote shells/shell-thick-end.step")
  Two long lines are wrapped here to fit the page.]],
  [Read the three `tray` lines. All three have 2 mm walls and the top open. Inward, the outside is the block you drew. Outward, the hollow is. Centered, each is off by half a wall: the outside is 1 mm larger on each side and underneath (42 × 27 × 11 mm), and the hollow is 1 mm smaller (38 × 23 × 9 mm, 7866 mm³).],
  [Read the `cup, both` line. The cylinder is 30 mm across and 30 mm tall. With a 2 mm wall centered on its faces, the cup is 32 mm across and 31 mm tall, and its inside is 28 mm across.],
  [#block(breakable: false)[Draw the three trays:
  #term-block("target/release/swx-qa render --step shells/shell-three-ways.step -o three-ways.png")
  Open `three-ways.png`. You should see @fig-shell-three.]],
)

#result[The same block shelled three ways in one call each, and a cup whose wall straddles the cylinder you drew.]

The sample calls `shell_toward` as in @sec-shell-outward, with the third side:

```rust
let centered = k.shell_toward(&block, &[top], 2.0, ShellSide::Both)?;
```

#tip(title: [Half the wall each way])[With a centered wall, the part's outside size is the size you drew plus one full wall thickness (half on each side), and the hollow is the size you drew less one full wall. The checks and error messages are the same as for the other two sides.]

== Give some walls their own thickness <sec-shell-varying>

#idx("shell, walls of different thicknesses")
A tray with 2 mm walls is light, but its floor may need to be stiffer, and one end may need room for screws or a hinge. You could shell it and then add material back, but a shell can do it in one step: list the faces that need a different wall, each with its own thickness. Every other face gets the usual thickness. These walls grow inward, as with `shell`, so the outside keeps its size (@fig-shell-thick-end).

`shell_varying` takes the solid, the open faces and the usual thickness, as `shell` does, plus a list of pairs: a face and its thickness in mm. An empty list gives exactly the same result as `shell`.

#task-intro(
  goal: [Give the right-hand end of a tray a 6 mm wall, then its floor 3 mm too.],
  needs: [The `shell_walls` sample from @sec-shell-centered.],
  time: [3 minutes.],
)

#steps(
  [Run the sample as in @sec-shell-centered, if you haven't yet. Read the first line: the block's right-hand end is face 1, and its floor is face 4.],
  [Read the `end 6` line. The outside is still 40 × 25 × 10 mm. The right-hand end wall is 6 mm thick and the others 2 mm, so the hollow is 40 − 2 − 6 = 32 mm long, 21 mm wide and 8 mm deep: 5376 mm³.],
  [Read the `end 6, floor 3` line. With the floor at 3 mm too, the hollow is 7 mm deep: 4704 mm³.],
  [Read the `no faces listed` line. With no face in the list, the tray is the same as the inward tray: 3952 mm³ of walls.],
  [Read the errors. An open face can't have a wall, a face can't have two thicknesses, a thickness must be more than zero, and a 39 mm end wall leaves no room for the hollow. The first three are caught before the geometry engine is called; the last is the engine's own failure. Each leaves the block unchanged.],
  [#block(breakable: false)[Draw the two trays:
  #term-block("target/release/swx-qa render --step shells/shell-thick-end.step -o thick-end.png")
  Open `thick-end.png`. You should see @fig-shell-thick-end.]],
)

#result[A tray with a thick end wall, and one with a thicker floor as well, each the same size outside as the block.]

// cargo run -p swx-kernel --features occt --example shell_walls -- shells
// swx-qa render --step shells/shell-thick-end.step --size 1300x620 -o docs/manual/img/shell-thick-end.png
#shot(
  "img/shell-thick-end.png",
  width: 80%,
  marks: ((26%, 72%, [6 mm wall]),),
  caption: [Two trays from the same 40 × 25 × 10 mm block, at one scale. Back right: every wall 2 mm. Front left: the same, but the end wall nearest you is 6 mm. Both keep the block's outside size.],
  alt: "Two open trays of the same outside size. The one at the front left has a visibly thicker wall at its near end; the other walls look the same in both.",
) <fig-shell-thick-end>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/shell_walls.rs`. It finds the top, the right-hand end and the floor as in @sec-shell, by the way each faces, then lists the faces that get their own thickness:

```rust
let thick_end  = k.shell_varying(&block, &[top], 2.0, &[(end, 6.0)])?;
let thick_both = k.shell_varying(&block, &[top], 2.0,
                                 &[(end, 6.0), (floor, 3.0)])?;
```
]

#tip(title: [Only inward, for now])[Walls of different thicknesses grow inward. A centered or outward shell has one thickness for every wall.]

== Seal a hollow inside a part <sec-shell-closed>

#idx("shell, closed")
Some parts are hollow but sealed: a float, a tank, a buoy, a cast part with a cavity to save metal. There is no opening to choose. A #term[closed shell] hollows a solid with walls of one thickness on every face, grown inward, and leaves a sealed space inside. The outside keeps the size you drew. From outside it looks just like the solid; only its weight and volume tell you, or a cut through it.

`shell_closed` takes the solid and the wall thickness. There is no list of faces, because no face is removed.

#task-intro(
  goal: [Seal a 2 mm-walled hollow inside a block and inside a ball, then cut them open to see it.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [3 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its file in the `shells` folder:
  #term-block("cargo run -p swx-kernel --features occt --example shell_closed -- shells")
  It prints a block and a ball 30 mm across, each before and after sealing, then two errors on purpose, then the file it wrote:
  #term-block(label: "Output", "block           outside 40 × 25 × 10 mm, 10000.00 mm³, 6 face(s)\nblock, sealed   outside 40 × 25 × 10 mm,  5464.00 mm³, 12 face(s)\nball            outside 30 × 30 × 30 mm, 14137.17 mm³, 1 face(s)\nball, sealed    outside 30 × 30 × 30 mm,  4934.39 mm³, 2 face(s)\nwall 0 -> error: invalid input: shell thickness must be finite and > 0, got 0\nwall 5 -> error: kernel failure: shell_closed failed\n…  (the geometry engine's file reports)\nwrote shells/shell-closed-cut.step")]],
  [Read the two `block` lines. The outside is the same. The hollow inside is 2 mm in from every face: 36 × 21 × 6 mm, which is 4536 mm³. So the sealed block is 10000 − 4536 = 5464 mm³. It has 12 faces: the 6 outside and the 6 of the hollow.],
  [Read the two `ball` lines. The hollow is a ball 26 mm across, so the wall is all that is left: 4934.39 mm³, about a third of the solid ball.],
  [Read the errors. A wall of zero is refused before the geometry engine is called. A 5 mm wall in a block 10 mm tall leaves no room inside, so the engine fails. Either way the block is unchanged.],
  [#block(breakable: false)[Draw the two, cut open along their middle:
  #term-block("target/release/swx-qa render --step shells/shell-closed-cut.step -o closed.png")
  Open `closed.png`. You should see @fig-shell-closed.]],
)

#result[A block and a ball that look solid from outside, each with a sealed hollow and 2 mm walls all round.]

// cargo run -p swx-kernel --features occt --example shell_closed -- shells
// swx-qa render --step shells/shell-closed-cut.step --size 1300x620 -o docs/manual/img/shell-closed-cut.png
#shot(
  "img/shell-closed-cut.png",
  width: 80%,
  caption: [A ball 30 mm across and a 40 × 25 × 10 mm block, each sealed with 2 mm walls, then cut in half by the sample so the hollow shows. Uncut, each looks like a plain solid.],
  alt: "Half of a hollow ball and half of a hollow block, cut through their middles. The cut faces show a thin wall of even thickness all round an empty inside.",
) <fig-shell-closed>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/shell_closed.rs`. Sealing takes one call each:

```rust
let sealed_block = k.shell_closed(&block, 2.0)?;
let sealed_ball = k.shell_closed(&ball, 2.0)?;
```

For the picture only, it joins the two and cuts away the half beyond their middle with a box (@ch-solids).
]

#tip(title: [Cut to check])[A sealed hollow can't be seen from outside. Compare the volume before and after, or cut a copy open with a box, as the sample does.]

== Common mistakes <sec-shell-mistakes>

#set par(justify: false)

- *A wall too thick for the part.* The walls from opposite sides must not meet: `kernel failure: shell failed`. Keep the thickness under half the part's narrowest width.
- *No open face.* `invalid input: the face list is empty`. Give at least one face to open. For a part hollow inside with no opening, use `shell_closed` (@sec-shell-closed).
- *An edge or a vertex in the list.* Only faces can be opened: `invalid input: expected a face, got edge 0`. Ask for faces with `TopoKind::Face`, or turn an edge into its faces with `adjacent` (@sec-topology).
- *A face number from another solid.* `invalid input: face index 6 is out of range: the shape has 6 faces`, or worse, the wrong face opened. Find the faces in the solid you are shelling.
- *A thickness of zero or less.* `invalid input: shell thickness must be finite and > 0, got 0`.
- *The wrong side.* A shell inward keeps the outside size; a shell outward keeps the inside; a centered shell keeps neither, but its walls straddle the faces you drew. If the part came out the wrong size by twice the wall, or by one wall, check `ShellSide`.
- *An open face given a thickness.* An open face has no wall: `invalid input: face 5 is open and can't have a wall thickness`. Take it out of one list or the other.
- *A face given two thicknesses.* `invalid input: face 1 is given a thickness twice`. List each face once in the thickness list. (In the open-face list, a face listed twice still counts once.)
- *A face thickness of zero or less.* `invalid input: face thickness must be finite and > 0, got 0`.
- *One wall too thick.* A thick wall must still leave room inside: the block's 40 mm length can't take a 39 mm end wall and a 2 mm wall facing it. You get `kernel failure: shell_varying failed`, and the block is unchanged.
- *A closed shell given something that isn't a solid.* `invalid input: a closed shell needs a solid; the shape has none`. Seal a solid, such as one from `make_box` or an extrude.
- *A closed shell too thick.* The walls from opposite faces meet: `kernel failure: shell_closed failed`. Keep the wall under half the part's narrowest width.
