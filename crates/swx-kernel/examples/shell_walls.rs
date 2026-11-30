//! Two more ways to shell a solid: a wall centered on the faces you drew
//! (half the thickness inside, half outside), and walls of different
//! thicknesses. Hollows a 40 × 25 × 10 mm block with 2 mm walls and the top
//! open, inward, centered and outward; does the same centered for a cylinder
//! 30 mm across; then gives the block's right-hand end wall 6 mm and its floor
//! 3 mm. Prints each result's sizes, shows the errors, and writes two STEP
//! files for the pictures.
//!
//! Used by the user manual ("Hollowing a part").
//!
//! Run: `cargo run -p swx-kernel --features occt --example shell_walls -- <dir>`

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
        .map(|i| format!("{}", ((bb.max[i] - bb.min[i]) * 1e6).round() / 1e6))
        .collect();
    Ok(parts.join(" × "))
}

/// Prints the outside size, the walls' volume and the hollow's volume of an
/// open tray (the hollow is the outside box less the walls).
fn report(k: &OcctKernel, label: &str, s: &OcctShape) -> Res<()> {
    let bb = k.bounding_box(s)?;
    let outer: f64 = (0..3).map(|i| bb.max[i] - bb.min[i]).product();
    println!(
        "{label:<17} outside {} mm, walls {:.0} mm³, hollow {:.0} mm³",
        size(k, s)?,
        k.volume(s)?,
        outer - k.volume(s)?
    );
    Ok(())
}

/// `shapes` side by side along X, `step` mm apart, in one shape. There is no
/// move operation yet, so each one is moved by taking the last copy of a
/// rectangular pattern.
fn side_by_side(k: &OcctKernel, shapes: &[&OcctShape], step: f64) -> Res<OcctShape> {
    let mut moved = Vec::new();
    for (i, s) in shapes.iter().enumerate().skip(1) {
        let copies = k.pattern_rectangular(s, [1.0, 0.0, 0.0], i + 1, step, None)?;
        moved.extend(copies.into_iter().last());
    }
    Ok(k.combine(BooleanOp::Union, shapes[0], &moved)?)
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    let block = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 10.0])?;
    let top = face_facing(&k, &block, [0.0, 0.0, 1.0])?;
    let end = face_facing(&k, &block, [1.0, 0.0, 0.0])?;
    let floor = face_facing(&k, &block, [0.0, 0.0, -1.0])?;
    println!(
        "block             outside {} mm; top face {}, right end face {}, floor face {}",
        size(&k, &block)?,
        top.index,
        end.index,
        floor.index
    );

    // The wall on each side of the faces.
    let inward = k.shell_toward(&block, &[top], 2.0, ShellSide::Inside)?;
    let centered = k.shell_toward(&block, &[top], 2.0, ShellSide::Both)?;
    let outward = k.shell_toward(&block, &[top], 2.0, ShellSide::Outside)?;
    report(&k, "tray, inside", &inward)?;
    report(&k, "tray, both", &centered)?;
    report(&k, "tray, outside", &outward)?;

    let can = k.make_cylinder([0.0, 0.0, 0.0], 15.0, 30.0)?;
    let rim = face_facing(&k, &can, [0.0, 0.0, 1.0])?;
    let cup = k.shell_toward(&can, &[rim], 2.0, ShellSide::Both)?;
    println!(
        "cup, both         outside {} mm, {:.2} mm³",
        size(&k, &cup)?,
        k.volume(&cup)?
    );

    // Walls of different thicknesses: 2 mm, but 6 mm at the right-hand end
    // and 3 mm underneath.
    let thick_end = k.shell_varying(&block, &[top], 2.0, &[(end, 6.0)])?;
    let thick_both = k.shell_varying(&block, &[top], 2.0, &[(end, 6.0), (floor, 3.0)])?;
    let none = k.shell_varying(&block, &[top], 2.0, &[])?;
    report(&k, "end 6", &thick_end)?;
    report(&k, "end 6, floor 3", &thick_both)?;
    report(&k, "no faces listed", &none)?;

    // The errors, caught before the geometry engine is called.
    for (label, r) in [
        (
            "open face listed",
            k.shell_varying(&block, &[top], 2.0, &[(top, 4.0)]),
        ),
        (
            "end twice",
            k.shell_varying(&block, &[top], 2.0, &[(end, 6.0), (end, 4.0)]),
        ),
        ("end 0", k.shell_varying(&block, &[top], 2.0, &[(end, 0.0)])),
        (
            "end 39",
            k.shell_varying(&block, &[top], 2.0, &[(end, 39.0)]),
        ),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    let three = side_by_side(&k, &[&inward, &centered, &outward], 50.0)?;
    let file = dir.join("shell-three-ways.step");
    k.export_step(&three, &file)?;
    println!("wrote {}", file.display());

    let uneven = side_by_side(&k, &[&inward, &thick_end], 50.0)?;
    let file = dir.join("shell-thick-end.step");
    k.export_step(&uneven, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}
