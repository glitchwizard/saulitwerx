#import "../template.typ": *

= Parameters and history <ch-history>

#for-developers[This chapter uses the document model, `swx-core`, and the sketcher, `swx-sketch`, from Rust. It needs no OpenCascade.]

The document model holds what makes a part parametric: its named parameters and its ordered list of features (@sec-parameter, @sec-history). It doesn't make geometry itself. Its job is to keep the history valid and to work out what must be rebuilt after a change.

== See what a change rebuilds

#task-intro(
  goal: [Build a four-feature history and ask which features a change affects.],
  needs: [Saulitwerx built (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-core --example feature_history")
  #term-block(label: "Output", "history:\n  0  Sketch1\n  1  Extrude1\n  2  Sketch2\n  3  Revolve1\nchange thickness -> rebuild Extrude1\nedit Sketch2     -> rebuild Sketch2, Revolve1\nadd Extrude2 with depth `height` -> error: unknown parameter `height`")],
  [Read the history. It is the table in @sec-history: two sketches, an extrude that uses `thickness`, and a revolve that uses `sweep`.],
  [Read the two rebuild lines. Changing `thickness` touches only Extrude1, the one feature that uses it. Editing Sketch2 rebuilds Sketch2 and Revolve1, which consumes it; Sketch1 and Extrude1 are left alone.],
  [Read the last line. A feature may use only parameters that exist, so adding an extrude whose depth is `height` is refused.],
)

#result[You saw Saulitwerx decide, from the history alone, the smallest set of features a change needs rebuilt.]

== How the sample is built

The program is `crates/swx-core/examples/feature_history.rs`. A `Document` holds parameters and features:

```rust
let mut doc = Document::new();
doc.set_param("thickness", 5.0);
let plate_sketch = doc.add_feature("Sketch1", FeatureKind::Sketch)?;
doc.add_feature("Extrude1", FeatureKind::Extrude {
    profile: plate_sketch,
    depth: "thickness".into(),
})?;
```

Then two questions give the rebuild lists, in history order:

```rust
doc.dirty_after_param_change("thickness");   // [Extrude1]
doc.dirty_after_feature_edit(pin_sketch)?;    // [Sketch2, Revolve1]
```

#idx("rebuild")
The features that need rebuilding are called #term[dirty]. Today's feature kinds are `Sketch`, `Extrude` (with a depth parameter) and `Revolve` (with an angle parameter, in degrees). They are records in the history only; making their geometry comes with the part features on the roadmap.

== Roll back and insert a feature <sec-roll-back>

#idx("end-of-part marker")
New features go at the end of the history. Sometimes a new feature belongs earlier: a boss that later features should build on, say, or a cut that should happen before the edges are rounded. Instead of rebuilding the part, you move the history's #term[end-of-part marker] up, above the features that should come after the new one. This is called #term[rolling back]. The features below the marker are kept but not used: the part is built as if they weren't there. While the history is rolled back, new features go in at the marker, and the marker moves down past each one. Move the marker back to the end, and the rolled-back features return, built on top of what you inserted.

The marker's position is a number: how many features are above it. In a history of four features, 4 means the end (nothing rolled back), and 2 means the last two are rolled back.

#task-intro(
  goal: [Roll a four-feature history back, insert two features above the rolled-back ones, and roll forward again.],
  needs: [Saulitwerx built (@ch-install). OpenCascade is not needed.],
  time: [5 minutes.],
)

