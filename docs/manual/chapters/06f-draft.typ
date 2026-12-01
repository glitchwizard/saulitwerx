#import "../template.typ": *

= Tilting faces with draft <ch-draft>

#for-developers[This chapter calls the geometry engine, `swx-kernel`, from Rust. It needs OpenCascade and the `occt` build feature (@ch-install).]

#idx("draft")
Plastic and cast parts are made in molds. Once the material has set, the part has to come out. If its sides are perfectly upright, they rub against the mold all the way out, and the part sticks or scrapes. So designers tilt the sides a little, a degree or a few, so that the part comes free as soon as it starts to move. That tilt is called #term[draft].

Three things set a draft:

- *The #term[pull direction]:* the way the part leaves the mold.
- *The #term[neutral plane]:* a flat plane across the part, at right angles to the pull direction. Where each tilted face crosses it, the face stays where it was; the face turns about that line. On a part that sits on a mold's floor, the neutral plane is usually its bottom, so the bottom keeps its size.
- *The angle,* and which faces to tilt. A positive angle makes the part smaller as you go along the pull direction, which is what lets it come out. A negative angle makes it larger.

#image-row(
  (
    // cargo run -p swx-kernel --features occt --example draft_block -- draft
    // swx-qa render --step draft/draft-<name>.step --size 900x700 -o docs/manual/img/draft-<name>.png
    ("img/draft-four.png", "Four sides, 5°", "The block with all four sides tilted inward, so its top is smaller than its bottom, like a tapered loaf"),
    ("img/draft-one.png", "One side, 5°", "The block with only its right-hand end tilted inward; the other sides stay upright"),
    ("img/draft-flared.png", "Four sides, −5°", "The block with all four sides tilted outward, so its top is larger than its bottom"),
  ),
  caption: [A 40 × 25 × 20 mm block, drafted three ways. The neutral plane is the bottom and the part is pulled up, so the bottom keeps its size and the top changes: 1.75 mm in from each tilted side at 5°, 1.75 mm out at −5°.],
) <fig-draft>

*In Saulitwerx today:* the geometry engine can draft flat faces of a solid three ways: about one neutral plane (@sec-draft); about a parting plane, tilting away from it on both sides, by one angle or by a different angle on each side (@sec-draft-parting); and each face about an edge of its own (@sec-draft-fixed-edges). You give the faces and edges by their numbers in the solid (@sec-topology). Every face in one call gets the same angle, except that the two sides of a parting plane can differ. A draft isn't recorded in a part's history yet.

== Draft the sides of a block <sec-draft>

#task-intro(
  goal: [Tilt the four sides of a block by 5°, then one side only, then the four sides outward.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its parts in a folder called `draft`:
  #term-block("cargo run -p swx-kernel --features occt --example draft_block -- draft")
  It prints the block and its faces, one line for each draft with the size of the bottom and the top, four errors on purpose, then the files it wrote:
  #term-block(label: "Output", "block          20000.00 mm³  bottom 40.00 × 25.00 mm  top 40.00 × 25.00 mm\nside faces [1, 0, 3, 2], top face 5\n4 sides, 5°    17806.94 mm³  bottom 40.00 × 25.00 mm  top 36.50 × 21.50 mm\n+X side, 5°    19562.56 mm³  bottom 40.00 × 25.00 mm  top 38.25 × 25.00 mm\n4 sides, -5°   22356.35 mm³  bottom 40.00 × 25.00 mm  top 43.50 × 28.50 mm\ntop face -> error: kernel failure: draft failed\n90° -> error: invalid input: draft angle must be finite, non-zero and\n    below π/2 in size, got 1.5707963267948966\n0° -> error: invalid input: draft angle must be finite, non-zero and\n    below π/2 in size, got 0\nno faces -> error: invalid input: the face list is empty\n…  (the geometry engine's file reports)\nwrote draft/draft-four.step\nwrote draft/draft-one.step\nwrote draft/draft-flared.step")
  Two long error lines are wrapped here to fit the page.]],
  [Read the second line. The four upright sides are faces 0 to 3, and the top is face 5.],
  [Read the `4 sides, 5°` line. The bottom is still 40 × 25 mm. Each side leans in by 20 × tan 5° = 1.75 mm over the block's 20 mm height, so the top is 3.5 mm smaller each way: 36.50 × 21.50 mm.],
  [Read the `+X side` line. Only the end facing +X leans, so only the length shrinks at the top.],
  [Read the `-5°` line. A negative angle leans the sides out, so the top is 3.5 mm larger each way.],
  [Read the `top face` line. The top is parallel to the neutral plane, so it doesn't cross it and has no line to turn about. The geometry engine can't draft it and says so. The block is unchanged.],
  [Draw the drafted block:
  #term-block("target/release/swx-qa render --step draft/draft-four.step -o draft-four.png")
  Open `draft-four.png`. You should see the first block of @fig-draft. Draw the other files the same way.],
)

