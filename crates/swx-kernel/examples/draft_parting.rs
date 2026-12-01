//! Drafts the sides of a 40 × 25 × 20 mm block about a parting plane halfway
//! up, the way both halves of a two-part mold need: every side tilts away
//! from the parting line, above it and below it. Does it with 5° on both
//! sides, then with 5° above and 2° below. Prints the size of the block at
//! its bottom, at the parting line and at its top, shows the errors, and
//! writes the two solids, side by side, to a STEP file.
//!
//! Used by the user manual ("Tilting faces with draft").
//!
//! Run: `cargo run -p swx-kernel --features occt --example draft_parting -- <dir>`

use std::path::PathBuf;

use swx_kernel::{Axis, BooleanOp, Kernel, OcctKernel, OcctShape, Point3, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The flat face of `s` whose outward normal is `normal`.
fn face_facing(k: &OcctKernel, s: &OcctShape, normal: Point3) -> Res<SubShape> {
    for index in 0..k.sub_shape_count(s, TopoKind::Face)? {
        let face = SubShape {
            kind: TopoKind::Face,
            index,
        };
        if let Ok((_, n)) = k.face_plane(s, face) {
            if dot(n, normal) > 0.999_999 {
                return Ok(face);
            }
        }
    }
    Err(format!("no flat face facing {normal:?}").into())
}

/// Width×depth of the flat face of `s` that faces `normal`.
fn size_of(k: &OcctKernel, s: &OcctShape, normal: Point3) -> Res<String> {
    let b = k.sub_shape_bounding_box(s, face_facing(k, s, normal)?)?;
    Ok(format!(
        "{:.2}×{:.2}",
        b.max[0] - b.min[0],
        b.max[1] - b.min[1]
    ))
}

/// The size at the bottom, at the parting line (the widest place, so the
/// size of the whole solid) and at the top.
fn report(k: &OcctKernel, label: &str, s: &OcctShape) -> Res<()> {
    let bb = k.bounding_box(s)?;
    println!(
        "{label:<15} bottom {}  parting {:.2}×{:.2}  top {}",
        size_of(k, s, [0.0, 0.0, -1.0])?,
        bb.max[0] - bb.min[0],
        bb.max[1] - bb.min[1],
        size_of(k, s, [0.0, 0.0, 1.0])?
    );
    Ok(())
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    let block = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 20.0])?;
    report(&k, "block", &block)?;
    let mut sides = Vec::new();
    for n in [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ] {
        sides.push(face_facing(&k, &block, n)?);
    }

    // The parting plane is halfway up (z = 10); its direction, up, is the
    // front side: the top half is pulled up, the bottom half down.
    let parting = Axis {
        origin: [0.0, 0.0, 10.0],
        dir: [0.0, 0.0, 1.0],
    };
    let deg = f64::to_radians;
    let both = k.draft_parting(&block, &sides, parting, deg(5.0))?;
    report(&k, "5° both sides", &both)?;
    let uneven = k.draft_parting_asymmetric(&block, &sides, parting, deg(5.0), deg(2.0))?;
    report(&k, "5° up, 2° down", &uneven)?;
    let same = k.draft_parting_asymmetric(&block, &sides, parting, deg(5.0), deg(5.0))?;
    report(&k, "5° up, 5° down", &same)?;

    // The errors: an angle of zero on one side, 90° on the other, and no
    // faces. All are caught before the geometry engine is called.
    for (label, r) in [
        (
            "down 0°",
            k.draft_parting_asymmetric(&block, &sides, parting, deg(5.0), 0.0),
        ),
        (
            "up 90°",
            k.draft_parting_asymmetric(&block, &sides, parting, deg(90.0), deg(2.0)),
        ),
        ("no faces", k.draft_parting(&block, &[], parting, deg(5.0))),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    // Side by side: the even draft, and the uneven one 50 mm to the right.
    // There is no move yet, so the second is the last copy of a pattern.
    let moved = k.pattern_rectangular(&uneven, [1.0, 0.0, 0.0], 2, 50.0, None)?;
    let pair = k.combine(BooleanOp::Union, &both, &moved[1..])?;
    let file = dir.join("draft-parting.step");
    k.export_step(&pair, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}