#steps(
  [#block(breakable: false)[Run the sample:
  #term-block("cargo run -p swx-core --example roll_back")
  #term-block(label: "Output", "history:\n  0  Sketch1\n  1  Extrude1\n  2  Sketch2\n  3  Revolve1\n  -- end of part --\nroll back to 2 -> rebuild nothing\nrolled back:\n  0  Sketch1\n  1  Extrude1\n  -- end of part --\n  2  Sketch2\n  3  Revolve1\nchange sweep -> rebuild nothing\nafter inserting Sketch3 and Extrude2:\n  0  Sketch1\n  1  Extrude1\n  2  Sketch3\n  3  Extrude2\n  -- end of part --\n  4  Sketch2\n  5  Revolve1\nadd Extrude3 from Sketch2 -> error: feature 6 references\n    feature 2 which is not earlier in the history\nroll forward to 6 -> rebuild Sketch2, Revolve1\nedit Sketch1 -> rebuild Sketch1, Extrude1\nroll forward to 9 -> error: end-of-part position 9 is past the end of the history (6 features)")
  One long error line is wrapped here to fit the page.]],
  [Read the first history. It is the four features of @sec-history, with the marker at the end.],
  [Read `roll back to 2`. The marker now sits after Extrude1, and Sketch2 and Revolve1 are rolled back. Rolling back rebuilds nothing: the part simply stops at Extrude1.],
  [Read `change sweep`. Revolve1 uses `sweep`, but while it is rolled back, changing `sweep` rebuilds nothing.],
  [Read the third history. Sketch3 and Extrude2 went in at the marker, above Sketch2 and Revolve1, and the marker moved down past them.],
  [Read the `Extrude3` line. A new feature can use only features above the marker, so an extrude of the rolled-back Sketch2 is refused, and the history is unchanged. The numbers in the message are the features' numbers, given when they were made (@sec-ref-history), not their places in the list: Sketch2 is feature 2, now in place 4.],
  [Read `roll forward to 6`. With the marker back at the end, Sketch2 and Revolve1 return, and they must be rebuilt, now on top of Extrude2.],
  [Read the last line. The history has six features, so the marker can't go to 9. It stays where it was.],
)

#result[Two features inserted in the middle of a history, without touching the features after them.]

=== How the sample is built

#block(breakable: false)[
The program is `crates/swx-core/examples/roll_back.rs`. Two calls move the marker and read it:

```rust
doc.set_end_of_part(2)?;        // roll back: 2 features above the marker
doc.end_of_part();              // 2
doc.active_features();          // the features above the marker
let back = doc.history().len();
let rebuild = doc.set_end_of_part(back)?;   // [Sketch2, Revolve1]
```
]

`add_feature` needs no change: it always inserts at the marker. `history()` still lists every feature, rolled back or not; `active_features()` lists only those above the marker. `set_end_of_part` returns the features that came back and must be rebuilt, which is nothing when you roll back.

#caution(title: [Places and numbers])[A feature's number never changes, but its place in the history does when a feature is inserted above it. To find a feature by its number, search the history for it, as the sample's `names` helper does; don't use the number as a place in the list.]

== Name and rename parameters <sec-param-table>

Every part keeps its parameters in one #idx("parameter table")parameter table. Each row has a name, a value, a unit and an optional comment, and says where the parameter came from. A #term[model parameter] belongs to a dimension and gets the next free name in the series `d0`, `d1`, `d2`, … A #term[user parameter] is one you create yourself, with a name you choose, for a value you want to reuse or change in one place.

Names like `d0` are quick to make but say nothing. Renaming `d0` to `thickness` makes the part easier to read, and every feature that uses it follows the new name, so nothing breaks.