#result[A block drafted three ways, each by one call. The block itself is left as it was.]

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/draft_block.rs`. It does two things.

#steps(
  [*Find the faces.* The sample finds each side by the way its outward normal points, as @sec-shell found the top of a block, with `face_plane` (@sec-extrude-to-face).],
  [#block(breakable: false)[*Draft them.* `draft` takes the solid, the list of faces, the neutral plane and the angle in radians. The neutral plane is an `Axis`: a point on the plane, and the pull direction, which is also the plane's normal:
  ```rust
  let pull_up = Axis { origin: [0.0, 0.0, 0.0], dir: [0.0, 0.0, 1.0] };
  let tapered = k.draft(&block, &sides, pull_up, 5f64.to_radians())?;
  ```]],
)
]

#tip(title: [How much draft])[One or two degrees is common for plastic parts, and more for textured surfaces or deep parts. Ask whoever makes the mold. Draft the sides before you round their edges: a fillet made first would have to be tilted too.]

#caution(title: [Angles are in radians])[`5.0` means 5 radians, which is refused. Write `5f64.to_radians()`. The angle must not be zero, and must be less than π/2 (90°) either way.]

== Draft both halves of a mold <sec-draft-parting>

#idx("draft, about a parting plane")
Many molds come apart in two halves. One half lifts off upward and the other drops away downward, and the part sits between them. The line where the two halves meet runs round the part; it is the #term[parting line], and the flat plane through it is the #term[parting plane]. Above that line the sides must lean in as they go up, and below it they must lean in as they go down, so the part is widest at the parting line and comes free of both halves.

An ordinary draft can't do that: it tilts each face one way only. A draft about a parting plane splits each side where the plane crosses it, and tilts each piece away from the plane. The line on the plane stays where it is. A positive angle makes the part smaller moving away from the plane on both sides.

The two halves don't have to match. A half with a textured surface, or a deeper half, often needs more draft than the other. You can then give each side its own angle. The side the plane's direction points to is the _front_ side; the other is the _back_ side.

#task-intro(
  goal: [Tilt the sides of a block away from a parting plane halfway up: 5° both ways, then 5° above and 2° below.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its file in the `draft` folder:
  #term-block("cargo run -p swx-kernel --features occt --example draft_parting -- draft")
  It prints the block's size at the bottom, at the parting line and at the top, for the block and three drafts, then three errors on purpose, then the file it wrote:
  #term-block(label: "Output", "block           bottom 40.00×25.00  parting 40.00×25.00  top 40.00×25.00\n5° both sides   bottom 38.25×23.25  parting 40.00×25.00  top 38.25×23.25\n5° up, 2° down  bottom 39.30×24.30  parting 40.00×25.00  top 38.25×23.25\n5° up, 5° down  bottom 38.25×23.25  parting 40.00×25.00  top 38.25×23.25\ndown 0° -> error: invalid input: draft angle must be finite, non-zero and\n    below π/2 in size, got 0\nup 90° -> error: invalid input: draft angle must be finite, non-zero and\n    below π/2 in size, got 1.5707963267948966\nno faces -> error: invalid input: the face list is empty\n…  (the geometry engine's file reports)\nwrote draft/draft-parting.step")
  Two long error lines are wrapped here to fit the page.]],
  [Read the `5° both sides` line. The block is 20 mm tall and the parting plane is halfway up, so each half is 10 mm. Each side leans in by 10 × tan 5° = 0.875 mm over its half, so the top and the bottom are both 1.75 mm smaller each way: 38.25 × 23.25 mm. At the parting line the block is still 40 × 25 mm.],
  [Read the `5° up, 2° down` line. The top half is the same as before. The bottom half leans by only 10 × tan 2° = 0.35 mm a side, so the bottom is 39.30 × 24.30 mm.],
  [Read the `5° up, 5° down` line. With the same angle on both sides, the result is the same as the first draft.],
  [Read the errors. Each angle is checked on its own: zero, 90° or more is refused on either side. Nothing reaches the geometry engine, and the block is unchanged.],
  [#block(breakable: false)[Draw the two drafts:
  #term-block("target/release/swx-qa render --step draft/draft-parting.step -o parting.png")
  Open `parting.png`. You should see @fig-draft-parting.]],
)

#result[A block that is widest at its parting line and narrows toward the top and the bottom, by one angle, and by a different angle on each side.]

// cargo run -p swx-kernel --features occt --example draft_parting -- draft
// swx-qa render --step draft/draft-parting.step --size 1300x620 -o docs/manual/img/draft-parting.png
#shot(
  "img/draft-parting.png",
  width: 80%,
  caption: [The 40 × 25 × 20 mm block drafted about a parting plane halfway up, at one scale. Back right: 5° above and below. Front left: 5° above, 2° below, so the lower half is closer to upright. Both are widest at the parting line, where the crease runs round the sides.],
  alt: "Two blocks side by side. Each has a crease running round its sides halfway up, and the sides lean in above and below the crease. On the front block the lower half leans less than the upper half.",
) <fig-draft-parting>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/draft_parting.rs`. It finds the four sides as @sec-draft did, then gives the parting plane as an `Axis`: a point on the plane, and its direction, which points to the front side. `draft_parting` takes one angle; `draft_parting_asymmetric` takes the front angle, then the back angle:

