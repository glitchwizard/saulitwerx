//! Drafts every side of a stepped part, a 40 × 25 × 10 mm base with a
//! 20 × 15 × 10 mm boss on top, by 5°, each side turning about its own
//! bottom edge, so the boss keeps its footprint on the base. Compares it with
//! an ordinary draft about one neutral plane at the bottom, which shrinks the
//! boss's footprint too. Prints the sizes, shows the errors, and writes the
//! part before and after, side by side, to a STEP file.
//!
//! Used by the user manual ("Tilting faces with draft").
//!
//! Run: `cargo run -p swx-kernel --features occt --example draft_fixed_edges -- <dir>`

use std::path::PathBuf;

use swx_kernel::{Axis, BooleanOp, Kernel, OcctKernel, OcctShape, Point3, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The side faces of `s` (flat, upright or tilted less than 60° from
/// upright), each with its lowest edge: the edge whose midpoint is lowest.
fn sides_with_bottom_edges(k: &OcctKernel, s: &OcctShape) -> Res<Vec<(SubShape, SubShape)>> {
    let mut pairs = Vec::new();
    for index in 0..k.sub_shape_count(s, TopoKind::Face)? {
        let face = SubShape {
            kind: TopoKind::Face,
            index,
        };
        let Ok((_, n)) = k.face_plane(s, face) else {
            continue;
        };
        if n[2].abs() > 0.5 {
            continue;
        }
        let mut lowest: Option<(f64, SubShape)> = None;
        for edge in k.adjacent(s, face, TopoKind::Edge)? {
            let z = k.edge_midpoint(s, edge)?[2];
            if lowest.map_or(true, |(best, _)| z < best) {
                lowest = Some((z, edge));
            }
        }
        if let Some((_, edge)) = lowest {
            pairs.push((face, edge));
        }
    }
    Ok(pairs)
}

/// Width×depth of the flat face of `s` facing `normal` at `height`.
fn size_at(k: &OcctKernel, s: &OcctShape, normal: Point3, height: f64) -> Res<String> {
    for index in 0..k.sub_shape_count(s, TopoKind::Face)? {
        let face = SubShape {
            kind: TopoKind::Face,
            index,
        };
        if let Ok((p, n)) = k.face_plane(s, face) {
            if dot(n, normal) > 0.999_999 && (p[2] - height).abs() < 1e-6 {
                let b = k.sub_shape_bounding_box(s, face)?;
                return Ok(format!(
                    "{:.2}×{:.2}",
                    b.max[0] - b.min[0],
                    b.max[1] - b.min[1]
                ));
            }
        }
    }
    Err(format!("no flat face facing {normal:?} at {height}").into())
}

/// The size of the base's bottom (z = 0), of the boss's footprint on the
/// base (z = 10) and of the boss's top (z = 20), in mm.
fn report(k: &OcctKernel, label: &str, s: &OcctShape) -> Res<()> {
    // The boss's footprint: the box around the corners at z = 10 of the
    // boss's sides' lowest edges.
    let mut min = [f64::MAX; 2];
    let mut max = [f64::MIN; 2];
    for (_, edge) in sides_with_bottom_edges(k, s)? {
        for v in k.adjacent(s, edge, TopoKind::Vertex)? {
            let p = k.vertex_point(s, v)?;
            if (p[2] - 10.0).abs() < 1e-6 {
                for i in 0..2 {
                    min[i] = min[i].min(p[i]);
                    max[i] = max[i].max(p[i]);
                }
            }
        }
    }
    println!(
        "{label:<13} base {}  footprint {:.2}×{:.2}  top {}",
        size_at(k, s, [0.0, 0.0, -1.0], 0.0)?,
        max[0] - min[0],
        max[1] - min[1],
        size_at(k, s, [0.0, 0.0, 1.0], 20.0)?
    );
    Ok(())
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;

    let base = k.make_box([0.0, 0.0, 0.0], [40.0, 25.0, 10.0])?;
    let boss = k.make_box([10.0, 5.0, 10.0], [20.0, 15.0, 10.0])?;
    let part = k.union(&base, &boss)?;
    report(&k, "stepped", &part)?;

    let pairs = sides_with_bottom_edges(&k, &part)?;
    let list: Vec<String> = pairs
        .iter()
        .map(|(f, e)| format!("{}/{}", f.index, e.index))
        .collect();
    println!("sides/bottom edges {}", list.join(" "));

    let up = [0.0, 0.0, 1.0];
    let five = 5f64.to_radians();
    let own_edges = k.draft_fixed_edges(&part, &pairs, up, five)?;
    report(&k, "own edges 5°", &own_edges)?;
    let faces: Vec<SubShape> = pairs.iter().map(|(f, _)| *f).collect();
    let bottom = Axis {
        origin: [0.0, 0.0, 0.0],
        dir: up,
    };
    let one_plane = k.draft(&part, &faces, bottom, five)?;
    report(&k, "one plane 5°", &one_plane)?;

    // The errors, all caught before the geometry engine is called: a face
    // listed twice, an edge of another face, and an upright edge (not
    // perpendicular to the pull direction).
    let (f0, e0) = pairs[0];
    let (_, e1) = pairs[1];
    let upright = k
        .adjacent(&part, f0, TopoKind::Edge)?
        .into_iter()
        .find(|e| {
            k.sub_shape_bounding_box(&part, *e)
                .map(|b| b.max[2] - b.min[2] > 1.0)
                .unwrap_or(false)
        })
        .ok_or("no upright edge")?;
    for (label, r) in [
        (
            "face twice",
            k.draft_fixed_edges(&part, &[(f0, e0), (f0, e0)], up, five),
        ),
        (
            "other edge",
            k.draft_fixed_edges(&part, &[(f0, e1)], up, five),
        ),
        (
            "upright edge",
            k.draft_fixed_edges(&part, &[(f0, upright)], up, five),
        ),
    ] {
        println!("{label} -> error: {}", r.unwrap_err());
    }

    // Before and after, side by side: the drafted part 50 mm to the right.
    // There is no move yet, so it is the last copy of a pattern.
    let moved = k.pattern_rectangular(&own_edges, [1.0, 0.0, 0.0], 2, 50.0, None)?;
    let pair = k.combine(BooleanOp::Union, &part, &moved[1..])?;
    let file = dir.join("draft-own-edges.step");
    k.export_step(&pair, &file)?;
    println!("wrote {}", file.display());
    Ok(())
}