#task-intro(
  goal: [Build a small parameter table, rename a parameter a feature uses, and see which names are refused.],
  needs: [Saulitwerx built (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-core --example parameter_table")
  #term-block(label: "Output", "model parameters: d0, d1, d2\nafter renaming d0 to thickness:\n  name       kind   value  unit  comment\n  thickness  model      5  mm\n  d1         model     40  mm\n  d2         model     10  mm\n  clearance  user     0.2  mm    gap around the pin\nExtrude1 depth reads `thickness`\nnext model parameter: d3\nadd `2nd_hole` -> error: invalid parameter name `2nd_hole`: must start with a letter or `_` and contain only letters, digits and `_`\nrename d1 to thickness -> error: a parameter named `thickness` already exists")],
  [Read the first line. Three dimensions of a plate (its thickness, width and hole size) were given the model names `d0`, `d1` and `d2`, in the order they were made.],
  [Read the table. `d0` is now called `thickness`; it is still a model parameter. `clearance` is a user parameter, with a comment saying what it is for. The rows stay in the order they were made.],
  [Read the line about Extrude1. The extrude was made with depth `d0`. After the rename it reads `thickness`, with no change to the extrude itself.],
  [Read `next model parameter: d3`. The name `d0` became free when it was renamed, but it is not handed out again. A model name always means one parameter, for the life of the part.],
  [Read the last two lines. A name may not start with a digit, and two parameters may not share a name. In both cases the table is left as it was.],
)

#result[You have a parameter table with meaningful names, and a feature that kept working through a rename.]

#tip(title: [Name what you will change])[Rename the parameters you expect to edit later, such as a thickness or a hole size. Leave the rest as `d0`, `d1`, …]

=== How the sample is built

The program is `crates/swx-core/examples/parameter_table.rs`. Each call works on the document:

```rust
let depth = doc.add_model_param(5.0, "mm");        // "d0"
doc.add_user_param("clearance", 0.2, "mm")?;
doc.set_param_comment("clearance", "gap around the pin")?;
doc.rename_param(&depth, "thickness")?;
for p in doc.parameters() { /* name, kind, value, unit, comment */ }
```

The unit is free text, such as `"mm"` or `"deg"`, and may be empty; Saulitwerx doesn't check it yet. `set_param`, used in the history sample above, changes a parameter's value; given a new name, it makes a user parameter with no unit. @sec-ref-params lists every call.

A parameter can also hold a formula instead of a plain number, so that it follows other parameters (@sec-param-formulas).

== Drive a sketch with parameters <sec-drive-sketch>

A sketch dimension can be tied to a parameter, so the parameter table becomes the place where you change the part's sizes. Each tied dimension makes its own model parameter, `d0`, `d1`, … in the order you add them. Change the parameter, and the dimension follows the next time you apply the table and solve. The tie is called a #term[binding].

#task-intro(
  goal: [Bind a rectangle's width and height to parameters, rename one, change it, and see the sketch follow.],
  needs: [Saulitwerx built (@ch-install). OpenCascade is not needed.],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-sketch --example driven_plate")
  #term-block(label: "Output", "dimension 40 mm -> parameter d0\ndimension 25 mm -> parameter d1\nsolved: 40.00 × 25.00 mm\nrenamed d0 to width (1 dimension follows)\nwidth = 60: 60.00 × 25.00 mm\nrename d1 without rename_bound -> error: a sketch dimension is bound to unknown parameter `d1`\nheight = 0 -> error: value must be > 0, got 0\nsketch still 60.00 × 25.00 mm")],
  [Read the first two lines. The width dimension, 40 mm, made parameter `d0`; the height, 25 mm, made `d1`.],
  [Read `renamed d0 to width`. The parameter got a meaningful name, and the sketch was told, so its width dimension now reads `width`.],
  [Read `width = 60`. Setting `width` to 60 and applying the table made the rectangle 60 mm wide. The height stayed 25 mm.],
  [Read the last three lines. Renaming `d1` in the table alone left the sketch looking for `d1`, which no longer exists. A height of 0 was refused, and the sketch kept its size.],
)

#result[A rectangle whose size you change from the parameter table.]

=== How the sample is built

The program is `crates/swx-sketch/examples/driven_plate.rs`. Instead of `add_constraint`, a dimension goes in with `bind_dimension`, which also adds its parameter:

```rust
use swx_sketch::params::{apply_params, bind_dimension, rename_bound};

let (_, name) = bind_dimension(&mut s, &mut doc, Constraint::Distance {
    a: PointRef::Start(bottom), b: PointRef::End(bottom), value: 40.0 })?;
// name == "d0"
doc.rename_param("d0", "width")?;
rename_bound(&mut s, "d0", "width");
doc.set_param("width", 60.0);
apply_params(&mut s, &doc)?;              // copy the values into the sketch
s.solve(SolveOptions::default())?;        // then move the geometry
```

#caution(title: [Rename in both places])[The document and the sketch keep their own lists. `doc.rename_param` renames the parameter and the features that use it, but not the sketch's bindings. Call `rename_bound` with the same two names straight after, or `apply_params` fails with `a sketch dimension is bound to unknown parameter`.]

#tip[Only distance, radius and diameter can be bound. A diameter's parameter holds the diameter, not the radius. `apply_params` checks every value before it changes anything, so one bad value leaves the whole sketch as it was.]

== Work out an expression <sec-expressions>

An expression lets one size depend on others: a hole that is always half the plate's width plus 5 mm is `d1 / 2 + 5 mm`. Saulitwerx reads the formula, looks up each name, and checks the units as it goes. Adding a length to an angle is an error, but a length times a length is an area.

#task-intro(
  goal: [Work out six expressions from a small parameter table, and see each error an expression can give.],
  needs: [Saulitwerx built (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-core --example expressions")
  The table holds `d0` = 5 mm, `d1` = 40 mm, `wall` = 2.5 mm and `angle` = 30 deg.
  #term-block(label: "Output", "d1 / 2 + 5 mm        = 25.00 mm\n(d1 - 2 * wall) / 3  = 11.67 mm\n2 in + d0            = 55.80 mm\n90 deg - angle       = 60.00 deg\nd1 * d0              = 200.00 mm²\nd1 / d0              = 8.00 (unitless)\nd1 + 5 deg\n  error: dimension mismatch at byte 3: cannot apply `+` to length and angle\n5 mmm\n  error: unknown unit `mmm` at byte 2 (expected mm, cm, m, in, ft, deg or rad)\nd9 * 2\n  error: unknown name `d9` at byte 0\nd1 / (d0 - 5 mm)\n  error: division by zero at byte 3\nd1 / (2\n  error: syntax error at byte 7: expected `)`")],
  [Read the first line. Half of 40 mm is 20 mm, plus 5 mm is 25 mm. Multiplication and division come before addition and subtraction, as in school arithmetic; brackets change the order, as in the second line.],
  [Read `2 in + d0`. Units can be mixed: 2 inches is 50.8 mm, plus 5 mm. Results are always worked out in millimeters and radians.],
  [Read the next three lines. An angle minus an angle is an angle. A length times a length is an area, in mm². A length divided by a length is a plain number with no unit.],
  [Read the errors. Each one says what is wrong and where, counting characters from 0: in `d1 + 5 deg`, byte 3 is the `+`.],
)

#result[You can work out a size from other sizes, in any of seven units, and trust that mixed-up units are caught.]

=== How the sample is built

The program is `crates/swx-core/examples/expressions.rs`. `parse` reads the text once; `eval` works it out, asking a function you supply for each name's value:

```rust
use swx_core::expr::{eval, parse, Quantity, Unit};

let resolve = |name: &str| -> Option<Quantity> {
    let p = doc.parameters().iter().find(|p| p.name == name)?;
    let unit = Unit::from_suffix(&p.unit)?;
    Some(Quantity::new(p.value * unit.factor(), unit.dim()))
};
let q = eval(&parse("d1 / 2 + 5 mm")?, &resolve, Unit::Mm)?;
// q.value == 25.0 (mm), q.dim == Dim::LENGTH
```

The parameter table stores a unit as plain text, so the sample turns it into a `Unit` itself. @sec-ref-expr lists the rules and every unit.

#tip(title: [Give every number its unit])[`d1 + 5` is an error, because `d1` is a length and `5` is a bare number. Write `d1 + 5 mm`. A bare number is right only where it scales something, as in `d1 / 2`.]


== Make one size follow another <sec-param-formulas>

A parameter can hold an expression instead of a plain number. Then it is worked out from the parameters it names, and it changes whenever they do. Give a plate's hole the formula `d0 / 2 + 5 mm`, and when you make the plate wider, the hole grows with it. You change one number; the rest follow.

Saulitwerx works the formulas out in #idx("dependency order")#term[dependency order]: every parameter after the ones its formula uses. It also refuses a formula that would make a loop, such as `a` from `b` while `b` comes from `a`, because a loop has no answer.

#task-intro(
  goal: [Give two parameters formulas, change and rename the one they depend on, and see which formulas are refused.],
  needs: [Saulitwerx built (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-core --example parameter_formulas")
  The table starts with `d0` = 40 mm, the plate's width, and `wall` = 2.5 mm. `d1` gets the formula `d0 / 2 + 5 mm` and `d2` gets `(d0 - 2 * wall) / 3`.
  #term-block(label: "Output", "  name   value  unit  formula\n  d0     40.00  mm\n  d1     25.00  mm    d0 / 2 + 5 mm\n  d2     11.67  mm    (d0 - 2 * wall) / 3\n  wall    2.50  mm\nworked out in order: d0, d1, wall, d2\nchange d0 -> rebuild Extrude1\nafter d0 = 60:\n  name   value  unit  formula\n  d0     60.00  mm\n  d1     35.00  mm    d0 / 2 + 5 mm\n  d2     18.33  mm    (d0 - 2 * wall) / 3\n  wall    2.50  mm\nafter renaming d0 to width:\n  name   value  unit  formula\n  width  60.00  mm\n  d1     35.00  mm    width / 2 + 5 mm\n  d2     18.33  mm    (width - 2 * wall) / 3\n  wall    2.50  mm\nwidth = d1 - 5 mm -> error: parameter expressions form a cycle: width -> d1 -> width\nd1 = width * wall -> error: expression for `d1` gives length^2, but its unit expects length\nd1 = height / 2 -> error: expression for `d1`: unknown name `height` at byte 0\nafter d1 = 30 (typed as a plain number):\n  name   value  unit  formula\n  width  60.00  mm\n  d1     30.00  mm\n  d2     18.33  mm    (width - 2 * wall) / 3\n  wall    2.50  mm")],
  [Read the first table. Each parameter with a formula shows it, and its value is the formula's result: 40 / 2 + 5 = 25 mm, and (40 − 5) / 3 = 11.67 mm.],
  [Read `worked out in order`. `d2` needs `wall`, which was made after it, so `d2` is worked out last. Parameters that need nothing keep the order they were made in.],
  [Read `change d0 -> rebuild Extrude1`. The sample's one extrude has depth `d1`, and `d1` comes from `d0`, so changing `d0` rebuilds the extrude, though the extrude never names `d0` (@sec-history).],
  [Read the table after `d0 = 60`. `d1` and `d2` followed on their own: 35 mm and 18.33 mm.],
  [Read the table after the rename. The formulas now say `width`, and every value is the same.],
  [Read the three errors. `width` from `d1` would make a loop, so it is refused, and the message traces it. `width * wall` is an area, which can't go in a length. `height` doesn't exist. Each time the table is left exactly as it was.],
  [Read the last table. Typing a plain number into `d1` replaced its formula. `d1` is 30 mm from now on, and no longer follows `width`.],
)

#result[A parameter table where one change updates every size that depends on it.]

=== How the sample is built

The program is `crates/swx-core/examples/parameter_formulas.rs`. `set_param_expr` stores a formula and works out the whole table:

```rust
let width = doc.add_model_param(40.0, "mm");     // d0
let hole = doc.add_model_param(0.0, "mm");       // d1
doc.add_user_param("wall", 2.5, "mm")?;
doc.set_param_expr(&hole, "d0 / 2 + 5 mm")?;    // d1 is now 25
doc.set_param(&width, 60.0);                     // d1 follows: 35
doc.evaluation_order();                          // names, dependencies first
```

Each `Parameter` has an `expr` field holding the formula as typed, or `None` for a plain number. The result is stored in the parameter's own unit: a formula giving 1 inch, in a parameter whose unit is `mm`, stores 25.4. A bare number, such as `5`, is taken in the parameter's unit. @sec-ref-params lists every call.

#caution(title: [A plain number replaces the formula])[`set_param` stores a number and drops any formula the parameter had. To change how a parameter is worked out, give it a new formula with `set_param_expr` instead.]

#tip(title: [When a change can't be worked out])[If a new value would break a formula that depends on it, such as a count of 0 under `10 mm / n`, the value is still stored, but the formulas that depend on it keep their old results without an error. Check the values after such a change.]

== Tidy the parameter table <sec-param-tidy>

#idx("delete a parameter")#idx("parameter unit")
As a part grows, its parameter table collects names you no longer need, and sizes shown in a unit that doesn't suit you. Two calls tidy it:

- `delete_param` removes a user parameter that nothing uses any more. Saulitwerx refuses to delete a parameter that a formula or a feature still reads, and tells you which ones read it, so a delete never breaks the part. Model parameters (`d0`, `d1`, …) belong to their dimensions and can't be deleted on their own.
- `set_param_unit` shows a parameter in another unit and converts its number, so the size it stands for stays the same: 50.8 mm becomes 2 in. You can change a length only to another length, and an angle to another angle.

#task-intro(
  goal: [Show a plate's width in inches and an angle in radians, delete a spare parameter, and see the four ways a delete or a unit change is refused.],
  needs: [Saulitwerx built (@ch-install).],
  time: [5 minutes.],
)

#steps(
  [Run the sample:
  #term-block("cargo run -p swx-core --example parameter_cleanup")
  The table starts with the plate's width `d0` = 50.8 mm, its depth, a formula `half` = `d0 / 2`, a `spare` that nothing uses, and an angle `tilt` = 90°. The extrude `Extrude1` reads `depth`.
  #term-block(label: "Output", "start:\n  name    value     unit  formula\n  d0       50.8000  mm\n  depth     6.0000  mm\n  half     25.4000  mm    d0 / 2\n  spare     3.0000  mm\n  tilt     90.0000  deg\nafter the unit changes:\n  name    value     unit  formula\n  d0        2.0000  in\n  depth     6.0000  mm\n  half      2.5400  cm    d0 / 2\n  spare     3.0000  mm\n  tilt      1.5708  rad\nafter deleting spare:\n  name    value     unit  formula\n  d0        2.0000  in\n  depth     6.0000  mm\n  half      2.5400  cm    d0 / 2\n  tilt      1.5708  rad\ndelete d0 -> error: `d0` is a model parameter: it belongs to its dimension\n    and can't be deleted\ndelete depth -> error: parameter `depth` is still used by `Extrude1`\ndepth in furlong -> error: unknown unit `furlong`: use mm, cm, m, in, ft,\n    deg, rad, or no unit\ndepth in deg -> error: can't change the unit of `depth` from mm (length) to\n    deg (angle): they measure different things")
  Four long lines are wrapped here to fit the page.],
  [Read the table after the unit changes. `d0` is now 2 in, which is the same 50.8 mm. `tilt` is 1.5708 rad, which is the same 90°.],
  [Look at `half`. It keeps its formula, `d0 / 2`, and is worked out again in its new unit: half of 2 in is 1 in, which is 2.54 cm. Changing `d0`'s unit didn't change `half` either, because the width it stands for is the same.],
  [Read the table after deleting `spare`. It is gone, and nothing else changed.],
  [Read the four errors. `d0` is a model parameter, so it stays with its dimension. `depth` is still read by `Extrude1`; the message lists every formula and feature that reads it, including rolled-back features. `furlong` isn't a unit Saulitwerx knows. And `depth` is a length, so it can't be shown in degrees: the message names both units and the kind of quantity each measures. Each time, the table is left exactly as it was.],
)

#result[A table with only the parameters the part uses, each shown in the unit you want.]

=== How the sample is built

The program is `crates/swx-core/examples/parameter_cleanup.rs`:

```rust
doc.set_param_unit(&width, "in")?;   // 50.8 mm -> 2 in
doc.set_param_unit("tilt", "rad")?;  // 90 deg -> 1.5708 rad
doc.set_param_unit("half", "cm")?;   // keeps d0 / 2, now 2.54 cm
doc.delete_param("spare")?;          // nothing reads it
```

A unit must be one of the seven in @sec-ref-expr, or empty for a plain number. @sec-ref-params lists every call.

#tip(title: [To delete a parameter that is in use])[Read the list in the message. Give each formula on it a new formula or a plain number, and point each feature on it at another parameter. Then delete. A parameter used only by another unused parameter goes once that one is gone.]

== Common mistakes

- *Using a parameter before it exists.* Call `set_param` first; otherwise `add_feature` fails with `unknown parameter`.
- *Naming a parameter badly.* A name starts with a letter or `_` and holds only letters, digits and `_`: `hole_2` works, `2nd_hole` and `hole-2` don't. Names are case-sensitive.
- *Reusing a name.* Every parameter needs its own name, whether it is a model or a user parameter. To swap two names, rename one of them to a spare name first.
- *Renaming a bound parameter in one place only.* Call `rename_bound` after `rename_param` (@sec-drive-sketch).
- *Forgetting to apply and solve.* Changing a parameter changes the table only. Call `apply_params`, then `solve`, to move the sketch.
- *A formula that loops.* A parameter can't depend on itself, directly or through others. Break the loop by making one of them a plain number.
- *Replacing a formula by accident.* `set_param` drops the formula (@sec-param-formulas).
- *Using a feature that comes later.* A feature may use only features already in the history and above the end-of-part marker. Otherwise `add_feature` fails with `feature N references feature M which is not earlier in the history`. If `M` is rolled back, roll forward first, or insert the new feature after it.
- *Using a feature's number as its place.* Once a feature has been inserted above others, numbers and places differ (@sec-roll-back). Search `history()` for the number.
- *Deleting a parameter that is still used.* #raw("parameter `depth` is still used by `Extrude1`"). Change the formulas and features listed first (@sec-param-tidy).
- *Changing a unit to one of another kind.* A length takes another length, an angle another angle, and a plain number stays plain. Otherwise `set_param_unit` refuses, saying the two units #raw("measure different things") (@sec-param-tidy).
- *Typing the converted number as well as the new unit.* `set_param_unit` converts the number for you. Use `set_param` only to change the size itself.
- *Moving the marker past the end.* `end-of-part position 9 is past the end of the history (6 features)`. The end is `history().len()`.