```rust
let parting = Axis { origin: [0.0, 0.0, 10.0], dir: [0.0, 0.0, 1.0] };
let both = k.draft_parting(&block, &sides, parting, deg(5.0))?;
let uneven = k.draft_parting_asymmetric(&block, &sides, parting,
                                        deg(5.0), deg(2.0))?;
```
]

#tip(title: [A face on one side only])[A face that doesn't cross the parting plane is drafted as an ordinary draft would, leaning away from the plane, by the angle of its own side.]

== Tilt each face about its own edge <sec-draft-fixed-edges>

#idx("draft, about fixed edges")
A part is often built in steps: a base, and a boss standing on it. Each step has sides that need draft, but they start at different heights. With one neutral plane at the bottom, the boss's sides turn about a line below them, at the bottom of the base, so the boss shrinks where it stands on the base as well as at its top. Usually you want each step to keep its footprint.

A draft about #term(key: "fixed edge")[fixed edges] gives each face its own pivot: you list each face with one of its edges. The face turns about that edge, which stays where it is. The edge must be straight and at right angles to the pull direction; a face's bottom edge usually is. The angle and the pull direction work as in @sec-draft: a positive angle makes the part smaller along the pull direction.

#task-intro(
  goal: [Tilt every side of a stepped part by 5°, each about its own bottom edge, and compare it with a draft about one plane.],
  needs: [Saulitwerx built with OpenCascade, and `swx-qa` built with it too (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample program, and tell it to save its file in the `draft` folder:
  #term-block("cargo run -p swx-kernel --features occt --example draft_fixed_edges -- draft")
  The part is a 40 × 25 × 10 mm base with a 20 × 15 × 10 mm boss on top. The program prints the size of the base's bottom, of the boss's footprint on the base and of the boss's top, then each side face with its bottom edge, then two drafts, three errors on purpose, and the file it wrote:
  #term-block(label: "Output", "stepped       base 40.00×25.00  footprint 20.00×15.00  top 20.00×15.00\nsides/bottom edges 0/3 1/4 3/13 5/15 6/9 7/10 8/11 9/12\nown edges 5°  base 40.00×25.00  footprint 20.00×15.00  top 18.25×13.25\none plane 5°  base 40.00×25.00  footprint 18.25×13.25  top 16.50×11.50\nface twice -> error: invalid input: face 0 is listed twice\nother edge -> error: invalid input: edge 4 does not bound face 0\nupright edge -> error: invalid input: fixed edge 0 is not perpendicular\n    to the pull direction\n…  (the geometry engine's file reports)\nwrote draft/draft-own-edges.step")
  One long error line is wrapped here to fit the page.]],
  [Read the second line. There are eight sides, four on the base and four on the boss. Each is shown as `face/edge`: face 0 turns about edge 3, and so on.],
  [Read the `own edges 5°` line. The base's bottom and the boss's footprint keep their sizes. Only the boss's top shrinks, by 10 × tan 5° = 0.875 mm a side: 18.25 × 13.25 mm.],
  [Read the `one plane 5°` line. The same sides, drafted about one neutral plane at the bottom. The boss's sides now turn about a line 10 mm below them, so its footprint shrinks by 0.875 mm a side, and its top by twice that.],
  [Read the errors. A face can be listed only once, its edge must be one of its own, and the edge must lie across the pull direction, not along it. Each is caught before the geometry engine is called, and the part is unchanged.],
  [#block(breakable: false)[Draw the part before and after:
  #term-block("target/release/swx-qa render --step draft/draft-own-edges.step -o own-edges.png")
  Open `own-edges.png`. You should see @fig-draft-own-edges.]],
)

