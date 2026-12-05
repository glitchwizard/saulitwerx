//! Gaps in the other circular and path patterns: a fan of bolt holes a set
//! angle apart, centered on the top hole, with two holes left out (circular
//! pattern by step angle, midplane, skipped copies); slots that follow a
//! bend, with the slot on the bend left out (aligned path pattern, skipped
//! copies); and slots 15 mm apart with the two on the bend left out, once
//! keeping their direction and once following the path (path pattern by
//! spacing, skipped copies). Shows the errors these options give, and
//! writes each part to a STEP file.
//!
//! Used by the user manual ("Leave copies out of any ring or path
//! pattern").
//!
//! Run: `cargo run -p swx-kernel --features occt --example pattern_gap_options -- <dir>`

use std::f64::consts::FRAC_PI_2;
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

    // A fan of bolt holes: the flange and top bolt hole of the pattern_gaps
    // sample, patterned seven times 20° apart round the Z axis, centered on
    // the top hole (midplane), with copies 2 and 4, the holes either side of
    // the top one, left out. With midplane the original is copy 3.
    let flange = k.make_cylinder([0.0, 0.0, 0.0], 40.0, 8.0)?;
    let bolt = k.make_cylinder([0.0, 30.0, -1.0], 4.0, 10.0)?;
    let z = Axis {
        origin: [0.0, 0.0, 0.0],
        dir: [0.0, 0.0, 1.0],
    };
    let step = 20f64.to_radians();
    let all = k.pattern_circular_step(&bolt, z, 7, step, true)?;
    let at: Vec<String> = all.iter().map(|b| degrees(&k, b)).collect();
    println!("fan of 7, 20° apart, midplane: {}", at.join(" "));
    let fan = k.pattern_circular_step_skip(&bolt, z, 7, step, true, &[2, 4])?;
    let at: Vec<String> = fan.iter().map(|b| degrees(&k, b)).collect();
    println!("copies 2 and 4 skipped: {}", at.join(" "));
    let flange_fan = k.combine(BooleanOp::Cut, &flange, &fan)?;
    println!("flange {:.2} mm³", k.volume(&flange_fan)?);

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

    // Following the path, seven slots with copy 3, the one on the bend,
    // left out.
    let aligned = k.pattern_path_aligned_skip(&slot, &xy, &path, 7, &[3])?;
    println!(
        "following the path, copy 3 skipped: {} copies",
        aligned.len()
    );
    for c in &aligned {
        println!("  {}", describe(&k, c));
    }
    let plate_aligned = k.combine(BooleanOp::Cut, &plate, &aligned)?;
    println!("plate {:.2} mm³", k.volume(&plate_aligned)?);

    // Six slots 15 mm apart with copies 3 and 4, the two on the bend, left
    // out: once keeping the slot's direction, once following the path.
    let spaced = k.pattern_path_spacing_skip(&slot, &xy, &path, 6, 15.0, &[3, 4])?;
    println!(
        "15 mm apart, copies 3 and 4 skipped: {} copies",
        spaced.len()
    );
    for c in &spaced {
        println!("  {}", describe(&k, c));
    }
    let plate_spaced = k.combine(BooleanOp::Cut, &plate, &spaced)?;
    println!("plate {:.2} mm³", k.volume(&plate_spaced)?);
    let turned = k.pattern_path_aligned_spacing_skip(&slot, &xy, &path, 6, 15.0, &[3, 4])?;
    println!(
        "15 mm apart, following the path, copies 3 and 4 skipped: {} copies",
        turned.len()
    );
    for c in &turned {
        println!("  {}", describe(&k, c));
    }
    let plate_turned = k.combine(BooleanOp::Cut, &plate, &turned)?;
    println!("plate {:.2} mm³", k.volume(&plate_turned)?);

    // The errors.
    let errors = [
        (
            "skip copy 3 of the fan",
            k.pattern_circular_step_skip(&bolt, z, 7, step, true, &[3])
                .map(|_| ()),
        ),
        (
            "skip copy 0 along the path",
            k.pattern_path_aligned_skip(&slot, &xy, &path, 7, &[0])
                .map(|_| ()),
        ),
        (
            "skip copy 6 of 6",
            k.pattern_path_spacing_skip(&slot, &xy, &path, 6, 15.0, &[6])
                .map(|_| ()),
        ),
    ];
    for (label, r) in errors {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    for (name, shape) in [
        ("pattern-fan-gaps", &flange_fan),
        ("pattern-aligned-gap", &plate_aligned),
        ("pattern-spaced-gaps", &plate_spaced),
        ("pattern-spaced-aligned-gaps", &plate_turned),
    ] {
        let file = dir.join(format!("{name}.step"));
        k.export_step(shape, &file)?;
        println!("wrote {}", file.display());
    }
    Ok(())
}
