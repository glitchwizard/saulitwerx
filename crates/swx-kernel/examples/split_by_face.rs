//! Divides the faces of a block along a face of another shape, without
//! cutting it: the round side of a cylinder marks a circle on the top and
//! bottom, and the top face of a shorter block marks a line part of the way
//! round. Then a face that misses, and the errors.
//!
//! Used by the user manual ("Mirroring, patterning and splitting bodies").
//!
//! Run: `cargo run -p swx-kernel --features occt --example split_by_face`

use swx_kernel::{Kernel, OcctKernel, OcctShape, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The first face of `s` for which `pick` holds.
fn find_face(k: &OcctKernel, s: &OcctShape, pick: impl Fn(SubShape) -> bool) -> Res<SubShape> {
    (0..k.sub_shape_count(s, TopoKind::Face)?)
        .map(|index| SubShape {
            kind: TopoKind::Face,
            index,
        })
        .find(|&f| pick(f))
        .ok_or_else(|| "no such face".into())
}

/// The flat face of `s` that faces straight up.
fn top_face(k: &OcctKernel, s: &OcctShape) -> Res<SubShape> {
    find_face(k, s, |f| {
        k.face_plane(s, f)
            .is_ok_and(|(_, n)| (n[2] - 1.0).abs() < 1e-9)
    })
}

fn report(k: &OcctKernel, label: &str, before: &OcctShape, after: &OcctShape) -> Res<()> {
    println!(
        "{label:<14} faces {} -> {}; bodies {}; volume {:.0} mm³; area {:.0} mm²",
        k.face_count(before)?,
        k.face_count(after)?,
        k.body_count(after)?,
        k.volume(after)?,
        k.surface_area(after)?
    );
    Ok(())
}

fn main() -> Res<()> {
    let k = OcctKernel;
    let block = k.make_box([0.0, 0.0, 0.0], [60.0, 30.0, 20.0])?;

    // A cylinder 20 mm across, standing through the middle of the block. Its
    // round side is its only face that isn't flat.
    let post = k.make_cylinder([30.0, 15.0, -5.0], 10.0, 30.0)?;
    let side = find_face(&k, &post, |f| k.face_plane(&post, f).is_err())?;
    let circled = k.split_faces_by_face(&block, &post, side)?;
    report(&k, "cylinder side", &block, &circled)?;

    // The top face of a block 40 mm long and 10 mm tall: it reaches only
    // part of the way along, at z = 10.
    let short = k.make_box([-5.0, -5.0, 0.0], [40.0, 40.0, 10.0])?;
    let partial = k.split_faces_by_face(&block, &short, top_face(&k, &short)?)?;
    report(&k, "short top", &block, &partial)?;

    // A face that misses the block.
    let far = k.make_box([100.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let missed = k.split_faces_by_face(&block, &far, top_face(&k, &far)?)?;
    report(&k, "missing face", &block, &missed)?;

    // The errors: an edge instead of a face, and a face the tool doesn't have.
    let edge = SubShape {
        kind: TopoKind::Edge,
        index: 0,
    };
    let face_3 = SubShape {
        kind: TopoKind::Face,
        index: 3,
    };
    for (label, r) in [
        ("an edge", k.split_faces_by_face(&block, &post, edge)),
        ("face 3", k.split_faces_by_face(&block, &post, face_3)),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }
    Ok(())
}