#result[A stepped part whose base and boss each lean in from where they stand, so the boss keeps its footprint.]

// cargo run -p swx-kernel --features occt --example draft_fixed_edges -- draft
// swx-qa render --step draft/draft-own-edges.step --size 1300x620 -o docs/manual/img/draft-own-edges.png
#shot(
  "img/draft-own-edges.png",
  width: 80%,
  caption: [A base with a boss on top, at one scale. Back right: as built. Front left: every side drafted 5°, each about its own bottom edge, so the base and the boss each lean in from where they stand.],
  alt: "Two stepped blocks side by side. The back one has upright sides. The front one has the sides of both its base and its boss leaning inward toward the top.",
) <fig-draft-own-edges>

#block(breakable: false)[
=== How the sample is built

The program is `crates/swx-kernel/examples/draft_fixed_edges.rs`. For each side face, it asks for the face's edges with `adjacent` (@sec-topology) and keeps the lowest one, found with `edge_midpoint`. Then it hands the pairs to `draft_fixed_edges` with the pull direction and the angle:

```rust
let pairs = sides_with_bottom_edges(&k, &part)?; // Vec<(face, edge)>
let own_edges = k.draft_fixed_edges(&part, &pairs, [0.0, 0.0, 1.0], five)?;
```
]

#tip(title: [Pivot at the top])[Pick a face's top edge instead, and the face keeps its size at the top and grows toward the bottom. That suits a part hanging from a parting line at its top.]

== Common mistakes <sec-draft-mistakes>

#set par(justify: false)

- *A face parallel to the neutral plane.* A top or a bottom can't be drafted: `kernel failure: draft failed`. Draft the faces that run along the pull direction.
- *An angle of zero, 90° or more, or in degrees.* `invalid input: draft angle must be finite, non-zero and below π/2 in size, got 0`. A parting draft checks each side's angle: to draft one side only, use an ordinary draft (@sec-draft).
- *No faces.* `invalid input: the face list is empty`.
- *An edge or a vertex in the list, or a face number from another solid.* `invalid input: expected a face, got edge 0`, or `face index 6 is out of range: the shape has 6 faces`. Find the faces in the solid you are drafting.
- *No pull direction.* `invalid input: draft pull direction must be finite and non-zero, got [0.0, 0.0, 0.0]`.
- *The wrong sign.* If the part grows where it should shrink, the pull direction points the wrong way, or the angle's sign is wrong. Flip one of them.
- *A face listed twice, or an edge from another face.* `invalid input: face 0 is listed twice`, or `edge 4 does not bound face 0`. Give each face one of its own edges, from `adjacent` (@sec-topology).
- *A fixed edge along the pull direction, or curved.* `fixed edge 0 is not perpendicular to the pull direction`, or `fixed edge 0 is not straight`. Pick a straight edge across the pull direction.
