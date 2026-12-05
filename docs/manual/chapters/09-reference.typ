#import "../template.typ": *

= Reference <ch-reference>

== `swx-qa render` <sec-ref-qa>

#idx("swx-qa render")
Draws a part as an isometric, flat-shaded PNG with its sharp edges outlined.

#term-block(label: "Form", "swx-qa render (--fixture <name> | --step <file.step>) -o <out.png> [options]")

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Option", "What it does", "Default"),
  [`--fixture <name>`], [Draws a built-in part: `cube`, `cylinder` or `l-bracket`. Give this or `--step`, not both.], [—],
  [`--step <file>`], [Draws a STEP file. Needs a build with `--features occt`.], [—],
  [`-o`, `--output <file>`], [The PNG to write. Required. An existing file is replaced.], [—],
  [`--size <W>x<H>`], [Picture size in pixels. Each side from 1 to 8192.], [`800x600`],
  [`--crease <deg>`], [Outline edges where the surface bends by more than this many degrees. 0 to 180.], [`30`],
  [`-h`, `--help`], [Prints the help text and does nothing else.], [—],
)

On success it prints `wrote <file> (<W>x<H>, <bytes> bytes)` and exits with status 0. On an error it prints `swx-qa: ` and the message (@sec-errors) and exits with status 1, without writing a file.

#ref-table(
  columns: (auto, 1fr),
  header: ("Built-in part", "Shape"),
  [`cube`], [A 10 mm cube with one corner at the origin.],
  [`cylinder`], [Radius 5 mm, height 10 mm, standing on +Z; 32 flat segments around.],
  [`l-bracket`], [An L profile with 30 mm legs and 8 mm thickness, 20 mm deep.],
)

== `swx-qa sketch` <sec-ref-qa-sketch>

#idx("swx-qa sketch")
Solves a built-in sketch and draws it from above as a PNG, with its dimension values.

#term-block(label: "Form", "swx-qa sketch --fixture <name> -o <out.png> [--size <W>x<H>]")

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Option", "What it does", "Default"),
  [`--fixture <name>`], [The built-in sketch to draw: `rectangle` or `triangle-345`. Required.], [—],
  [`-o`, `--output <file>`], [The PNG to write. Required. An existing file is replaced.], [—],
  [`--size <W>x<H>`], [Picture size in pixels. Each side from 1 to 8192.], [`800x600`],
  [`-h`, `--help`], [Prints the help text and does nothing else.], [—],
)

Success and errors work as for `render`. `--step` and `--crease` belong to `render` only.

#ref-table(
  columns: (auto, 1fr),
  header: ("Built-in sketch", "Shape"),
  [`rectangle`], [40 × 25 mm, lower-left corner fixed at the origin; sides horizontal and vertical; bottom and right dimensioned.],
  [`triangle-345`], [A right triangle with its right angle fixed at the origin; a horizontal side of 4 and a vertical side of 3, both dimensioned. The long side comes out 5.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("In the picture", "Drawn as"),
  [Lines, circles, arcs], [Dark blue lines, 1 pixel wide.],
  [Points, line ends], [Red dots, 5 pixels across.],
  [Distance], [Its value, in green, beside the middle of the two points, on the side away from the sketch's center.],
  [Radius, diameter], [Its value with `R` or `Ø` in front, outside the circle at the upper right, or outside an arc at its middle.],
  [Values], [Up to 3 decimals, with trailing zeros dropped: `40`, `12.5`, `R2.125`.],
)

== `swx-qa thumbnail` <sec-ref-qa-thumbnail>

#idx("swx-qa thumbnail")
Draws a part's fresh cached bodies as its 256 × 256 pixel `thumbnail.png`, stores the picture in the document's cache, and saves the document in the form it was read in (@sec-files-thumbnail). Needs a build with OpenCascade.

#term-block(label: "Form", "swx-qa thumbnail <document>")

#ref-table(
  columns: (auto, 1fr),
  header: ("Argument", "What it does"),
  [`<document>`], [A part as a folder or as one `.sltwx` file. Required; exactly one, and not starting with `-`.],
  [`-h`, `--help`], [Prints the help text and does nothing else.],
)

It loads every body whose `cache/body-<id>.brep` is fresh, draws them together as `render` draws a part (same view, colors and edges; each body broken into triangles at 0.1 % of its own size), and stores the PNG as the cache entry `thumbnail.png` with the document's current model hash, replacing any thumbnail there. Bodies whose files are stale are left out. On success it prints `wrote thumbnail.png into <document> (256x256, <bytes> bytes, <n> bodies)` and exits with status 0. On an error it prints `swx-qa: ` and the message (@sec-errors), exits with status 1, and leaves the document as it was.

== `sltwx` <sec-ref-sltwx>

#idx("sltwx command")
Converts a Saulitwerx document between its unpacked folder and its packed single file (@sec-files-sltwx). Built by `cargo build --release -p swx-io`, at `target/release/sltwx`. It needs no OpenCascade.

#term-block(label: "Form", "sltwx pack <folder> <file>\nsltwx unpack <file> <folder>\nsltwx --help | -h")

#ref-table(
  columns: (auto, 1fr),
  header: ("Form", "What it does"),
  [`pack <folder> <file>`], [Reads the unpacked document `<folder>` as `read_unpacked` does, and writes it to `<file>` as `write_sltwx` does (@sec-ref-files).],
  [`unpack <file> <folder>`], [Reads the packed document `<file>` as `read_sltwx` does, and writes it to the new folder `<folder>` as `write_unpacked` does. Makes `<folder>`; the folder it goes in must exist.],
  [`--help`, `-h`], [Prints the usage to standard output and exits with status 0.],
)

The output path must not exist, as a file, a folder or a link: `sltwx` never overwrites. It prints nothing on success.

#ref-table(
  columns: (auto, 1fr),
  header: ("Exit status", "When"),
  [0], [It worked, or `--help` was asked for.],
  [1], [The output already exists, `unpack`'s parent folder is missing, or reading or writing failed. One line, `sltwx: ` and the message (@sec-errors), goes to standard error, and nothing is written.],
  [2], [A missing, extra or unknown word after `sltwx`. The usage goes to standard error.],
)

== Build options <sec-ref-build>

