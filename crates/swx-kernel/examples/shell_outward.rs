//! Shells a solid outward: the walls grow outside the faces you drew, so the
//! inside keeps its size and the outside grows. Hollows a 40 × 25 × 10 mm
//! block both ways with 2 mm walls and the top open, does the same for a
//! cylinder 30 mm across, prints each result's outside and inside sizes,
//! shows the errors, and writes the two trays side by side to a STEP file.
//!
//! Used by the user manual ("Hollowing a part").
//!
//! Run: `cargo run -p swx-kernel --features occt --example shell_outward -- <dir>`

use std::path::PathBuf;

use swx_kernel::{BooleanOp, Kernel, OcctKernel, OcctShape, Point3, ShellSide, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The flat face of `s` whose outward normal is `normal`.
fn face_facing(k: &OcctKernel, s: &OcctShape, normal: Point3) -> Res<SubShape> {
    let dot = |a: Point3, b: Point3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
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

/// The size of `s` along X, Y and Z, as "a × b × c".
fn size(k: &OcctKernel, s: &OcctShape) -> Res<String> {
    let bb = k.bounding_box(s)?;
    let parts: Vec<String> = (0..3)
        .map(|i| format!("{}", (bb.max[i] - bb.min[i] + 1e-9).floor()))
        .collect();
    Ok(parts.join(" × "))
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    let block = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 10.0])?;
    let top = face_facing(&k, &block, [0.0, 0.0, 1.0])?;
    println!("block            outside {} mm", size(&k, &block)?);

    let inward = k.shell_toward(&block, &[top], 2.0, ShellSide::Inside)?;
    let outward = k.shell_toward(&block, &[top], 2.0, ShellSide::Outside)?;
    for (label, s) in [("tray, inside", &inward), ("tray, outside", &outward)] {
        // The hollow is the outside box less the walls (the top is open).
        let bb = k.bounding_box(s)?;
        let outer: f64 = (0..3).map(|i| bb.max[i] - bb.min[i]).product();
        println!(
            "{label:<16} outside {} mm, walls {:.0} mm³, hollow {:.0} mm³, {} faces",
            size(&k, s)?,
            k.volume(s)?,
            outer - k.volume(s)?,
            k.face_count(s)?
        );
    }

    let can = k.make_cylinder([0.0, 0.0, 0.0], 15.0, 30.0)?;
    let rim = face_facing(&k, &can, [0.0, 0.0, 1.0])?;
    let cup = k.shell_toward(&can, &[rim], 2.0, ShellSide::Outside)?;
    println!(
        "cup, outside     outside {} mm, {:.2} mm³",
        size(&k, &cup)?,
        k.volume(&cup)?
    );

    // The errors are the same as for an inward shell.
    let edge = SubShape {
        kind: TopoKind::Edge,
        index: 0,
    };
    for (label, r) in [
        (
            "no faces",
            k.shell_toward(&block, &[], 2.0, ShellSide::Outside),
        ),
        (
            "an edge",
            k.shell_toward(&block, &[edge], 2.0, ShellSide::Outside),
        ),
        (
            "wall 0",
            k.shell_toward(&block, &[top], 0.0, ShellSide::Outside),
        ),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    // For the picture, put the outward tray 50 mm to the right of the inward
    // one. There is no move operation yet, so this takes the second copy of a
    // pattern of two.
    let moved = k.pattern_rectangular(&outward, [1.0, 0.0, 0.0], 2, 50.0, None)?;
    let both = k.combine(BooleanOp::Union, &inward, &moved[1..])?;
    let file = dir.join("shell-both-ways.step");
    k.export_step(&both, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}
