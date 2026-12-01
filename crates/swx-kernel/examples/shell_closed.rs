//! Hollows solids with no opening at all: a 40 × 25 × 10 mm block and a ball
//! 30 mm across, each with 2 mm walls all round and a sealed space inside,
//! like a float or a tank. Prints the volumes, shows the errors, and writes
//! both, cut open along their middle so the hollow shows, to a STEP file.
//!
//! Used by the user manual ("Hollowing a part").
//!
//! Run: `cargo run -p swx-kernel --features occt --example shell_closed -- <dir>`

use std::path::PathBuf;

use swx_kernel::{BooleanOp, Kernel, OcctKernel, OcctShape};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The size of `s` along X, Y and Z, as "a × b × c".
fn size(k: &OcctKernel, s: &OcctShape) -> Res<String> {
    let bb = k.bounding_box(s)?;
    let parts: Vec<String> = (0..3)
        .map(|i| format!("{}", ((bb.max[i] - bb.min[i]) * 1e6).round() / 1e6))
        .collect();
    Ok(parts.join(" × "))
}

fn report(k: &OcctKernel, label: &str, s: &OcctShape) -> Res<()> {
    println!(
        "{label:<15} outside {} mm, {:>8.2} mm³, {} face(s)",
        size(k, s)?,
        k.volume(s)?,
        k.face_count(s)?
    );
    Ok(())
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    let block = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 10.0])?;
    let ball = k.make_sphere([70.0, 12.5, 15.0], 15.0)?;
    report(&k, "block", &block)?;
    let sealed_block = k.shell_closed(&block, 2.0)?;
    report(&k, "block, sealed", &sealed_block)?;
    report(&k, "ball", &ball)?;
    let sealed_ball = k.shell_closed(&ball, 2.0)?;
    report(&k, "ball, sealed", &sealed_ball)?;

    // The errors: a wall of zero, and one so thick that the walls from top
    // and bottom meet (5 mm each in a block 10 mm tall).
    for (label, r) in [
        ("wall 0", k.shell_closed(&block, 0.0)),
        ("wall 5", k.shell_closed(&block, 5.0)),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    // Cut both open along y = 12.5, keeping the half nearer y = 0, so the
    // cut faces the viewer of `swx-qa render` and the sealed space shows.
    let both = k.combine(BooleanOp::Union, &sealed_block, &[sealed_ball])?;
    let far_half = k.make_box([-5.0, 12.5, -5.0], [100.0, 40.0, 40.0])?;
    let halves = k.cut(&both, &far_half)?;
    let file = dir.join("shell-closed-cut.step");
    k.export_step(&halves, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}