#ref-table(
  columns: (auto, 1fr),
  header: ("Command", "What it builds"),
  [`cargo test --workspace`], [Everything without OpenCascade, and runs every test.],
  [`cargo build --release -p swx-qa --features occt`], [The `swx-qa` tool with STEP input and the `thumbnail` command, at `target/release/swx-qa`.],
  [`cargo run -p swx-sketch --example plate_sketch`], [Runs the sample sketch (@ch-sketching).],
  [`cargo run -p swx-sketch --example sketch_dof`], [Runs the degree-of-freedom sample (@sec-check-dof).],
  [`cargo run -p swx-sketch --example centered_plate -- [<width> <height>]`], [Runs the centered-hole sample (@sec-centered). Defaults: 40 and 25.],
  [`cargo run -p swx-sketch --example slot_sketch`], [Runs the slot sample (@sec-slot).],
  [`cargo run -p swx-qa --example plate_sketch_plot -- <dir> [<W>x<H>]`], [Draws the sample sketch in three stages, as PNGs in `<dir>` (@sec-picture-sketch).],
  [`cargo run -p swx-qa --example constraint_plots -- <dir> [<W>x<H>]`], [Draws the centered-plate and slot sketches as PNGs in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example plate_with_hole -- <file.step>`], [Builds the plate and saves it (@ch-solids). The file defaults to `plate.step`.],
  [`cargo run -p swx-kernel --features occt --example part_topology`], [Counts the plate's faces, edges and vertices and lists their neighbours (@sec-topology).],
  [`cargo run -p swx-kernel --features occt --example plate_stages -- <dir>`], [Saves the block, the cylinder and the plate as three STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example extrude_plate -- <file.step>`], [Extrudes the plate from its outline (@sec-extrude).],
  [`cargo run -p swx-kernel --features occt --example extrude_slot -- <file.step>`], [Extrudes a slot three ways (@sec-extrude-direction).],
  [`cargo run -p swx-kernel --features occt --example extrude_modes -- <dir>`], [Joins, cuts and intersects extrudes with a block (@sec-extrude-modes). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example extrude_through_all -- <dir>`], [Cuts two holes through a block (@sec-through-all). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example extrude_history`], [Extrudes the plate with history and prints which face each piece of the outline became (@sec-extrude-history).],
  [`cargo run -p swx-kernel --features occt --example extrude_to_face -- <dir>`], [Extrudes up to and between the faces of a stepped block (@sec-extrude-to-face). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example revolve_bushing -- <dir>`], [Revolves a bushing and cuts a groove in it (@ch-revolve). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example fillet_chamfer -- <dir>`], [Fillets and chamfers the edges of a block (@ch-fillet). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example chamfer_sizes -- <dir>`], [Chamfers one edge of a block four ways (@sec-chamfer-sizes). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example boolean_history -- <out.step>`], [Cuts a groove with history and prints what became of each face (@sec-boolean-history).],
  [`cargo run -p swx-kernel --features occt --example shell_parts -- <dir>`], [Shells a block into a tray and a frame, and a cylinder into a cup (@ch-shell). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example shell_outward -- <dir>`], [Shells a block inward and outward, and a cylinder outward into a cup, and shows the errors (@sec-shell-outward). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example shell_walls -- <dir>`], [Shells a block inward, centered and outward, a cylinder centered, and a block with a thicker end wall and floor, and shows the errors (@sec-shell-centered, @sec-shell-varying). Two STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example shell_closed -- <dir>`], [Seals a hollow inside a block and a ball, shows the errors, and cuts both open for the picture (@sec-shell-closed). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example fillet_variable -- <dir>`], [Rounds one edge of a block from 2 mm to 8 mm (@sec-fillet-variable). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example fillet_faces -- <dir>`], [Rounds a block where its top meets its sides, and the top of a rib right across, and shows the errors (@sec-fillet-faces, @sec-fillet-full-round). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example hole_plate -- <dir>`], [Drills four holes in a plate (@ch-hole). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example hole_screw -- <dir>`], [Drills a countersunk hole and two tapped holes in a plate (@sec-hole-tapped). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --example thread_table`], [Prints the metric coarse thread table and looks up sizes by name (@sec-hole-tapped). Needs no OpenCascade.],
  [`cargo run -p swx-kernel --features occt --example draft_block -- <dir>`], [Drafts the sides of a block three ways (@ch-draft). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example draft_parting -- <dir>`], [Drafts the sides of a block away from a parting plane, by one angle and by a different angle on each side, and shows the errors (@sec-draft-parting). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example draft_fixed_edges -- <dir>`], [Drafts every side of a stepped part about its own bottom edge, compares it with a draft about one plane, and shows the errors (@sec-draft-fixed-edges). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example loft_sections -- <dir>`], [Lofts a square into a circle, and a vase through three circles, ruled and smooth (@ch-loft). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example sweep_pipe -- <dir>`], [Sweeps a circle and a rectangle along a bent path, and shows the errors, a too-tight bend among them (@ch-sweep). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example helical_spring -- <dir>`], [Winds a circle into a coil spring and a rectangle into a square ridge around a helix, and shows the errors (@sec-helix). STEP files in `<dir>`.],
  [`cargo run -p swx-io --example unpacked_document -- <dir>`], [Writes a part document folder `<dir>/plate.sltwx`, reads it back, and shows the errors (@sec-files). Needs no OpenCascade.],
  [`cargo run -p swx-io --example packed_document -- <dir>`], [Writes the same document as one file, `<dir>/plate.sltwx`, converts a folder to a file, and shows the errors (@sec-files-packed). Needs no OpenCascade.],
  [`cargo run -p swx-io --features occt --example export_part_stl -- <dir>`], [Saves a disc as `<dir>/disc.stl` (defaults), `<dir>/disc-coarse.stl` (1 mm) and `<dir>/disc-text.stl` (ASCII), and shows the deflection error (@sec-stl-export).],
  [`cargo run -p swx-qa --features occt --example stl_fineness -- <dir> [<W>x<H>]`], [Draws the disc's STL triangles at 1 mm and 0.01 mm as `<dir>/stl-coarse.png` and `<dir>/stl-fine.png`, default 900x700 (@fig-stl-fineness).],
  [`cargo run -p swx-io --example stl_mesh -- <dir>`], [Writes a four-triangle mesh as `<dir>/corner.stl` (ASCII) and `<dir>/corner-binary.stl`, and shows the errors (@sec-stl). Needs no OpenCascade.],
  [`cargo run -p swx-io --example glb_mesh -- <dir>`], [Writes the same mesh as `<dir>/corner.glb`, reads back its header and JSON, and shows the errors (@sec-glb). Needs no OpenCascade.],
  [`cargo run -p swx-io --example model_hash -- <dir>`], [Records a part's model hash, writes `<dir>/hashed.sltwx`, and checks the hash before and after an edit (@sec-files-hash). Needs no OpenCascade.],
  [`cargo run -p swx-io --example document_cache -- <dir>`], [Writes `<dir>/cached.sltwx` with a mesh in its cache, reads it back after an edit, a damaged file and a broken index, and shows the cache-path error (@sec-files-cache). Needs no OpenCascade.],
  [`cargo run -p swx-io --features occt --example import_step_part -- <dir>`], [Saves a block as `<dir>/block.step`, brings it into the part `<dir>/bracket.sltwx`, rebuilds it (`<dir>/rebuilt.step`), and shows the import and rebuild errors (@sec-files-import).],
  [`cargo run -p swx-io --features occt --example part_cache -- <dir>`], [Builds the cache of a part with two bodies, saves it as `<dir>/pinned-plate.sltwx`, loads each body back, and shows the errors (@sec-files-part-cache).],
  [`cargo run -p swx-kernel --features occt --example brep_text -- <file>`], [Writes the plate with a hole as BRep text in `<file>`, reads it back, and shows the errors (@sec-files-brep).],
  [`cargo build --release -p swx-io`], [Builds the `sltwx` command, at `target/release/sltwx` (@sec-ref-sltwx).],
  [`cargo run -p swx-kernel --example work_features`], [Builds work planes, axes and a point, and prints them (@sec-work). Needs no OpenCascade.],
  [`cargo run -p swx-kernel --features occt --example tilted_post -- <dir>`], [Stands a post at 30° on a plate, from a tilted work plane (@sec-work-use). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example work_on_part -- <dir>`], [Takes work features from a block's faces, edges and a corner, then uses two of them (@sec-work-part). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example work_midplane -- <dir>`], [Takes a midplane, a tangent plane and an edge midpoint from a shaft, and drills and cuts on them (@sec-work-between). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example multi_body -- <dir>`], [Drills two holes in one combine call with history, then splits the plate into two bodies (@sec-bodies). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example mirror_pattern -- <dir>`], [Mirrors half a bracket, patterns holes in a grid and round a flange, and shows the errors (@ch-pattern). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example pattern_options -- <dir>`], [Centers a grid and an arc of bolt holes on the original, skips a block of a vent grid, spaces bolt holes by the angle between them, and shows the errors (@sec-pattern-options). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example pattern_gaps -- <dir>`], [Leaves a gap in a ring of bolt holes and in a row of slots along a path, spaces slots 15 mm apart along the path, keeping their direction and following the path, and shows the errors (@sec-pattern-gaps). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example path_pattern -- <dir>`], [Patterns a slot along a path with a bend, keeping its direction and following the path, and shows the errors (@sec-pattern-path). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example split_body -- <dir>`], [Splits a clamp block into two jaws and a bracket into three pieces, divides a block's faces, and shows the errors (@sec-split). STEP files in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example split_by_face`], [Divides a block's faces with a cylinder's side and with the top of a shorter block, tries a face that misses, and shows the errors (@sec-split-by-face).],
  [`cargo run -p swx-kernel --features occt --example measure_part -- <dir>`], [Weighs an angle bracket in two materials and measures three distances, and shows the errors (@sec-measure). A STEP file in `<dir>`.],
  [`cargo run -p swx-kernel --features occt --example measure_features -- <dir>`], [Rounds and bevels the bracket, then measures its hole, round, angles, an edge and two faces, and shows the errors (@sec-measure). A STEP file in `<dir>`.],
  [`cargo run -p swx-core --example feature_history`], [Runs the history sample (@ch-history).],
  [`cargo run -p swx-core --example roll_back`], [Runs the roll-back sample (@sec-roll-back).],
  [`cargo run -p swx-core --example parameter_table`], [Runs the parameter-table sample (@sec-param-table).],
  [`cargo run -p swx-sketch --example driven_plate`], [Runs the bound-dimension sample (@sec-drive-sketch).],
  [`cargo run -p swx-core --example expressions`], [Runs the expression sample (@sec-expressions).],
  [`cargo run -p swx-core --example parameter_formulas`], [Runs the stored-formula sample (@sec-param-formulas).],
  [`cargo run -p swx-core --example parameter_cleanup`], [Changes parameters' units, deletes an unused one, and shows the errors (@sec-param-tidy).],
  [`cargo run -p swx-sketch --example inferred_sketch`], [Runs the inference sample (@sec-infer).],
  [`cargo run -p swx-qa --example inference_plots -- <dir> [<W>x<H>]`], [Draws the inference sketch as drawn and after inference, as PNGs in `<dir>`.],
)

#idx("occt feature")
The `occt` feature switches on OpenCascade. It is off by default, so a plain build needs only Rust.

== Geometry kernel operations <sec-ref-kernel>

#ref-table(
  columns: (auto, 1fr),
  header: ("Operation", "What it does and what it accepts"),
  [`make_box(corner, size)`], [A box with its lowest corner at `corner` and sides `size` = [x, y, z]. Sizes > 0.],
  [`make_cylinder(base, r, h)`], [A cylinder along +Z with its base circle centered at `base`. Radius and height > 0.],
  [`make_sphere(center, r)`], [A sphere. Radius > 0.],
  [`union(a, b)`, `cut(a, b)`, `intersect(a, b)`], [Boolean operations (@sec-feature). Inputs unchanged.],
  [`boolean_tracked(op, a, b)`], [The same solid as `union`, `cut` or `intersect` (by `op`), with an `OpHistory` (@sec-boolean-history). Same errors as the plain call.],
  [`combine(op, target, tools)`], [Applies `op` to `target` with each tool in `tools` in turn, the same as calling the Boolean once per tool (@sec-bodies). At least one tool; the target and every tool must hold a solid body (not a lone face). A result with no volume is `EmptyResult`. Inputs unchanged.],
  [`combine_tracked(op, target, tools)`], [The same solid as `combine`, with a `CombineHistory`. Same errors.],
  [`body_count(s)`], [The number of separate solid bodies in `s`. 0 for a lone face.],
  [`bodies(s)`], [Each solid body of `s` as its own shape, ordered by the lowest corner of its bounding box (x, then y, then z). Empty for a lone face. `s` unchanged.],
  [`mirror(s, plane)`], [The reflection of `s` across the plane through `plane.origin` with normal `plane.normal` (a `Workplane`; its `x_dir` isn't used) (@sec-mirror). A new shape; `s` unchanged. The origin finite; the normal finite and non-zero.],
  [`pattern_rectangular(s, dir1, count1, spacing1, dir2)`], [`count1` × `count2` copies of `s`, as a list (@sec-pattern-rect). Copy (i, j) is moved by i × `spacing1` along `dir1` and j × `spacing2` along `dir2`, the directions normalized; `dir2` is optional, given as `(direction, count2, spacing2)`. In rows: i outer, j inner; copy 0 is `s` unmoved. Counts ≥ 1; spacings finite (negative copies the other way); directions finite and non-zero. `s` unchanged.],
  [`pattern_rectangular_dirs(s, d1, d2)`], [As `pattern_rectangular`, with each direction a `PatternDirection` (`dir`, `count`, `spacing`, `midplane`); `d2` optional (@sec-pattern-options). In a direction of count c, copy i moves by k × `spacing`, with k = i, or with `midplane` k = i − ⌊(c − 1) ÷ 2⌋: the copies spread on both sides of `s`, the extra one on the positive side for an even count. `s` is always one of the copies. Same order and checks as `pattern_rectangular`. `s` unchanged.],
  [`pattern_rectangular_skip(s, d1, d2, skip)`], [As `pattern_rectangular_dirs`, without the copies named in `skip`, a list of `(i, j)` places (i along `d1`, j along `d2`, both from 0; j is 0 without `d2`). The rest keep their order. A place named twice counts once; an empty list skips nothing. Each place must be inside the pattern and not the original's. `s` unchanged.],
  [`pattern_circular(s, axis, count, total_angle)`], [`count` copies of `s` turned about `axis` by the right-hand rule, as a list (@sec-pattern-circ). A full turn (2π, within 10#super[−12]) spaces them by `total_angle` ÷ `count`; a smaller angle by `total_angle` ÷ (`count` − 1), so the last lands on it. Copy 0 is `s` unmoved. Count ≥ 1; `total_angle` in radians, in (0, 2π\]; the axis origin finite, its direction finite and non-zero. `s` unchanged.],
  [`pattern_circular_midplane(s, axis, count, total_angle)`], [As `pattern_circular`, with the same angle between copies, but centered on `s`: copy i turns by k × the step, k = i − ⌊(`count` − 1) ÷ 2⌋; the extra copy on the positive side for an even count (@sec-pattern-options). Same checks. `s` unchanged.],
  [`pattern_circular_skip(s, axis, count, total_angle, skip)`], [As `pattern_circular`, without the copies named in `skip`, a list of copy numbers k counted from 0 (@sec-pattern-gaps). The rest keep their places and order. Copy 0 (`s` unmoved) can't be skipped; each k below `count`; a copy named twice is skipped once; an empty `skip` gives `pattern_circular`. The checks of `pattern_circular` first. `s` unchanged.],
  [`pattern_circular_step(s, axis, count, step, midplane)`], [`count` copies of `s` turned about `axis` by the right-hand rule, `step` radians apart; copy i turns by k × `step`, k as for `pattern_rectangular_dirs` (@sec-pattern-options). A negative step turns the other way. Count ≥ 1; `step` finite and non-zero; (`count` − 1) × |`step`| below 2π (within 10#super[−12]); the axis as for `pattern_circular`. `s` unchanged.],
  [`pattern_circular_step_skip(s, axis, count, step, midplane, skip)`], [As `pattern_circular_step`, without the copies named in `skip`, copy numbers counted from 0 as `pattern_circular_step` lists them (@sec-pattern-gaps-all). The rest keep their places and order. The original can't be skipped: copy 0, or with `midplane` copy ⌊(`count` − 1) ÷ 2⌋. Each number below `count`; a copy named twice is skipped once; an empty `skip` gives `pattern_circular_step`. The checks of `pattern_circular_step` first. `s` unchanged.],
  [`pattern_path(s, plane, path, count)`], [`count` copies of `s` spread at equal distances along `path`, a chain of `Segment2` pieces on `plane`, checked as for `sweep` (@sec-pattern-path). Copy k is moved by the step from the path's start to the point k × L ÷ (`count` − 1) along it, L being the path's length; copy 0 is `s` unmoved and the last sits at the path's end. Moved only, not turned. Count ≥ 1. `s` unchanged.],
  [`pattern_path_aligned(s, plane, path, count)`], [As `pattern_path`, but each copy is also turned about `plane.normal`, through the path's start, by the angle the path has turned since its start. At a corner, a copy takes the direction of the piece that ends there. Same checks.],
  [`pattern_path_skip(s, plane, path, count, skip)`], [As `pattern_path`, without the copies named in `skip`, as for `pattern_circular_skip` (@sec-pattern-gaps). Same checks, then the skip checks. `s` unchanged.],
  [`pattern_path_aligned_skip(s, plane, path, count, skip)`], [As `pattern_path_aligned`, without the copies named in `skip`, as for `pattern_path_skip` (@sec-pattern-gaps-all). Same checks, then the skip checks. `s` unchanged.],
  [`pattern_path_spacing(s, plane, path, count, spacing)`], [As `pattern_path`, but copy k sits k × `spacing` along the path, so the copies stop where the count runs out (@sec-pattern-gaps). Moved only, not turned. The checks of `pattern_path`; `spacing` in millimeters, finite and > 0; (`count` − 1) × `spacing` no more than the path's length (within 10#super[−9]). `s` unchanged.],
  [`pattern_path_aligned_spacing(s, plane, path, count, spacing)`], [As `pattern_path_spacing`, with each copy turned as for `pattern_path_aligned`. At a corner, a copy takes the direction of the piece that ends there. Same checks. `s` unchanged.],
  [`pattern_path_spacing_skip(s, plane, path, count, spacing, skip)`], [As `pattern_path_spacing`, without the copies named in `skip`, as for `pattern_path_skip` (@sec-pattern-gaps-all). Same checks, then the skip checks. `s` unchanged.],
  [`pattern_path_aligned_spacing_skip(s, plane, path, count, spacing, skip)`], [As `pattern_path_aligned_spacing`, without the copies named in `skip`, as for `pattern_path_skip`. Same checks, then the skip checks. `s` unchanged.],
  [`split(s, plane)`], [The bodies of `s` cut by the plane through `plane.origin` with normal `plane.normal` (its `x_dir` isn't used) (@sec-split), as two lists: first the side the normal points to, then the other. Each list in `bodies` order; a side with nothing on it is empty. The origin finite; the normal finite and non-zero. `s` unchanged.],
  [`split_faces(s, plane)`], [`s` with every face the plane crosses divided along it (@sec-split): the same bodies, volume and area, more faces. A plane that crosses no face, or only touches an existing face or edge, changes nothing. Same checks as `split`; a shape with no solid is a kernel failure. `s` unchanged.],
  [`split_faces_by_face(s, tool, face)`], [`s` with every face that face `face` of `tool` crosses divided along it (@sec-split-by-face). The tool face isn't extended; a face it reaches only partway into stays whole. The same bodies, volume and area. `face` a face of `tool`, in range; a shape with no solid is a kernel failure. `s` and `tool` unchanged.],
  [`volume(s)`, `surface_area(s)`], [In mm³ and mm².],
  [`bounding_box(s)`], [The smallest box, aligned with the axes, that holds the solid: its `min` and `max` corners.],
  [`face_count(s)`], [The number of faces.],
  [`sub_shape_count(s, kind)`], [The number of faces, edges or vertices (`kind`), each shared one counted once. Their indices run from 0 to the count minus 1 (@sec-topology).],
  [`adjacent(s, of, kind)`], [The sub-shapes of `kind` that touch `of`, sorted by index, without repeats: going down, the edges or vertices of a face, or the vertices of an edge; going up, the faces or edges that contain `of`. `kind` must differ from `of.kind`, and `of.index` must be in range.],
  [`sub_shape_bounding_box(s, of)`], [The smallest axis-aligned box around one face, edge or vertex `of` of `s`, as for `bounding_box`. `of.index` must be in range.],
  [`mass_properties(s, density)`], [The `MassProperties` of the solids of `s` at one `density` (mass per mm³, in the mass unit you want back) (@sec-measure). Density finite and > 0, checked first; `s` must hold at least one solid body. `s` unchanged.],
  [`min_distance(a, a_sub, b, b_sub)`], [The shortest `Distance` between `a` and `b`, or between one face, edge or vertex of each (`Some(SubShape)`; `None` for the whole shape) (@sec-measure). 0 when they touch or overlap. `a` and `b` may be the same shape. When several pairs of points are equally close, which pair you get isn't set. Each index must be in range, checked first. Both unchanged.],
  [`angle(a, a_sub, b, b_sub)`], [The angle in radians between one sub-shape of `a` and one of `b` (@sec-measure). A flat face counts as its outward normal; a straight edge, or a cylindrical face, as its line (either direction). Two faces: the angle between their normals, 0 to π. Two lines: 0 to π/2. A face and a line, either order: the angle between the line and the face's plane, 0 (along it) to π/2 (straight through). `a` and `b` may be the same shape. A vertex, a curved edge, a face neither flat nor cylindrical, and an index out of range are refused. Both unchanged.],
  [`circle_of(s, sub)`], [The `Circle` of a circular edge (a full circle or an arc) or a cylindrical face of `s` (@sec-measure). For an edge: the circle's center, its plane's unit normal and its radius. For a face: the unit axis direction, the radius, and as center the point on the axis nearest the middle of the face's bounding box. Axes may point either way. A vertex, a non-circular edge, a non-cylindrical face and an index out of range are refused. `s` unchanged.],
  [`edge_length(s, edge)`], [The length of one edge, measured along it, in mm. `edge` must be an edge, in range, both checked first. `s` unchanged.],
  [`face_area(s, face)`], [The area of one face, in mm². `face` must be a face, in range, both checked first. `s` unchanged.],
  [`face_plane(s, face)`], [The plane of the flat face `face` of `s`: a point on it and its unit outward normal, pointing out of the solid (@sec-extrude-to-face). `face` must be a face, in range, and flat.],
  [`fillet(s, edges, radius)`], [Rounds every edge in `edges` with one radius (@ch-fillet). Radius > 0; the list not empty, edges only, each in range; an edge listed twice counts once. A radius that doesn't fit fails, and `s` is unchanged.],
  [`fillet_variable(s, edge, start, r_start, r_end)`], [Rounds one `edge` with a radius that changes evenly from `r_start` at the vertex `start` to `r_end` at the edge's other end (@sec-fillet-variable). Both radii > 0; `edge` an edge and `start` a vertex, each in range; `start` one of the edge's two vertices. The larger radius must fit as a constant fillet would, and the edge must not run smoothly into another; otherwise it fails, and `s` is unchanged.],
  [`fillet_faces(s, set1, set2, radius)`], [Rounds every edge shared by a face of `set1` and a face of `set2`, with one radius, exactly as `fillet` would on those edges (@sec-fillet-faces). Radius > 0; neither set empty; faces only, each in range; no face in both sets; a face listed twice counts once. Sets that share no edge are refused. A radius that doesn't fit fails, and `s` is unchanged.],
  [`fillet_full_round(s, side1, center, side2)`], [Replaces the flat face `center` with a half cylinder tangent to `side1`, `center` and `side2`, as on the top of a rib (@sec-fillet-full-round). The sides: flat, parallel, facing away from each other, a distance `w` apart; the radius is `w / 2`. `center`: flat, square to both sides, sharing an edge with each. The sides must reach at least `w / 2` below `center`. Three different faces, each in range. Only the block between the sides, from the round's axis up and over the length of `center`, changes. `s` is unchanged.],
  [`chamfer(s, edges, distance)`], [Bevels every edge in `edges`, set back `distance` along both of its faces. Same rules as `fillet`.],
  [`chamfer_asymmetric(s, edges, size)`], [Bevels every edge in `edges`, a list of `EdgeOnFace`, by one `ChamferSize` measured from each edge's reference face (@sec-chamfer-sizes). The list not empty; each edge an edge and each face a face, in range; each face one of the two that bound its edge; an edge listed once, or twice with the same face. A size that doesn't fit fails, and `s` is unchanged.],
  [`shell(s, open, thickness)`], [Hollows `s` into walls of one `thickness` (mm, > 0), grown inward so the outside size is unchanged, with the faces in `open` removed as openings (@ch-shell). The list not empty, faces only, each in range; a face listed twice counts once. A thickness that doesn't fit fails, and `s` is unchanged.],
  [`shell_toward(s, open, thickness, side)`], [As `shell`, with the wall on `side`: `ShellSide::Inside` is `shell`; `ShellSide::Outside` keeps the faces of `s` as the inside faces and grows the wall outward, so the size grows by `thickness` on every side that isn't open, with sharp corners (@sec-shell-outward); `ShellSide::Both` centers the wall on the faces, `thickness / 2` each way, so the size grows by `thickness / 2` on every side that isn't open and the open faces stay where they were, with sharp outside corners (@sec-shell-centered). Same checks as `shell`, on every side.],
  [`shell_varying(s, open, thickness, faces)`], [As `shell` (walls grow inward), but each `(face, thickness)` pair in `faces` gives that face its own wall thickness (mm, > 0); the other remaining faces get `thickness`. An empty `faces` is `shell` (@sec-shell-varying). Checked first: everything `shell` checks, then each entry a face, in range, not open, listed once, its thickness finite and > 0. A wall that doesn't fit fails, and `s` is unchanged.],
  [`shell_closed(s, thickness)`], [Hollows `s` with no opening: walls of one `thickness` (mm, > 0) grown inward from every face, round one sealed space inside (@sec-shell-closed). The outside is unchanged. `s` must contain a solid. A thickness that doesn't fit fails, and `s` is unchanged.],
  [`hole(s, at, kind, depth)`], [Drills a hole of `kind` and `depth` into `s` (@ch-hole). `at` is an `Axis`: its `origin` the hole's center on the start face, its `dir` pointing into the material. Depths are measured from `at.origin` along `dir`, to a flat bottom. A hole that removes nothing is refused; one that removes everything is `EmptyResult`. `s` is unchanged.],
  [`draft(s, faces, neutral, angle)`], [Tilts every face in `faces` by `angle` radians about the line where it crosses the neutral plane (@ch-draft). `neutral` is an `Axis`: a point on the neutral plane, and the pull direction, which is the plane's normal. A positive angle makes the solid smaller along the pull direction. The angle not zero and less than π/2 either way; the list not empty, faces only, each in range; a face listed twice counts once. A face the engine can't draft, such as one parallel to the neutral plane, fails, and `s` is unchanged.],
  [`draft_parting(s, faces, parting, angle)`], [Splits every face in `faces` where the parting plane crosses it, and tilts each piece by `angle` radians about its line on the plane, away from the plane on both sides (@sec-draft-parting). `parting` is an `Axis`: a point on the plane and its direction. A positive angle makes the solid smaller moving away from the plane. A face on one side only is drafted as `draft` would, leaning away from the plane. Same checks as `draft`. A face the engine can't draft, such as one lying in the plane, fails, and `s` is unchanged.],
  [`draft_parting_asymmetric(s, faces, parting, angle_front, angle_back)`], [As `draft_parting`, with `angle_front` on the side `parting.dir` points to and `angle_back` on the other (@sec-draft-parting). Each angle checked as `draft`'s is. Equal angles give `draft_parting`'s result.],
  [`draft_fixed_edges(s, faces, pull, angle)`], [Tilts each face by `angle` radians about its own fixed edge, which stays put (@sec-draft-fixed-edges). `faces` is a list of `(face, edge)` pairs; `pull` the pull direction. A positive angle makes the solid smaller along `pull`. Checked first: the list not empty; each pair a face and an edge, in range; a face listed once; each edge one of its face's edges, straight, and perpendicular to `pull`; `pull` finite and not zero; the angle as `draft`'s. A face the engine can't draft fails, and `s` is unchanged.],
  [`loft(sections, ruled)`], [A new solid through the flat `sections`, in the order given, capped with the first and last (@ch-loft). Each section a single flat face from `make_face`, without holes, on any plane; at least `MIN_LOFT_SECTIONS` (2). `ruled` true: straight surfaces between neighbors; false: one smooth surface through all. Sections the engine can't loft, such as two in the same place, fail. The sections are unchanged.],
  [`sweep(profile, plane, path)`], [A new solid made by moving the flat `profile` along the open `path`, a list of `Segment2` lines and arcs drawn on `plane` (@ch-sweep). The path runs from the first piece's start; each next piece must meet the end of the one before within `LOOP_GAP_TOLERANCE`, either way round. The path's start must lie on the profile's plane. The profile a single flat face without holes; no circles in the path. A sweep that encloses nothing is `EmptyResult`. Every arc of the path must have a radius larger than the profile's farthest point from the path's start, measured in the profile's plane; a tighter bend is refused. The profile is unchanged.],
  [`helical_sweep(profile, axis, pitch, turns)`], [A new solid made by moving the flat `profile` along a helix about `axis` (an `Axis`; its direction is normalized), rising `pitch` mm along the axis per turn, for `turns` turns (@sec-helix). Right-handed: counterclockwise seen from the tip of `axis.dir`. The helix starts at the profile, which stays in the plane through the axis as it turns. Pitch and turns finite and > 0 (turns needn't be whole). The profile a single flat face without holes; the axis in its plane (within `PERPENDICULAR_TOLERANCE` for the direction, `LOOP_GAP_TOLERANCE` for the point); the profile wholly on one side of the axis; its extent along the axis less than the pitch. Volume: turns × 2π × area × the distance of the profile's centroid from the axis, whatever the pitch. The profile is unchanged.],
  [`tessellate(s, deflection)`], [Breaks the surface into triangles, no farther than `deflection` (mm, > 0) from the true surface.],
  [`export_step(s, path)`], [Writes a STEP file in millimeters, replacing any existing file.],
  [`import_step(path)`], [Reads everything in a STEP file as one shape.],
  [`write_brep(s)`], [`s` as BRep text, OpenCascade's published text format (@sec-files-brep): exact geometry and topology, never a mesh, in mm. The same shape always gives the same text; tessellating `s` first doesn't change it.],
  [`read_brep(text)`], [The shape in BRep `text`, as written by `write_brep`. Empty text is `InvalidInput`; text that isn't BRep, or is cut short, is `Backend`.],
)

All positions must be finite numbers; all sizes finite and greater than zero.

#ref-table(
  columns: (auto, 1fr),
  header: ("Type", "Fields and rules"),
  [`TopoKind`], [`Face`, `Edge` or `Vertex`.],
  [`SubShape { kind, index }`], [One face, edge or vertex: the `index`-th of its `kind`, counted from 0. Valid only for the shape it came from; ask again after each operation.],
  [`EdgeOnFace { edge, face }`], [An edge, and the reference face an uneven chamfer measures its first size on: one of the two faces that meet at the edge.],
  [`ChamferSize::TwoDistances { d1, d2 }`], [`d1` on the reference face, `d2` on the other face. Both finite and > 0, in mm.],
  [`ChamferSize::DistanceAngle { distance, angle }`], [`distance` on the reference face, finite and > 0, in mm. `angle` between the reference face and the new face, in radians, strictly between 0 and π/2.],
  [`HoleKind::Simple { diameter }`], [A plain round hole. Diameter > 0, in mm.],
  [`HoleKind::Counterbore { diameter, cb_diameter, cb_depth }`], [A hole with a wider, flat-bottomed recess at its mouth. All > 0, in mm; `cb_diameter` larger than `diameter`.],
  [`HoleKind::Countersink { diameter, csk_diameter, csk_angle }`], [A hole with a cone-shaped recess at its mouth, from `csk_diameter` at the start point down to `diameter`. Diameters > 0, in mm; `csk_diameter` larger than `diameter`. `csk_angle` is the angle across the cone, in radians, strictly between 0 and π (π/2 is 90°). The cone is (`csk_diameter` − `diameter`) ÷ 2 ÷ tan(`csk_angle` ÷ 2) deep.],
  [`HoleKind::Tapped { thread }`], [A hole for a screw thread, drilled at the thread's tap-drill diameter. The thread itself isn't modeled. `thread` is a `MetricThread` (@sec-ref-threads).],
  [`HoleDepth::Blind(depth)`], [Stops `depth` mm from the start point, with a flat bottom. Depth > 0, and larger than a counterbore's `cb_depth` or a countersink's cone depth.],
  [`HoleDepth::ThroughAll`], [Through the whole solid, along the direction from the start point.],
  [`BooleanOp`], [`Union`, `Cut` or `Intersect`.],
  [`Circle`], [From `circle_of`: `center` (mm), `axis` (a unit vector along the circle's or cylinder's axis, of either sign) and `radius` (mm, > 0; the diameter is twice it).],
  [`MassProperties`], [`volume` (mm³) and `area` (mm²) of the solids; `mass` = density × volume; `center`, the center of mass (mm); `inertia`, the 3 × 3 inertia tensor about `center`, in the model's axes, in mass unit × mm²: Ixx = ∫ρ((y − cy)² + (z − cz)²) dV and so on round, Ixy = −∫ρ(x − cx)(y − cy) dV and so on (the usual sign; H. Goldstein, _Classical Mechanics_, §5.3); `principal`, the tensor's eigenvalues, smallest first.],
  [`Distance { value, on_a, on_b }`], [`value` ≥ 0, in mm; `on_a` a closest point on the first input and `on_b` on the second, with |`on_a` − `on_b`| = `value`.],
  [`principal_moments(m)`], [The eigenvalues of a symmetric 3 × 3 matrix, smallest first, by the cyclic Jacobi method (G. H. Golub and C. F. Van Loan, _Matrix Computations_, §8.5). Reads only the upper triangle. Works without OpenCascade.],
  [`CombineHistory { target, tools }`], [`target`: for each face of the target, in index order, the result's faces it became. `tools`: the same for each tool, in order. Each list sorted: one face if it lives on, several if split, none if deleted. Faces only.],
  [`OpHistory { modified, generated }`], [`modified`: one entry `(operand, face, images)` for each face of `a` (`Operand::A`), then of `b` (`Operand::B`), in index order. `images` are the result's faces it became, sorted: one if it lives on (perhaps trimmed), several if split, none if deleted. `generated` is empty for a Boolean. Faces only.],
)

== Thread sizes <sec-ref-threads>

#idx("thread")
`metric_coarse(name)` looks up a size by name, such as `"M6"`: an `M` (small or capital) and the size, with spaces around it ignored. It gives a `MetricThread { nominal, pitch }`, in mm. `designation()` gives its name back, `minor_diameter()` the inside of the thread's ridges (the diameter minus 1.082532 × the pitch, from the ISO basic profile), and `tap_drill_diameter()` the diameter minus the pitch. `METRIC_COARSE` is the whole table, smallest first. Pitches are the ISO metric coarse series (ISO 261).

#ref-table(
  columns: (1fr, 1fr, 1fr, 1fr, 1fr, 1fr, 1fr, 1fr),
  header: ("Size", "Pitch", "Minor", "Tap drill", "Size", "Pitch", "Minor", "Tap drill"),
  [M2], [0.40], [1.57], [1.60], [M6], [1.00], [4.92], [5.00],
  [M2.5], [0.45], [2.01], [2.05], [M8], [1.25], [6.65], [6.75],
  [M3], [0.50], [2.46], [2.50], [M10], [1.50], [8.38], [8.50],
  [M4], [0.70], [3.24], [3.30], [M12], [1.75], [10.11], [10.25],
  [M5], [0.80], [4.13], [4.20], [M16], [2.00], [13.83], [14.00],
  [], [], [], [], [M20], [2.50], [17.29], [17.50],
  [], [], [], [], [M24], [3.00], [20.75], [21.00],
)

All sizes in mm, as printed by `thread_table` (@sec-hole-tapped). Any other name is an error.

== Profiles, extrude and revolve <sec-ref-extrude>

`make_face(plane, outer, holes)` makes a flat face on `plane`, bounded by the `outer` loop, with each loop in `holes` cut out. `extrude(face, extent)` sweeps that face along the plane's normal into a new solid (@ch-extrude).

#ref-table(
  columns: (auto, 1fr),
  header: ("Type", "Fields and rules"),
  [`Workplane`], [`origin` (a point), `x_dir` (the plane's left–right direction) and `normal` (straight out of the plane). Both directions non-zero and at right angles; their length doesn't matter. A 2D point (u, v) sits at `origin + u·x_dir + v·(normal × x_dir)`.],
  [`Workplane::XY`, `::XZ`, `::YZ`], [Built-in planes through the origin, with normals +Z, −Y and +X (@sec-extrude-direction).],
  [`Segment2::Line { start, end }`], [A straight piece. Its ends must be apart.],
  [`Segment2::Arc { center, radius, start_angle, end_angle }`], [A circular arc, counterclockwise from `start_angle` to `end_angle`, in radians from the +u axis. Radius > 0; the two angles must give different end points.],
  [`Segment2::Circle { center, radius }`], [A full circle. Radius > 0. It must be the only piece of its loop.],
  [`ProfileLoop { segments }`], [Pieces in chain order, each meeting the next and the last meeting the first. Any piece may run backwards, and the loop may go either way round.],
  [`Extent::Distance(d)`], [`d` mm along the normal; negative goes the other way. Not zero.],
  [`Extent::Symmetric(l)`], [`l` mm in total, half on each side of the plane. Not zero.],
  [`Extent::ThroughAll(dir)`], [Through the whole target body (@sec-through-all). Only `extrude_feature` with `ExtrudeMode::Cut` accepts it; `extrude` refuses it.],
  [`ThroughDirection::Normal`, `::Reversed`, `::Both`], [Which way a through-all cut goes: along the normal, against it, or both ways.],
  [`Extent::FromTo(start, end)`], [From `start` mm to `end` mm along the normal, in either order. Both finite, and not equal.],
  [`Extent::ToFace(face)`], [From the workplane to the plane of `face`, a flat face of the target body parallel to the workplane, on either side of it (@sec-extrude-to-face). Only `extrude_feature` with join, cut or intersect accepts it.],
  [`Extent::BetweenFaces(a, b)`], [From the plane of face `a` to the plane of face `b`, both flat faces of the target body parallel to the workplane; the workplane's own position doesn't matter. Accepted as `ToFace`.],
  [`LOOP_GAP_TOLERANCE`], [1e-7 mm: the largest gap between two ends that still counts as joined. Ends that close are moved to meet exactly.],
  [`PERPENDICULAR_TOLERANCE`], [1e-9: how far from a right angle `x_dir` and `normal` may be.],
  [`PARALLEL_FACE_TOLERANCE`], [1e-9 radians: how far a face's normal may tilt from the workplane's normal, or its reverse, and still count as parallel.],
  [`FACE_DISTANCE_TOLERANCE`], [1e-7 mm: two planes closer than this count as one, so the extrude between them has no length and is refused.],
  [`REVOLVE_AXIS_TOLERANCE`], [1e-7 mm: how far a revolve's axis may be off the face's plane, and how far the face may reach past the axis, and still pass (@sec-revolve-mistakes).],
)

All numbers must be finite. A face is refused if a loop is empty, has no area, doesn't close, or crosses itself, or if a hole isn't wholly inside the outer loop. Every refusal is an error (@sec-errors), never a crash.

`make_face_tracked(plane, outer, holes)` and `extrude_tracked(face, extent)` do the same as `make_face` and `extrude`, and also say where each piece went (@sec-extrude-history). They take the same inputs and give the same errors; `extrude_tracked` refuses `Extent::ThroughAll`, `ToFace` and `BetweenFaces` as `extrude` does.

#ref-table(
  columns: (auto, 1fr),
  header: ("Returns", "What it holds"),
  [`make_face_tracked` → `(face, edges)`], [`edges[l][i]`: the edge of `face` made from piece `i` of loop `l`, with loop 0 the outer loop and loop 1 onward the holes in order. Pieces in the order you listed them, whichever way round the loop goes.],
  [`extrude_tracked` → `(solid, history)`], [The solid, as `extrude` makes it, and its `ExtrudeHistory`.],
  [`ExtrudeHistory::start_cap`], [The face the sweep starts from: the input face moved by the extent's start, a face of the solid. For a positive distance it is on the workplane; for a negative distance or a symmetric extent it isn't.],
  [`ExtrudeHistory::end_cap`], [The face where the sweep ends: the start cap moved by the length along the normal.],
  [`ExtrudeHistory::sides`], [One `(edge, face)` pair per edge of the input face, in edge index order: an edge of the input face, then the side face of the solid it swept.],
)

`extrude_feature(k, face, extent, mode, target)` extrudes `face` like `extrude`, then combines the result with `target` as `mode` says (@sec-extrude-modes). It returns a new solid; `target` is left unchanged.

#ref-table(
  columns: (auto, 1fr),
  header: ("Mode or value", "Result and rules"),
  [`ExtrudeMode::NewSolid`], [The extrusion alone. `target` is ignored and may be `None`.],
  [`ExtrudeMode::Join`], [Target ∪ extrusion. Needs a target.],
  [`ExtrudeMode::Cut`], [Target − extrusion. Needs a target.],
  [`ExtrudeMode::Intersect`], [Target ∩ extrusion. Needs a target.],
  [`EMPTY_VOLUME_TOLERANCE`], [1e-9 mm³: a result with less volume than this counts as empty and is refused with `EmptyResult`.],
)

A through-all extent with any mode but cut, a face extent with the new-solid mode, and a missing target, are checked first, before any geometry is made. A face extent is then turned into a plain one: `ToFace` into `Distance(d)`, `BetweenFaces` into `FromTo(d_a, d_b)`, where each `d` is the signed distance of a face's plane from the workplane along its normal, so a face behind the workplane gives a negative distance. A through-all cut is made a little longer than the distance from the outline to the far side of the target, measured from their bounding boxes. If it leaves the target's volume unchanged (within a relative 1e-9), it is refused as a miss. Errors from `extrude` and from the Boolean operations come through unchanged.

`revolve(face, axis, angle)` turns a face from `make_face` about `axis` by `angle` radians into a new solid (@ch-revolve). `revolve_feature(k, face, axis, angle, mode, target)` revolves it and combines the result with `target`, with the same modes and rules as `extrude_feature` (@sec-revolve-modes).

#ref-table(
  columns: (auto, 1fr),
  header: ("Type or value", "Fields and rules"),
  [`Axis { origin, dir }`], [The line through the point `origin` along `dir`. `origin` finite; `dir` finite and non-zero, any length (it is scaled to length 1).],
  [`angle`], [Radians, greater than 0 and at most 2π (a full turn; up to 1e-12 over 2π also counts as a full turn). A positive angle turns counterclockwise looking against `dir`, from its tip (right-hand rule).],
)

The axis and the angle are checked before any geometry is made. Then `revolve` checks the face against the axis: the face must be one flat face, the axis must lie in its plane, and the face must not have points on both sides of the axis. Each check allows `REVOLVE_AXIS_TOLERANCE`, 1e-7 mm; a face that touches the axis passes (@sec-revolve-mistakes).

== Work features <sec-ref-work>

Work planes are `Workplane` values and work axes `Axis` values (@sec-ref-extrude), so they go wherever those do. Work points are `Point3` values, `[x, y, z]` in mm. The calls in the first table need no OpenCascade (@sec-work); those in the second take work features from a part, and need it (@sec-work-part).

#ref-table(
  columns: (auto, 1fr),
  header: ("Call or value", "What it gives and what it accepts"),
  [`ORIGIN`], [The part origin, (0, 0, 0).],
  [`Axis::X`, `::Y`, `::Z`], [The origin axes: through the origin along +X, +Y and +Z.],
  [`plane.offset(distance)`], [The plane moved `distance` mm along its normal, keeping its directions. Any finite distance, negative included.],
  [`Workplane::through_points(p0, p1, p2)`], [The plane through three points: origin `p0`, `x_dir` towards `p1`, normal along (p1 − p0) × (p2 − p0). The points different and not in a line.],
  [`Workplane::from_point_normal(p, n)`], [The plane through `p` with normal `n`. Its `x_dir` is +X laid flat on the plane, or +Y if `n` is along X. `n` non-zero.],
  [`plane.angled(axis, angle)`], [The plane turned `angle` radians about `axis` (right-hand rule), origin included. The axis must lie in the plane. Any finite angle.],
  [`Axis::through_points(p, q)`], [The axis through `p` pointing towards `q`. The points different.],
  [`Axis::plane_intersection(a, b)`], [The line where two planes meet, along a.normal × b.normal, through its point nearest the origin. The planes not parallel.],
  [`plane_axis_intersection(plane, axis)`], [The point where the axis crosses the plane. The axis not parallel to the plane.],
  [`Workplane::midplane(a, b)`], [The plane halfway between two parallel planes, with `a`'s normal and `x_dir`; its origin is halfway from `a`'s origin to `b`. The planes parallel (they may face opposite ways); the same plane twice gives it back.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Kernel call", "What it gives and what it accepts"),
  [`work_plane_on_face(s, face)`], [The plane of the flat face `face` of `s`: normal the face's outward normal, origin the point of the plane nearest the part origin, `x_dir` as `from_point_normal` gives. `face` a face, in range, flat.],
  [`work_axis_on(s, of)`], [The line of a straight edge, or the center line of a cylindrical face, of `s`. `dir` a unit vector, either way along the line; origin the line's point nearest the part origin. `of` an edge or a face, in range; not a vertex, a curved edge or a face that isn't cylindrical.],
  [`vertex_point(s, vertex)`], [Where the vertex `vertex` of `s` is. `vertex` a vertex, in range.],
  [`work_plane_tangent(s, face, toward)`], [The plane that touches the cylindrical face `face` of `s` along one line, on the side `toward` points to (@sec-work-between). Only the part of `toward` square to the cylinder's axis counts; it becomes the normal. Origin the point of the plane nearest the part origin, `x_dir` as `from_point_normal` gives. `face` a face, in range, cylindrical; `toward` non-zero and not along the axis.],
  [`edge_midpoint(s, edge)`], [The point halfway along the edge `edge` of `s`, measured along the edge, so on a curved edge it lies on the curve. `edge` an edge, in range.],
)

Every input must be finite, and every refusal is `InvalidInput` (@sec-errors). The checks use `DATUM_TOLERANCE`, 1e-9: directions this close count as parallel, points this close (in mm) as the same, and an axis this close to a plane as lying in it.

== Sketch entities and constraints <sec-ref-sketch>

#ref-table(
  columns: (auto, 1fr),
  header: ("Entity", "Defined by"),
  [`Point`], [x, y.],
  [`Line`], [A start point and an end point.],
  [`Circle`], [A center point and a radius > 0.],
  [`Arc`], [A center, a radius > 0, and start and end angles in radians, running counter-clockwise; the end angle must be after the start. Solving can change all five; it keeps the arc's sweep more than 0 and at most one full turn.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Constraint", "Rule"),
  [`Coincident(p, q)`], [Points `p` and `q` are at the same place.],
  [`Horizontal(line)`], [The line's two ends are at the same height.],
  [`HorizontalPoints(p, q)`], [`p` and `q` are at the same height.],
  [`Vertical(line)`], [The line's two ends are directly above each other.],
  [`VerticalPoints(p, q)`], [`p` is directly above or below `q`.],
  [`Fixed { point, x, y }`], [The point stays at (x, y).],
  [`Distance { a, b, value }`], [Points `a` and `b` are `value` apart. Value > 0.],
  [`Radius { geom, value }`], [The circle or arc has this radius. Value > 0.],
  [`Diameter { geom, value }`], [The circle or arc has this diameter. Value > 0.],
  [`Parallel(l1, l2)`], [Lines `l1` and `l2` point the same way (or exactly opposite ways).],
  [`Perpendicular(l1, l2)`], [Lines `l1` and `l2` are at 90°.],
  [`Equal(g1, g2)`], [Two lines of equal length, or two circles or arcs of equal radius (any mix of circle and arc). A line and a circle can't be made equal.],
  [`Midpoint { point, line }`], [The point is halfway between the line's two ends.],
  [`Symmetric { a, b, line }`], [Points `a` and `b` are mirror images across the line: the middle of `a`–`b` lies on the line (or on its extension), and `a`–`b` is perpendicular to it.],
  [`Tangent(g1, g2)`], [A line and a circle or arc, in either order, touch: the distance from the center to the line (extended without end) equals the radius. Or two circles or arcs touch, from outside or inside.],
)

A point `p` is written `PointRef::Point(id)` for a point entity, `Start(id)` or `End(id)` for a line's ends, `Center(id)` for a circle's or arc's center, or `ArcStart(id)` or `ArcEnd(id)` for the point of an arc at its start or end angle. Every constraint that takes a point accepts all six.

#ref-table(
  columns: (auto, 1fr),
  header: ("Tangent detail", "How it is decided"),
  [Line and circle], [The circle stays on the side of the line its center was on when the constraint was added.],
  [Two circles], [Touching from outside (centers `r1 + r2` apart) or inside (`|r1 − r2|` apart), whichever the drawing was closer to when the constraint was added.],
  [Line end joined to arc end], [When a coincident joins one of the line's ends directly to one of the arc's ends, tangent means the line is square to the arc's radius at that shared point. This holds whichever of the two constraints is added first; a join made through a separate point entity is not recognized.],
  [Where they touch], [Otherwise anywhere along the line. Tangent alone doesn't say where a line stops; add other constraints for its ends.],
)

#idx("tangent")
Tangency uses the standard distance conditions for lines and circles; see A. Bowyer and J. Woodwark, _A Programmer's Geometry_, chapters 3 and 5.

== Solver settings and report

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Setting", "Meaning", "Default"),
  [`tolerance`], [Done when the remaining error is at most this.], [`1e-10`],
  [`max_iterations`], [Give up after this many attempts.], [`100`],
  [`initial_damping`], [How cautious the first steps are.], [`1e-6`],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Stop reason", "Meaning"),
  [`Converged`], [Every rule holds, within the tolerance. `converged` is `true`.],
  [`MaxIterations`], [The attempts ran out first.],
  [`Stagnated`], [No move makes it better: usually rules that conflict.],
  [`NonFinite`], [A value became infinite or not a number.],
)

#idx("Levenberg–Marquardt")
The solver uses the Levenberg–Marquardt method, a standard way to solve many equations at once; see J. Nocedal and S. J. Wright, _Numerical Optimization_, 2nd ed., chapter 10.

== Profiles <sec-ref-profile>

#idx("profile_report")
`swx_sketch::profile::profile_report(&sketch, &options)` finds the regions a sketch encloses and the pieces left open (@sec-profile). `profiles(&sketch, &options)` returns the regions alone. Point entities are ignored.

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Setting", "Meaning", "Default"),
  [`weld_tolerance`], [Ends of pieces closer than this count as one corner. `None` uses 0.000001 × the diagonal of the box around the sketch. Must be > 0 when given.], [`None`],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Result", "Meaning"),
  [`regions`], [Every region found. Each has an `outer` loop and a list of `holes`.],
  [`Region::area()`], [The region's area: the outer loop's area minus its holes', in mm².],
  [`Loop`], [The `edges` around it in order, each a piece's id and whether it is walked backwards (`reversed`), and its `signed_area`.],
  [`signed_area`], [Positive for an outer loop, which runs counter-clockwise; negative for a hole, which runs clockwise. Exact for arcs.],
  [`open_edges`], [Ids of the pieces in no loop: free-ended pieces, pieces that only link two loops, and pieces of zero length. Smallest id first.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Rule", "What happens"),
  [Circle], [A loop on its own. So is an arc that goes all the way round.],
  [Loop inside a loop], [Becomes a hole of the smallest loop around it. A loop inside that hole is a new region (an island), and so on, alternating.],
  [Pieces that cross, overlap or touch away from their ends], [An error, `SelfIntersecting`, naming the first two such pieces. No regions are returned.],
  [No closed loop], [No regions, and no error.],
)

#idx("doubly connected edge list")
Loops are found by walking around each corner in angle order, the standard method for the faces of a flat network of lines; see M. de Berg, O. Cheong, M. van Kreveld and M. Overmars, _Computational Geometry_, 3rd ed., §2.2. Areas use Green's theorem (J. Stewart, _Calculus_, 8th ed., §16.4).

== Degree-of-freedom report <sec-ref-dof>

#idx("analyze")
#idx("dof")
`sketch.dof(options)` checks a sketch as it is now (@sec-dof) and returns a `SketchDofReport`. Run it after `solve`. The lower-level `swx_sketch::dof::analyze(&sketch, sketch.params(), options)` returns the `DofReport` alone.

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Setting", "Meaning", "Default"),
  [`rank_tolerance`], [How independent an equation must be, compared with the largest, to count as a new rule rather than a repeat.], [`1e-9`],
  [`residual_tolerance`], [A sketch with a repeated rule is `Conflicting`, not `OverConstrained`, when its remaining error is more than this.], [`1e-8`],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Report field", "Meaning"),
  [`dof`], [Degrees of freedom left: the sketch's numbers minus its independent equations.],
  [`rank`], [The number of independent equations.],
  [`redundant`], [The numbers of the equations that repeat earlier ones, smallest first, counting from 0 in the order the constraints were added.],
  [`residual_norm`], [The remaining error: how far the rules are from being met, overall.],
  [`state`], [One of the states below.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("State", "When"),
  [`UnderConstrained`], [No repeated rule, and `dof` is more than 0.],
  [`FullyConstrained`], [No repeated rule, and `dof` is 0.],
  [`OverConstrained`], [At least one repeated rule, and every rule is met.],
  [`Conflicting`], [At least one repeated rule, and the remaining error is more than `residual_tolerance`.],
  [`NonFinite`], [A value is infinite or not a number. Nothing else was worked out.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("SketchDofReport field", "Meaning"),
  [`report`], [The `DofReport` above.],
  [`redundant_constraints`], [The constraints that own a repeated equation, as `ConstraintId`s, smallest first, each listed once. Of two rules that repeat each other, the one added later is listed.],
)

`sketch.constraint_of_row(n)` gives the constraint that made equation `n`, or `None` when there is no such equation.

#ref-table(
  columns: (auto, 1fr),
  header: ("Entity or constraint", "Numbers or equations"),
  [Point · Line · Circle · Arc], [2 · 4 · 3 · 5 numbers (degrees of freedom when free).],
  [Coincident · Fixed · Midpoint · Symmetric], [2 equations each.],
  [Every other constraint], [1 equation.],
)

#idx("Householder QR")
The count uses a Householder QR factorization, taking the equations in the order they were added; see G. H. Golub and C. F. Van Loan, _Matrix Computations_, 4th ed., §5.2.

== Inference <sec-ref-infer>

#idx("inference")
`swx_sketch::infer` suggests the constraints a newly added entity already almost satisfies (@sec-infer). `infer(&sketch, new, &options)` returns them and changes nothing. `add_inferred(&mut sketch, new, &options)` adds them in order, then solves, and returns the new constraint ids. Both fail if `new` doesn't exist or a setting is invalid.

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Setting", "Meaning", "Default"),
  [`point_tol`], [How close, in mm, two points must be to be joined, and how near a line or circle must come to touching to be made tangent. Finite and > 0.], [diagonal ÷ 1000],
  [`angle_tol_deg`], [How close, in degrees, a line must be to level, upright, parallel or perpendicular. Finite and > 0.], [1],
)

`InferOptions::for_sketch(&sketch)` gives the defaults for that sketch. The diagonal is that of the smallest axis-aligned box holding the whole sketch, with circles and arcs counted as full circles; for an empty sketch `point_tol` is 0.001. The suggestions come in this order:

#ref-table(
  columns: (auto, 1fr),
  header: ("Suggestion", "When"),
  [Coincident], [For each point of the new entity (a line's start, then end; a circle's center; an arc's center, start, then end), the nearest other point within `point_tol`, if any: a point, a line end, an arc end or a center. Ties go to the entity added first.],
  [Horizontal, vertical], [The new entity is a line within `angle_tol_deg` of level or upright.],
  [Parallel, perpendicular], [The new line is within `angle_tol_deg` of parallel or square to another line. At most one, the closest. When the new line got horizontal or vertical, lines that are themselves level or upright are skipped.],
  [Tangent], [A line whose distance to a circle's or arc's center is within `point_tol` of the radius (the line counted as endless); or two circles or arcs whose centers are within `point_tol` of touching, outside or inside. Circles with the same center are skipped.],
)

A constraint the sketch already holds, in either order, is never suggested, so inferring twice adds nothing. Inference never suggests a dimension.

#ref-table(
  columns: (auto, 1fr),
  header: ("Error from add_inferred", "Meaning"),
  [`Sketch`], [The entity doesn't exist, or a setting is not finite or not > 0. Nothing is added.],
  [`Solve`], [The solver could not start.],
  [`NotConverged`], [The constraints were added, but the solve did not finish; the geometry is the solver's best attempt.],
)

== History <sec-ref-history>

#idx("end-of-part marker")
A `swx_core::Document` keeps its features in history order, with the end-of-part marker between the active features and the rolled-back ones (@sec-history, @sec-roll-back). Each feature has a `FeatureId`, a number given when it is made: 0, 1, 2, … in the order of making, never reused or changed. Once a feature is inserted above others, a feature's number and its place in the history differ.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`add_feature(name, kind)`], [Inserts a feature at the end-of-part marker, moves the marker down past it, and returns its `FeatureId`. Fails if a parameter it uses doesn't exist, or a feature it uses isn't above the marker; then nothing changes.],
  [`history()`], [Every feature in history order, active or rolled back.],
  [`end_of_part()`], [The marker's position: how many features are above it, from 0 to the number of features. A new document has 0; while the marker is at the end, `add_feature` keeps it there.],
  [`active_features()`], [The features above the marker: the first `end_of_part()` features of `history()`.],
  [`set_end_of_part(pos)`], [Moves the marker so that `pos` features are above it, and returns the features that became active, in history order; they must be rebuilt. Rolling back, or staying in place, returns none. A `pos` past the number of features fails, and the marker stays.],
  [`dirty_after_feature_edit(id)`], [The active features to rebuild after feature `id` is edited, in history order: itself and every feature that uses it, directly or not. A rolled-back feature rebuilds nothing. Fails for an unknown `id`.],
  [`dirty_after_param_change(name)`], [See @sec-ref-params. Rolled-back features are never listed.],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Feature kind", "Uses"),
  [`FeatureKind::Sketch`], [nothing],
  [`FeatureKind::Extrude { profile, depth }`], [the sketch `profile`, and the parameter named `depth`],
  [`FeatureKind::Revolve { profile, angle_deg }`], [the sketch `profile`, and the parameter named `angle_deg`, in degrees],
)

== Parameters <sec-ref-params>

#idx("Document")
A `swx_core::Document` keeps its parameters in creation order (@sec-param-table). Every call that can fail leaves the table unchanged when it does.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`add_model_param(value, unit)`], [Makes a model parameter named `d<N>` and returns the name. `N` starts at 0 and only goes up; a name already taken is skipped.],
  [`add_user_param(name, value, unit)`], [Makes a user parameter. Fails if the name is invalid or taken.],
  [`rename_param(old, new)`], [Renames a parameter, every feature that uses it, and every formula that names it (whole names only: renaming `d1` leaves `d10` alone). The kind is kept. Renaming to the same name does nothing.],
  [`set_param_comment(name, comment)`], [Sets the comment. Fails if there is no such parameter.],
  [`set_param(name, value)`], [Sets the value and drops the parameter's formula, if it had one, then works out every formula that depends on it. If one of those fails, they keep their old values, with no error. An unknown name makes a user parameter with an empty unit; this name is not checked.],
  [`set_param_expr(name, text)`], [Gives the parameter a formula (@sec-ref-expr) and works out the whole table. The result is stored in the parameter's unit; a unitless result is taken in that unit. Fails if the parameter or a name in the formula is unknown, the formula doesn't parse or can't be worked out, its result is the wrong kind of quantity for the unit, or formulas would form a loop.],
  [`delete_param(name)`], [Deletes the user parameter `name` (@sec-param-tidy). Fails for a model parameter, and for one still named by another parameter's formula or read by a feature, active or rolled back; the message lists those, formulas first in table order, then features in history order.],
  [`set_param_unit(name, unit)`], [Shows the parameter in `unit`, keeping the quantity: a plain number is converted (25.4 `mm` becomes 1 `in`); a formula is kept and worked out in the new unit, and the rest of the table again. `unit` one of the seven in @sec-ref-expr, or empty; of the same kind as the old unit (length, angle or none).],
  [`evaluation_order()`], [Every parameter name, each after the parameters its formula names; ties keep creation order.],
  [`dirty_after_param_change(name)`], [The active features to rebuild when `name` changes, including those that use a parameter whose formula depends on it, directly or through other formulas.],
  [`param(name)`], [The value, or `None`.],
  [`parameters()`], [Every parameter, in creation order.],
  [`is_valid_param_name(name)`], [Whether a name is allowed.],
)

#ref-table(
  columns: (auto, 1fr, auto),
  header: ("Parameter field", "Meaning", "Allowed values"),
  [`name`], [Unique within the part. Case-sensitive.], [a letter or `_`, then letters, digits or `_` (ASCII)],
  [`kind`], [Where it came from.], [`Model`, `User`],
  [`value`], [The number; for a parameter with a formula, its latest result.], [any number],
  [`unit`], [Free text when the parameter is made; not checked. Formulas understand only the units in @sec-ref-expr. `set_param_unit` takes only those, or empty.], [any, may be empty],
  [`comment`], [A note for people.], [any; empty by default],
  [`expr`], [The formula as typed, or `None` for a plain number.], [`None` by default],
)

#idx("Kahn's algorithm")
The dependency order uses Kahn's algorithm, always taking the earliest-made parameter that is ready; see A. B. Kahn, "Topological sorting of large networks", _Communications of the ACM_ 5(11), 1962, and T. H. Cormen et al., _Introduction to Algorithms_, 3rd ed., §22.4.

A unit that is not one of the seven in @sec-ref-expr, including an empty one, counts as unitless when a formula reads or stores the parameter.

#idx("bind_dimension")
`swx_sketch::params` ties a sketch's dimensions to a document's parameters (@sec-drive-sketch). A sketch remembers each binding as a pair of constraint and parameter name; `sketch.bindings()` lists them in the order they were made.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`bind_dimension(sketch, doc, c)`], [Adds dimension `c` (a `Distance`, `Radius` or `Diameter`) to the sketch, and a model parameter with the same value and unit `mm` to the document; returns the constraint id and the parameter's name. A diameter's parameter holds the diameter. On error neither changes.],
  [`apply_params(sketch, doc)`], [Copies each bound parameter's current value into its dimension. Checks every value first, so on error nothing changes. Solve afterwards to move the geometry.],
  [`rename_bound(sketch, old, new)`], [Points the sketch's bindings from `old` to `new`; returns how many changed. Call it with every `doc.rename_param`.],
  [`sketch.set_dimension_value(id, value)`], [Changes one dimension's value directly. Value finite and > 0.],
)

== Expressions <sec-ref-expr>

#idx("expression")
`swx_core::expr` reads and works out expressions (@sec-expressions). `parse(text)` turns the text into an `Expr`; `eval(&expr, &resolve, default_length)` works it out, asking `resolve(name)` for each name's value. `expr.names()` lists the names an expression uses, each once, in first-use order. The result is a `Quantity`: a `value` in millimeters and radians and a `dim` (its powers of length and angle). `q.in_unit(unit)` converts the value for display. `default_length` is the unit for showing lengths; it doesn't change the result.

#ref-table(
  columns: (auto, 1fr),
  header: ("Part", "Rule"),
  [Numbers], [`5`, `2.5`, `.5`, `1e-3`. A bare number has no unit.],
  [Names], [A letter or `_`, then letters, digits or `_`, as for parameters.],
  [Operators], [`+ - * /`, unary `-`, and `( )`. `*` and `/` before `+` and `-`; left to right otherwise.],
  [Units], [Written straight after a number or a `)`: `5 mm`, `(2 + 3) mm`. After a name, a word is not a unit.],
  [`+` and `-`], [Both sides must have the same dimension: two lengths, two angles, or two bare numbers.],
  [`*` and `/`], [Any dimensions; they multiply or divide. A length times a length is an area.],
  [Limits], [At most 1024 pieces and 64 levels of brackets or minus signs.],
)

#ref-table(
  columns: (auto, auto, auto),
  header: ("Unit", "Measures", "Size"),
  [`mm`], [length], [1 mm],
  [`cm`], [length], [10 mm],
  [`m`], [length], [1000 mm],
  [`in`], [length], [25.4 mm],
  [`ft`], [length], [304.8 mm],
  [`deg`], [angle], [π/180 rad],
  [`rad`], [angle], [1 rad],
)

== File formats and units

#ref-table(
  columns: (auto, auto, 1fr),
  header: ("Format", "Read / write", "Notes"),
  [STEP (`.step`, `.stp`), ISO 10303-21], [Both], [Solids only. Written in millimeters; read in the file's own length unit and converted to millimeters (millimeters when it names none). Can be kept inside a part (@sec-files-import).],
  [STL (`.stl`), ASCII and binary], [Write], [A solid at a chosen deflection (@sec-stl-export), or your program's own mesh (@sec-stl); in millimeters (@sec-ref-stl).],
  [glTF 2.0 binary (`.glb`)], [Write], [Triangle meshes from your program's own mesh, in millimeters scaled to glTF's meters (@sec-glb, @sec-ref-glb), and a part's display mesh in its cache (@sec-files-part-cache).],
  [BRep text (`.brep`)], [Both], [One solid's exact shape, in millimeters, through the geometry engine (@sec-files-brep). For a document's cache (@sec-files-cache).],
  [PNG (`.png`)], [Write], [Pictures from `swx-qa render` and `swx-qa sketch`, and a part's `thumbnail.png` from `swx-qa thumbnail`.],
  [Saulitwerx document, unpacked form (a `.sltwx`, `.sltwxa` or `.sltwxd` folder)], [Both], [The manifest is checked in full; the model and properties are kept as JSON objects, not yet tied to a part; embedded files and the cache are kept byte for byte (@ch-files, @sec-ref-files).],
  [Saulitwerx document, packed form (one `.sltwx`, `.sltwxa` or `.sltwxd` file, a ZIP)], [Both], [The same files as the unpacked form, deflate-compressed; checked as for a folder, plus each entry's CRC-32 and size (@sec-files-packed, @sec-ref-files).],
)

#ref-table(
  columns: (auto, 1fr),
  header: ("Quantity", "Unit"),
  [Length], [millimeter (mm)],
  [Area, volume], [mm², mm³],
  [Angle], [degrees for feature parameters such as a revolve's sweep; radians for arc angles in sketches and for the geometry engine's `revolve` and `revolve_feature`],
)

== Document files <sec-ref-files>

`swx-io` reads and writes Saulitwerx documents (@ch-files). Every call returns a `FormatError` on failure; reading never panics.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`write_unpacked(dir, doc)`], [Writes `doc` to the folder `dir`, made if missing: `manifest.json`, `model.json`, and `properties.json` when `doc.properties` is `Some` (deleted when `None`); each of `doc.attachments` as `attachments/<name>`, deleting other files directly in `attachments/`; and with `doc.cache` `Some`, its files and `cache/index.json`, deleting other files in `cache/` and an unlisted `thumbnail.png` (with `None`, `cache/` and `thumbnail.png` are left alone). Other entries in `dir` are left alone. A part's set arrays are written sorted by `id` (rules below); `doc` itself isn't changed. Nothing is written when `dir`'s extension doesn't match the manifest's kind, the model or properties isn't a JSON object, a part's IDs break the rules, an attachment name isn't a plain file name, or a cache entry has a bad path or `model_hash`.],
  [`read_unpacked(dir)`], [Reads the `Document` in the folder `dir`. `manifest.json` and `model.json` required, `properties.json` optional; the files directly in `attachments/` go into `attachments`; `cache/index.json` and the files it lists go into `cache` (cache rules below); other entries not read. Checks the manifest, then the extension against its kind, then that the model is a JSON object and, for a part, its IDs, then the properties. Nothing is reordered.],
  [`write_sltwx(path, doc)`], [Writes `doc` to the single file `path` as a ZIP archive, replacing any file there: `manifest.json`, `model.json`, then `properties.json` when `doc.properties` is `Some`, then `attachments/<name>` in name order, then the cache's files in path order and `cache/index.json` last, each deflated (method 8), with the same text `write_unpacked` writes and every date set to 1980-01-01 00:00, so the same document always gives the same bytes. A part's sets are sorted as for `write_unpacked`. Nothing is written when `path`'s extension doesn't match the manifest's kind, the model or properties isn't a JSON object, or a part's IDs break the rules. No ZIP64: an entry over 4 GB is refused.],
  [`read_sltwx(path)`], [Reads the `Document` in the ZIP archive `path`. Entries may be stored (method 0) or deflated (method 8); each one needed is checked against its CRC-32 and uncompressed size. `manifest.json` and `model.json` required, `properties.json` optional; `attachments/<name>` and the cache read as for `read_unpacked`; other entries skipped. Then the same checks as `read_unpacked`. Not read: ZIP64, encrypted and multi-disk archives.],
  [`read_manifest(text)`], [Reads and checks the text of a `manifest.json` (rules below).],
  [`write_manifest(m)`], [The text of a `manifest.json` for `m`, in canonical form, extra fields included, `model_hash` left out when `None`.],
  [`model_hash(v)`], [`sha256:` and the 64 lowercase hexadecimal digits of the SHA-256 of `v`'s canonical JSON, for `v` exactly as given (@sec-files-hash).],
  [`sha256(bytes)`], [The 32-byte SHA-256 digest of `bytes` (FIPS 180-4).],
  [`Document::refresh_model_hash()`], [Sets `manifest.model_hash` to the hash of the `model.json` the writers write: after a part's sets are sorted by `id`. A part whose IDs break the rules is hashed as given.],
  [`Document::cache_is_fresh(recorded)`], [`true` only when `recorded` equals the hash `refresh_model_hash` would record; a cache stamped with it still matches the model. Any other text, malformed or not, gives `false`.],
  [`to_canonical_json(v)`], [Any JSON-representable value as canonical JSON: names in byte order at every level, 2-space indent, one member or element per line, `": "` after each name, `{}` and `[]` for empty ones, other characters kept as UTF-8, one newline at the end. The same value always gives the same text.],
  [`Document::fresh_cache_file(path)`], [The bytes of the cache file `path`, such as `"cache/display.glb"`, when the document's cache holds it and its `model_hash` passes `cache_is_fresh`; otherwise `None` (@sec-files-cache).],
  [`build_part_cache(kernel, doc, bodies, deflection_mm)`], [Needs the `occt` feature. Fills `doc.cache` from a part's `bodies`, a list of `(body ID, shape)`: `cache/body-<id>.brep` for each (from `write_brep`), and `cache/display.glb`, every body tessellated at `deflection_mm` and merged into one mesh (from `write_glb`) (@sec-files-part-cache). Each entry gets the hash `refresh_model_hash` records. Entries at those paths are replaced; others are kept. The deflection must be finite and > 0, and every ID make a valid cache path (not empty, no `/` or `\`); both are checked before the kernel is called. On any error `doc` is unchanged.],
  [`load_body(kernel, doc, body_id)`], [Needs the `occt` feature. The shape in `cache/body-<body_id>.brep` while it is fresh and reads back as BRep; `None` when it is missing, stale or unreadable, never an error.],
  [`DISPLAY_DEFLECTION_MM`], [0.05: the deflection, in mm, to pass to `build_part_cache` for a mesh that looks smooth on screen.],
  [`PartCacheError`], [`InvalidDeflection(value)`, `InvalidBodyId(id)`, `Kernel(KernelError)`, `Mesh(GlbError)` (@sec-errors).],
  [`embed_step(kernel, doc, path)`], [Brings the STEP file `path` into the part `doc` and returns its `ImportStepFeature` (@sec-files-import). The file must start `ISO-10303-21;` and the geometry engine must read it as a shape with volume. Its bytes go into `attachments` as `<id>.step`; `model.json` gets an `import_step` feature named `Imported<N>` (the lowest `N` not taken) after `end_of_part` (which moves to it) or at the end, and a body named after the file without its extension. On any error `doc` is unchanged. Returns a `StepImportError`.],
  [`rebuild_imported(kernel, doc, id)`], [The shape of the `import_step` feature `id`, read from its embedded copy after checking the copy's SHA-256. Returns a `StepImportError`.],
  [`Document`], [`manifest` (a `Manifest`), `model` (a JSON object), `properties` (`Option`, a JSON object), `attachments` (file name → bytes, for `attachments/<name>`), `cache` (`Option<Cache>`).],
  [`Cache`, `CacheEntry`], [`Cache::entries`: container path → `CacheEntry { model_hash, bytes }`. A path is `thumbnail.png` or `cache/<name>`, `<name>` a plain file name other than `index.json`; `model_hash` is `sha256:` and 64 lowercase hexadecimal digits.],
  [`ImportStepFeature`], [`id`, `name`, `attachment` (`attachments/<id>.step`), `sha256`, `original_name` (file name only, for show), `suppressed`. In `model.json`: `type` `"import_step"` (`IMPORT_STEP`), `op` `"new_solid"`, and `attachment`, `sha256` and `original_name` under `source`.],
  [`DocumentKind`], [`Part` (`"part"`, `.sltwx`), `Assembly` (`"assembly"`, `.sltwxa`), `Drawing` (`"drawing"`, `.sltwxd`). `as_str()` gives the name.],
)

#ref-table(
  columns: (auto, auto, 1fr),
  header: ("Manifest field", "Required", "Allowed values"),
  [`format`], [Yes], [`"sltwx"`.],
  [`format_version`], [Yes], [`MAJOR.MINOR.PATCH` in decimal digits. Major must be 0; any minor or patch is read.],
  [`kind`], [Yes], [`"part"`, `"assembly"` or `"drawing"`.],
  [`document_id`], [Yes], [A UUID in 8-4-4-4-12 hexadecimal form, either case. Fixed for the document's life.],
  [`units`], [Yes], [An object with `length`, `angle` and `mass` unit names (text, such as `"mm"`, `"deg"`, `"kg"`); other names kept in `Units::extra`.],
  [`created_by`, `saved_by`], [Yes], [Text: the program and version that made, and last saved, the document.],
  [`model_hash`], [No], [`sha256:` and 64 lowercase hexadecimal digits: the hash of the canonical `model.json`. Left out when `None`.],
  [Any other field], [No], [Kept in `Manifest::extra` and written back unchanged.],
)

The same rules, as a JSON Schema (draft 2020-12) for format version 0.1: `docs/specs/schema/manifest-0.1.json`. A part's `model.json` has one too: `docs/specs/schema/model-part-0.1.json` (@sec-files-rules).

#block(breakable: false)[
#ref-table(
  columns: (1.3fr, 1fr),
  header: ("Cache rule", "What happens"),
  [No `cache/index.json`, or it isn't JSON, isn't an object, has a `cache_format` other than `1`, or its `entries` isn't a list], [`cache` is `None`. Never an error.],
  [An entry with a bad `path`, `model_hash` or `sha256`], [That entry is dropped.],
  [A listed file that is missing, or whose bytes don't match its `sha256`], [That entry is dropped.],
  [A file in `cache/` the index doesn't list], [Not read.],
  [An entry whose `model_hash` isn't the model's current hash], [Kept in `cache`, but `fresh_cache_file` gives `None`: it is stale.],
  [Writing], [`cache/index.json` is written from `cache`: `cache_format` 1, then `entries` sorted by `path`, each with its `model_hash`, `path` and the `sha256` of its bytes. Freshness isn't checked.],
)
]

#block(breakable: false)[
#ref-table(
  columns: (auto, auto, 1fr),
  header: ("ID array of a part", "Order on write", "Rule"),
  [`sketches`], [Sorted by `id`], [Each element an object with a non-empty string `id`, unique in the array.],
  [`sketches[i].entities`], [Sorted by `id`], [The same, within each sketch.],
  [`sketches[i].constraints`], [Sorted by `id`], [The same, within each sketch.],
  [`features`], [Kept as given], [The same. The order is the history.],
  [`bodies`], [Sorted by `id`], [The same.],
)
]

An absent array passes; one that isn't an array is `InvalidField` (`must be an array`). Sorting is by the `id` text in byte order, the order names are written in. IDs need be unique only within their own array. Only parts are checked; assemblies and drawings aren't yet.

`FormatError` kinds: `Json` (not valid JSON; the message names the file), `MissingField` (a required field), `InvalidField` (a wrong value or type, or a model or properties that isn't an object), `UnsupportedVersion` (major version not 0), `Io` (a file or folder can't be read, written or removed, or isn't a folder), `MissingFile` (`manifest.json` or `model.json`), `ExtensionMismatch` (folder or file name and kind disagree; holds `form`, `extension` and `kind`), `MalformedArchive` (not a ZIP, cut short, a truncated or inconsistent entry, corrupt compressed data, or ZIP64, encryption or several disks), `UnsupportedMethod` (an entry compressed other than stored or deflate; names the entry and the method number), `CrcMismatch` (an entry fails its CRC-32 check; names the entry), `InvalidId` (an element of a part's ID array without a non-empty string `id`; holds `array`, the array's path such as `"sketches[0].constraints"`, and `index`), `DuplicateId` (an `id` used twice in one array; holds `array` and `id`). The messages are in @sec-errors.

`DocumentForm` says which form a path names, so the message can name it: `Folder` (the unpacked form) or `File` (the packed form). `as_str` gives the word the message uses, `"folder"` or `"file"`.

== STL files <sec-ref-stl>

`export_stl(kernel, shape, path, options)` saves a solid as an STL file in one step (@sec-stl-export). It checks the deflection first, so a bad one makes no file; then tessellates `shape` with `kernel` at that deflection, builds the whole file in memory with the writers below, and writes it to `path`, replacing any file there. In ASCII, the solid is named after the file, without its extension. It needs the `occt` feature of `swx-io` for a real solid.

#ref-table(
  columns: (auto, auto, 1fr),
  header: ("Option", "Default", "Allowed values"),
  [`StlOptions::deflection_mm`], [0.01], [How far, in mm, a triangle may stray from the true surface. Finite and > 0; smaller gives more triangles.],
  [`StlOptions::format`], [`Binary`], [`StlFormat::Binary` or `StlFormat::Ascii`.],
)

`swx_io::stl` also writes a triangle mesh of your own as STL (@sec-stl). A mesh is `positions`, a list of `[f32; 3]` corners in millimeters, and `indices`, a list of `u32` corner numbers, three per triangle, counterclockwise as seen from outside. Each facet's normal is worked out from its corners in that order: the unit vector along (b − a) × (c − a), or 0 0 0 for a triangle with no area. The whole mesh is checked before the first byte is written.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`write_stl_binary(positions, indices, out)`], [Writes binary STL to `out` (any `Write`): a fixed 80-byte header that doesn't start with `solid` and holds no date, the triangle count as a little-endian `u32`, then 50 bytes per triangle (normal and three corners as little-endian `f32`, and a `u16` 0). Exactly 84 + 50 × triangles bytes; the same mesh always gives the same bytes.],
  [`write_stl_ascii(name, positions, indices, out)`], [Writes ASCII STL: `solid <name>`, then per triangle `facet normal`, `outer loop`, three `vertex` lines, `endloop`, `endfacet`, then `endsolid <name>`. Numbers in e notation, the shortest form that reads back to the same `f32` (`1e1`, `-2.5e-1`). Control and non-ASCII characters in `name` become `_`; an empty name gives `solid` and `endsolid` alone.],
)

`StlError` kinds: `IndexCountNotMultipleOf3` (holds the count), `IndexOutOfRange` (holds `index` and `vertex_count`), `NonFiniteCoordinate` (holds `vertex`), `TooManyTriangles` (binary only: more than a `u32` can count; holds the count), `Io` (writing to `out` failed; holds the message), and from `export_stl` only `InvalidDeflection` (holds the value) and `Kernel` (the shape couldn't be tessellated; holds the `KernelError`). The messages are in @sec-errors.

== glTF files <sec-ref-glb>

`swx_io::glb` writes a triangle mesh as binary glTF 2.0, a GLB file (@sec-glb). The mesh is the same `positions` and `indices` as for STL (@sec-ref-stl). The whole mesh is checked before the first byte is written, and the same mesh always gives the same bytes.

#ref-table(
  columns: (auto, 1fr),
  header: ("Call", "What it does"),
  [`write_glb(positions, indices, out)`], [Writes a GLB file to `out` (any `Write`): a 12-byte header (`glTF`, version 2, total length), a JSON chunk padded with spaces to a multiple of 4 bytes, and a BIN chunk padded with zeros, holding the corners (three `f32` each) then the corner numbers (one `u32` each), all little-endian. The JSON describes one scene with one node, scaled by 0.001 (millimeters to meters), one mesh with one triangle list, a `POSITION` accessor with the exact `min` and `max` of the corners, and an index accessor. `asset.generator` is `"Saulitwerx"`. No normals, colors or materials.],
)

`GlbError` kinds: `IndexCountNotMultipleOf3` (holds the count), `IndexOutOfRange` (holds `index` and `vertex_count`), `NonFiniteCoordinate` (holds `vertex`), `EmptyMesh` (no triangles), `TooLarge` (the file would pass the 4 294 967 295 bytes the header can count; holds the length), `Io` (writing to `out` failed; holds the message). The messages are in @sec-errors.

== Keyboard and mouse

There are no keyboard or mouse controls yet, because there is no app window. They arrive with the desktop app and will be listed here.
