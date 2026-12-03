//! Pattern options: a grid of holes from a pin in the middle of a plate,
//! once only on its positive side and once centered on it (midplane); a
//! vent grid with a gap left for a label (skipped copies); bolt holes
//! centered on the top of a flange (circular midplane); and copies set by
//! the angle between them instead of the total angle. Shows the errors the
//! new options give, and writes each part to a STEP file.
//!
//! Used by the user manual ("Center a pattern, leave copies out, or set the
//! angle between copies").
//!
//! Run: `cargo run -p swx-kernel --features occt --example pattern_options -- <dir>`

use std::path::PathBuf;

use swx_kernel::{Axis, BooleanOp, Kernel, OcctKernel, OcctShape, PatternDirection};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The center of a copy's bounding box in X and Y, as "(x,y)".
fn centre(k: &OcctKernel, s: &OcctShape) -> String {
    let b = k.bounding_box(s).unwrap();
    format!(
        "({},{})",
        ((b.min[0] + b.max[0]) / 2.0).round(),
        ((b.min[1] + b.max[1]) / 2.0).round()
    )
}

/// The angle of a copy's center about the Z axis, in whole degrees.
fn degrees(k: &OcctKernel, s: &OcctShape) -> String {
    let b = k.bounding_box(s).unwrap();
    let (x, y) = ((b.min[0] + b.max[0]) / 2.0, (b.min[1] + b.max[1]) / 2.0);
    format!("{:.0}°", y.atan2(x).to_degrees())
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;
    let x = [1.0, 0.0, 0.0];
    let y = [0.0, 1.0, 0.0];
    let row = |dir, count, spacing, midplane| PatternDirection {
        dir,
        count,
        spacing,
        midplane,
    };

    // Midplane: an 80 × 50 × 5 mm plate, a pin 6 mm across at its middle,
    // (40, 25), patterned 3 × 3, 15 mm along X and 10 mm along Y.
    let plate = k.make_box([0.0, 0.0, 0.0], [80.0, 50.0, 5.0])?;
    let pin = k.make_cylinder([40.0, 25.0, -1.0], 3.0, 7.0)?;
    let mut plates = Vec::new();
    for (label, midplane) in [("one side", false), ("midplane", true)] {
        let pins = k.pattern_rectangular_dirs(
            &pin,
            row(x, 3, 15.0, midplane),
            Some(row(y, 3, 10.0, midplane)),
        )?;
        let at: Vec<String> = pins.iter().map(|p| centre(&k, p)).collect();
        println!("{label}: {} copies at {}", pins.len(), at.join(" "));
        plates.push(k.combine(BooleanOp::Cut, &plate, &pins)?);
    }
    let four = k.pattern_rectangular_dirs(&pin, row(x, 4, 15.0, true), None)?;
    let at: Vec<String> = four.iter().map(|p| centre(&k, p)).collect();
    println!("row of 4, midplane: {}", at.join(" "));

    // Skipped copies: a vent of 7 × 4 holes, 10 mm apart, from a pin at
    // (10, 10), with a 3 × 2 block left out for a label.
    let vent_pin = k.make_cylinder([10.0, 10.0, -1.0], 3.0, 7.0)?;
    let vent_row = row(x, 7, 10.0, false);
    let vent_col = Some(row(y, 4, 10.0, false));
    let skip = [(2, 1), (3, 1), (4, 1), (2, 2), (3, 2), (4, 2)];
    let holes = k.pattern_rectangular_skip(&vent_pin, vent_row, vent_col, &skip)?;
    println!("vent: 7 × 4 = 28 places, 6 skipped, {} copies", holes.len());
    let vent = k.combine(BooleanOp::Cut, &plate, &holes)?;
    println!(
        "vent plate {:.2} mm³, {} faces",
        k.volume(&vent)?,
        k.face_count(&vent)?
    );

    // Circular midplane: a flange 80 mm across with a bolt hole at the top,
    // (0, 30); five copies over 120°, centered on it.
    let flange = k.make_cylinder([0.0, 0.0, 0.0], 40.0, 8.0)?;
    let bolt = k.make_cylinder([0.0, 30.0, -1.0], 4.0, 10.0)?;
    let z = Axis {
        origin: [0.0, 0.0, 0.0],
        dir: [0.0, 0.0, 1.0],
    };
    let bolts = k.pattern_circular_midplane(&bolt, z, 5, 120f64.to_radians())?;
    let at: Vec<String> = bolts.iter().map(|p| degrees(&k, p)).collect();
    println!("120°, midplane: {} copies at {}", bolts.len(), at.join(" "));
    let arc = k.combine(BooleanOp::Cut, &flange, &bolts)?;

    // The angle between copies: 25° apart, four copies, then centered.
    let step = 25f64.to_radians();
    for (label, midplane) in [("25° apart", false), ("25° apart, midplane", true)] {
        let copies = k.pattern_circular_step(&bolt, z, 4, step, midplane)?;
        let at: Vec<String> = copies.iter().map(|p| degrees(&k, p)).collect();
        println!("{label}: {}", at.join(" "));
    }

    // The errors.
    let errors = [
        (
            "skip the original",
            k.pattern_rectangular_skip(&vent_pin, vent_row, vent_col, &[(0, 0)])
                .map(|_| ()),
        ),
        (
            "skip (7, 0)",
            k.pattern_rectangular_skip(&vent_pin, vent_row, vent_col, &[(7, 0)])
                .map(|_| ()),
        ),
        (
            "step 0",
            k.pattern_circular_step(&bolt, z, 4, 0.0, false).map(|_| ()),
        ),
        (
            "5 copies 90° apart",
            k.pattern_circular_step(&bolt, z, 5, 90f64.to_radians(), false)
                .map(|_| ()),
        ),
    ];
    for (label, r) in errors {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    for (name, shape) in [
        ("pattern-one-side", &plates[0]),
        ("pattern-centered", &plates[1]),
        ("pattern-skipped", &vent),
        ("pattern-arc-centered", &arc),
    ] {
        let file = dir.join(format!("{name}.step"));
        k.export_step(shape, &file)?;
        println!("wrote {}", file.display());
    }
    Ok(())
}
