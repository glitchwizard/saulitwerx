//! Measures the features of a finished bracket: the size and position of
//! its hole and its inside round, the angles between its faces, and the
//! length of an edge and the area of a face. Shows the errors on purpose,
//! and writes the bracket to a STEP file.
//!
//! Used by the user manual ("Measure a part": "Measure sizes, angles and
//! holes").
//!
//! Run: `cargo run -p swx-kernel --features occt --example measure_features -- <dir>`

use std::path::PathBuf;

use swx_kernel::{BooleanOp, Kernel, OcctKernel, OcctShape, SubShape, TopoKind};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn sub(kind: TopoKind, index: usize) -> SubShape {
    SubShape { kind, index }
}

/// The first sub-shape of `kind` in `s` whose bounding box runs from `lo`
/// to `hi`, within 0.01 mm. `None` in `lo` or `hi` matches any value.
fn find(
    k: &OcctKernel,
    s: &OcctShape,
    kind: TopoKind,
    lo: [Option<f64>; 3],
    hi: [Option<f64>; 3],
) -> Res<SubShape> {
    let near = |want: Option<f64>, got: f64| want.map_or(true, |w| (w - got).abs() < 0.01);
    for i in 0..k.sub_shape_count(s, kind)? {
        let b = k.sub_shape_bounding_box(s, sub(kind, i))?;
        if (0..3).all(|j| near(lo[j], b.min[j]) && near(hi[j], b.max[j])) {
            return Ok(sub(kind, i));
        }
    }
    Err(format!("no such {kind:?}").into())
}

/// `x` to 2 decimal places, with no minus sign on a value that rounds to 0.
fn n(x: f64) -> String {
    let x = if x.abs() < 0.005 { 0.0 } else { x };
    format!("{x:.2}")
}

fn p3(p: [f64; 3]) -> String {
    format!("({}, {}, {})", n(p[0]), n(p[1]), n(p[2]))
}

fn main() -> Res<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir)?;
    let k = OcctKernel;
    use TopoKind::{Edge, Face, Vertex};

    // The angle bracket of the first sample: a 60 × 40 × 6 mm foot, a 6 mm
    // upright 40 mm tall, and a hole 10 mm across, 15 mm from the end.
    let foot = k.make_box([0.0, 0.0, 0.0], [60.0, 40.0, 6.0])?;
    let upright = k.make_box([0.0, 0.0, 6.0], [6.0, 40.0, 34.0])?;
    let hole = k.make_cylinder([45.0, 20.0, -1.0], 5.0, 8.0)?;
    let solid = k.union(&foot, &upright)?;
    let bracket = k.combine(BooleanOp::Cut, &solid, &[hole])?;

    // Round the inside corner by 4 mm, then bevel the top of the end by 5 mm.
    let inside = find(
        &k,
        &bracket,
        Edge,
        [Some(6.0), Some(0.0), Some(6.0)],
        [Some(6.0), Some(40.0), Some(6.0)],
    )?;
    let rounded = k.fillet(&bracket, &[inside], 4.0)?;
    let top_end = find(
        &k,
        &rounded,
        Edge,
        [Some(60.0), Some(0.0), Some(6.0)],
        [Some(60.0), Some(40.0), Some(6.0)],
    )?;
    let part = k.chamfer(&rounded, &[top_end], 5.0)?;

    // The faces and edges the sample measures, found by where they are.
    let hole_wall = find(
        &k,
        &part,
        Face,
        [Some(40.0), None, Some(0.0)],
        [Some(50.0), None, Some(6.0)],
    )?;
    let hole_rim = find(
        &k,
        &part,
        Edge,
        [Some(40.0), None, Some(6.0)],
        [Some(50.0), None, Some(6.0)],
    )?;
    let round = find(
        &k,
        &part,
        Face,
        [Some(6.0), Some(0.0), Some(6.0)],
        [Some(10.0), Some(40.0), Some(10.0)],
    )?;
    let top = find(
        &k,
        &part,
        Face,
        [Some(10.0), Some(0.0), Some(6.0)],
        [Some(55.0), Some(40.0), Some(6.0)],
    )?;
    let bevel = find(
        &k,
        &part,
        Face,
        [Some(55.0), Some(0.0), Some(1.0)],
        [Some(60.0), Some(40.0), Some(6.0)],
    )?;
    let end = find(
        &k,
        &part,
        Face,
        [Some(60.0), Some(0.0), Some(0.0)],
        [Some(60.0), Some(40.0), Some(1.0)],
    )?;
    let upright_face = find(
        &k,
        &part,
        Face,
        [Some(6.0), Some(0.0), Some(10.0)],
        [Some(6.0), Some(40.0), Some(40.0)],
    )?;
    let bottom_front = find(
        &k,
        &part,
        Edge,
        [Some(0.0), Some(0.0), Some(0.0)],
        [Some(60.0), Some(0.0), Some(0.0)],
    )?;

    let c = k.circle_of(&part, hole_wall)?;
    println!(
        "hole (face {}): diameter {} mm, center {}, axis {}",
        hole_wall.index,
        n(2.0 * c.radius),
        p3(c.center),
        p3(c.axis)
    );
    let c = k.circle_of(&part, hole_rim)?;
    println!(
        "hole rim (edge {}): radius {} mm, center {}, axis {}",
        hole_rim.index,
        n(c.radius),
        p3(c.center),
        p3(c.axis)
    );
    let c = k.circle_of(&part, round)?;
    println!(
        "inside round (face {}): radius {} mm, axis {} through {}",
        round.index,
        n(c.radius),
        p3(c.axis),
        p3(c.center)
    );

    for (what, a, b) in [
        ("top to bevel", top, bevel),
        ("bevel to end", bevel, end),
        ("top to upright", top, upright_face),
        ("hole to top", hole_wall, top),
        ("hole to upright", hole_wall, upright_face),
    ] {
        let rad = k.angle(&part, a, &part, b)?;
        println!("{what}: {}° ({} rad)", n(rad.to_degrees()), n(rad));
    }

    println!(
        "bottom front edge (edge {}): {} mm long",
        bottom_front.index,
        n(k.edge_length(&part, bottom_front)?)
    );
    println!("hole rim: {} mm round", n(k.edge_length(&part, hole_rim)?));
    println!(
        "top of the foot (face {}): {} mm²",
        top.index,
        n(k.face_area(&part, top)?)
    );
    println!(
        "bevel (face {}): {} mm²",
        bevel.index,
        n(k.face_area(&part, bevel)?)
    );

    // Errors, on purpose.
    for (what, result) in [
        (
            "circle of the bottom front edge",
            k.circle_of(&part, bottom_front).map(|_| ()),
        ),
        ("circle of the top", k.circle_of(&part, top).map(|_| ())),
        (
            "angle to a corner",
            k.angle(&part, top, &part, sub(Vertex, 0)).map(|_| ()),
        ),
        (
            "angle to the hole rim",
            k.angle(&part, top, &part, hole_rim).map(|_| ()),
        ),
        (
            "area of an edge",
            k.face_area(&part, bottom_front).map(|_| ()),
        ),
        (
            "length of edge 99",
            k.edge_length(&part, sub(Edge, 99)).map(|_| ()),
        ),
    ] {
        match result {
            Ok(()) => println!("{what} -> ok"),
            Err(e) => println!("{what} -> error: {e}"),
        }
    }

    let path = dir.join("finished-bracket.step");
    k.export_step(&part, &path)?;
    println!("wrote {}", path.display());
    Ok(())
}
