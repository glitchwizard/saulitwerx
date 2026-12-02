//! Rounds edges by naming faces instead of edges. A face fillet rounds every
//! edge where the top of a 40 × 25 × 10 mm block meets its four sides. A full
//! round replaces the flat top of a rib, standing on a base plate, with a half
//! cylinder that meets both sides of the rib. Prints each result's
//! measurements, shows the errors the two calls can give, and writes the
//! solids to STEP files.
//!
//! Used by the user manual ("Rounding and bevelling edges").
//!
//! Run: `cargo run -p swx-kernel --features occt --example fillet_faces -- <dir>`

use std::path::PathBuf;

use swx_kernel::{Kernel, OcctKernel, OcctShape, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The one flat face of `s` that lies in the plane `axis = value` (0 = x,
/// 1 = y, 2 = z). An error when there is none, or more than one.
fn face_in_plane(k: &OcctKernel, s: &OcctShape, axis: usize, value: f64) -> Res<SubShape> {
    let mut found = Vec::new();
    for index in 0..k.sub_shape_count(s, TopoKind::Face)? {
        let f = SubShape {
            kind: TopoKind::Face,
            index,
        };
        let b = k.sub_shape_bounding_box(s, f)?;
        if (b.min[axis] - value).abs() < 1e-6 && (b.max[axis] - value).abs() < 1e-6 {
            found.push(f);
        }
    }
    match found.as_slice() {
        [f] => Ok(*f),
        [] => Err(format!("no face in plane {axis} = {value}").into()),
        _ => Err(format!("several faces in plane {axis} = {value}").into()),
    }
}

fn report(k: &OcctKernel, label: &str, s: &OcctShape) -> Res<()> {
    println!(
        "{label:<20} {:>8.2} mm³  {:>2} faces",
        k.volume(s)?,
        k.face_count(s)?
    );
    Ok(())
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    // 1. Face fillet: the top against the sides.
    let block = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 10.0])?;
    report(&k, "block", &block)?;
    let top = face_in_plane(&k, &block, 2, 10.0)?;
    let bottom = face_in_plane(&k, &block, 2, 0.0)?;
    let left = face_in_plane(&k, &block, 0, 0.0)?;
    let sides = [
        left,
        face_in_plane(&k, &block, 0, 40.0)?,
        face_in_plane(&k, &block, 1, 0.0)?,
        face_in_plane(&k, &block, 1, 25.0)?,
    ];
    println!(
        "top face {}, sides {:?}",
        top.index,
        sides.iter().map(|f| f.index).collect::<Vec<_>>()
    );
    let one_side = k.fillet_faces(&block, &[top], &[left], 3.0)?;
    report(&k, "top + 1 side, r 3", &one_side)?;
    let all_sides = k.fillet_faces(&block, &[top], &sides, 3.0)?;
    report(&k, "top + 4 sides, r 3", &all_sides)?;

    // 2. Full round: a rib 4 mm thick and 12 mm tall on a 40 × 30 × 4 mm
    // base plate.
    let base = k.make_box([0.0, 0.0, 0.0], [40.0, 30.0, 4.0])?;
    let rib = k.make_box([18.0, 0.0, 4.0], [4.0, 30.0, 12.0])?;
    let part = k.union(&base, &rib)?;
    report(&k, "rib on plate", &part)?;
    let rib_left = face_in_plane(&k, &part, 0, 18.0)?;
    let rib_top = face_in_plane(&k, &part, 2, 16.0)?;
    let rib_right = face_in_plane(&k, &part, 0, 22.0)?;
    println!(
        "rib sides {} and {}, top {}",
        rib_left.index, rib_right.index, rib_top.index
    );
    let rounded = k.fillet_full_round(&part, rib_left, rib_top, rib_right)?;
    report(&k, "full round", &rounded)?;

    // The errors.
    let plate_bottom = face_in_plane(&k, &part, 2, 0.0)?;
    for (label, r) in [
        (
            "top + bottom",
            k.fillet_faces(&block, &[top], &[bottom], 3.0),
        ),
        (
            "face in both",
            k.fillet_faces(&block, &[top], &[left, top], 3.0),
        ),
        ("r 15", k.fillet_faces(&block, &[top], &[left], 15.0)),
        (
            "not parallel",
            k.fillet_full_round(&part, rib_left, rib_top, plate_bottom),
        ),
        (
            "same face twice",
            k.fillet_full_round(&part, rib_left, rib_top, rib_left),
        ),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    for (name, s) in [
        ("faces-one-side", &one_side),
        ("faces-all-sides", &all_sides),
        ("rib-square", &part),
        ("rib-full-round", &rounded),
    ] {
        let path = dir.join(format!("{name}.step"));
        k.export_step(s, &path)?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
