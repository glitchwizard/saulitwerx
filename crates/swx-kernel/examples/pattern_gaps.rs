//! Gaps and spacing in circular and path patterns: a ring of eight bolt
//! holes with one left out (circular pattern, skipped copies); a row of
//! slots round a bend with the slot on the bend left out (path pattern,
//! skipped copies); and slots a set distance apart along the same path,
//! keeping their direction and following the path (path pattern by
//! spacing). Shows the errors these options give, and writes each part to
//! a STEP file.
//!
//! Used by the user manual ("Leave copies out of a ring or a path, or space
//! copies along a path").
//!
//! Run: `cargo run -p swx-kernel --features occt --example pattern_gaps -- <dir>`

use std::f64::consts::{FRAC_PI_2, TAU};
use std::path::PathBuf;

use swx_kernel::{Axis, BooleanOp, Kernel, OcctKernel, OcctShape, Segment2, Workplane};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The angle of a copy's center about the Z axis, in whole degrees from 0
/// to 359.
fn degrees(k: &OcctKernel, s: &OcctShape) -> String {
    let b = k.bounding_box(s).unwrap();
    let (x, y) = ((b.min[0] + b.max[0]) / 2.0, (b.min[1] + b.max[1]) / 2.0);
    let d = y.atan2(x).to_degrees().round() as i64;
    format!("{}°", d.rem_euclid(360))
}

/// Where a copy sits in X and Y, and how much room it takes along X and Y.
fn describe(k: &OcctKernel, s: &OcctShape) -> String {
    let b = k.bounding_box(s).unwrap();
    format!(
        "({:.1},{:.1}) {:.1}×{:.1}",
        (b.min[0] + b.max[0]) / 2.0,
        (b.min[1] + b.max[1]) / 2.0,
        b.max[0] - b.min[0],
        b.max[1] - b.min[1]
    )
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    // A gap in a bolt circle: a flange 80 mm across and 8 mm thick, a bolt
    // hole 8 mm across at the top, (0, 30), patterned eight times round the
    // Z axis, with copy 2 (at 180°) left out.
    let flange = k.make_cylinder([0.0, 0.0, 0.0], 40.0, 8.0)?;
    let bolt = k.make_cylinder([0.0, 30.0, -1.0], 4.0, 10.0)?;
    let z = Axis {
        origin: [0.0, 0.0, 0.0],
        dir: [0.0, 0.0, 1.0],
    };
    let bolts = k.pattern_circular_skip(&bolt, z, 8, TAU, &[2])?;
    let at: Vec<String> = bolts.iter().map(|b| degrees(&k, b)).collect();
    println!("ring of 8, copy 2 skipped: {}", at.join(" "));
    let ring = k.combine(BooleanOp::Cut, &flange, &bolts)?;
    println!("flange {:.2} mm³", k.volume(&ring)?);

    // The plate, slot and path of the path_pattern sample: an 80 × 80 ×
    // 5 mm plate, a slot 8 × 3 mm at (10, 15), and a path 35 mm along X, a
    // quarter turn of 20 mm radius, then 35 mm along Y.
    let plate = k.make_box([0.0, 0.0, 0.0], [80.0, 80.0, 5.0])?;
    let slot = k.make_box([6.0, 13.5, -1.0], [8.0, 3.0, 7.0])?;
    let path = [
        Segment2::Line {
            start: [10.0, 15.0],
            end: [45.0, 15.0],
        },
        Segment2::Arc {
            center: [45.0, 35.0],
            radius: 20.0,
            start_angle: -FRAC_PI_2,
            end_angle: 0.0,
        },
        Segment2::Line {
            start: [65.0, 35.0],
            end: [65.0, 70.0],
        },
    ];
    let xy = Workplane::XY;

    // A gap in a path: seven slots, with copy 3, the one on the bend, left
    // out.
    let gapped = k.pattern_path_skip(&slot, &xy, &path, 7, &[3])?;
    println!("path, copy 3 skipped: {} copies", gapped.len());
    for c in &gapped {
        println!("  {}", describe(&k, c));
    }
    let plate_gap = k.combine(BooleanOp::Cut, &plate, &gapped)?;
    println!("plate {:.2} mm³", k.volume(&plate_gap)?);

    // By spacing: six slots 15 mm apart along the path, which stop 75 mm
    // along it, short of its end; once keeping the slot's direction, once
    // following the path.
    let spaced = k.pattern_path_spacing(&slot, &xy, &path, 6, 15.0)?;
    println!("15 mm apart: {} copies", spaced.len());
    for c in &spaced {
        println!("  {}", describe(&k, c));
    }
    let plate_spaced = k.combine(BooleanOp::Cut, &plate, &spaced)?;
    println!("plate {:.2} mm³", k.volume(&plate_spaced)?);
    let turned = k.pattern_path_aligned_spacing(&slot, &xy, &path, 6, 15.0)?;
    println!("15 mm apart, following the path: {} copies", turned.len());
    for c in &turned {
        println!("  {}", describe(&k, c));
    }
    let plate_turned = k.combine(BooleanOp::Cut, &plate, &turned)?;
    println!("plate {:.2} mm³", k.volume(&plate_turned)?);

    // The errors.
    let errors = [
        (
            "skip copy 0",
            k.pattern_circular_skip(&bolt, z, 8, TAU, &[0]).map(|_| ()),
        ),
        (
            "skip copy 8 of 8",
            k.pattern_circular_skip(&bolt, z, 8, TAU, &[8]).map(|_| ()),
        ),
        (
            "spacing 0",
            k.pattern_path_spacing(&slot, &xy, &path, 6, 0.0)
                .map(|_| ()),
        ),
        (
            "8 copies 15 mm apart",
            k.pattern_path_aligned_spacing(&slot, &xy, &path, 8, 15.0)
                .map(|_| ()),
        ),
    ];
    for (label, r) in errors {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    for (name, shape) in [
        ("pattern-ring-gap", &ring),
        ("pattern-path-gap", &plate_gap),
        ("pattern-path-spaced", &plate_spaced),
        ("pattern-path-spaced-aligned", &plate_turned),
    ] {
        let file = dir.join(format!("{name}.step"));
        k.export_step(shape, &file)?;
        println!("wrote {}", file.display());
    }
    Ok(())
}
