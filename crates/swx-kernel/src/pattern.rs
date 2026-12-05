//! Input checks and copy placements for [`Kernel::mirror`],
//! [`Kernel::pattern_rectangular`], [`Kernel::pattern_circular`] (M6-01a),
//! [`Kernel::pattern_path`] (M6-01b), [`Kernel::pattern_path_aligned`]
//! (M6-01c), [`Kernel::pattern_rectangular_dirs`] (M6-01e),
//! [`Kernel::pattern_rectangular_skip`] (M6-01g) and
//! [`Kernel::pattern_circular_step`] (M6-01h) and
//! [`Kernel::pattern_circular_skip`] (M6-01i) and
//! [`Kernel::pattern_circular_step_skip`] (M6-01p). Plain
//! functions, so they are tested without OCCT; the backend only applies the
//! resulting rigid transforms. [`Kernel::pattern_path_spacing`] (M6-01j),
//! [`Kernel::pattern_path_skip`] (M6-01k),
//! [`Kernel::pattern_path_aligned_spacing`] (M6-01l),
//! [`Kernel::pattern_path_aligned_skip`] (M6-01m),
//! [`Kernel::pattern_path_spacing_skip`] (M6-01n) and
//! [`Kernel::pattern_path_aligned_spacing_skip`] (M6-01o) work the same way.
//!
//! [`Kernel::pattern_path_aligned_skip`]: crate::Kernel::pattern_path_aligned_skip
//! [`Kernel::pattern_path_aligned_spacing_skip`]: crate::Kernel::pattern_path_aligned_spacing_skip
//! [`Kernel::pattern_path_spacing_skip`]: crate::Kernel::pattern_path_spacing_skip
//! [`Kernel::pattern_path_spacing`]: crate::Kernel::pattern_path_spacing
//! [`Kernel::pattern_path_skip`]: crate::Kernel::pattern_path_skip
//! [`Kernel::pattern_path_aligned_spacing`]: crate::Kernel::pattern_path_aligned_spacing
//! [`Kernel::mirror`]: crate::Kernel::mirror
//! [`Kernel::pattern_rectangular`]: crate::Kernel::pattern_rectangular
//! [`Kernel::pattern_circular`]: crate::Kernel::pattern_circular
//! [`Kernel::pattern_path`]: crate::Kernel::pattern_path
//! [`Kernel::pattern_path_aligned`]: crate::Kernel::pattern_path_aligned
//! [`Kernel::pattern_rectangular_dirs`]: crate::Kernel::pattern_rectangular_dirs
//! [`Kernel::pattern_rectangular_skip`]: crate::Kernel::pattern_rectangular_skip
//! [`Kernel::pattern_circular_step`]: crate::Kernel::pattern_circular_step
//! [`Kernel::pattern_circular_skip`]: crate::Kernel::pattern_circular_skip
//! [`Kernel::pattern_circular_step_skip`]: crate::Kernel::pattern_circular_step_skip

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::profile::{finite, normalized, prepare_path, Edge2, EdgeKind, PATTERN_PATH};
use crate::{Axis, KernelError, Point3, Segment2, Workplane};

/// Largest amount a circular pattern's total angle may differ from 2π and
/// still count as a full turn.
pub(crate) const FULL_TURN_TOLERANCE: f64 = 1e-12;

fn invalid(msg: String) -> KernelError {
    KernelError::InvalidInput(msg)
}

fn check_count(name: &str, count: usize) -> Result<(), KernelError> {
    if count == 0 {
        Err(invalid(format!("{name} must be at least 1")))
    } else {
        Ok(())
    }
}

fn check_spacing(name: &str, spacing: f64) -> Result<(), KernelError> {
    finite(name, &[spacing])
}

/// The mirror plane's origin and unit normal, from `plane.origin` and
/// `plane.normal` (`plane.x_dir` is not used). A non-finite origin, or a
/// zero or non-finite normal, is `InvalidInput`.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn prepare_mirror(plane: &Workplane) -> Result<(Point3, [f64; 3]), KernelError> {
    finite("mirror plane origin", &plane.origin)?;
    let normal = normalized("mirror plane normal", plane.normal)?;
    Ok((plane.origin, normal))
}

/// One direction of a rectangular pattern
/// ([`Kernel::pattern_rectangular_dirs`]).
///
/// In a direction with `count` c and `spacing` p, copy i (0-based) sits at
/// offset `k·p` along the normalized `dir`, where `k = i` without
/// `midplane` and `k = i − ⌊(c − 1)/2⌋` with it. So the original (k = 0) is
/// always one of the copies; with `midplane` the copies spread on both
/// sides of it, and with an even count the extra copy is on the positive
/// side.
///
/// [`Kernel::pattern_rectangular_dirs`]: crate::Kernel::pattern_rectangular_dirs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatternDirection {
    /// Direction of the row. Normalized before use; zero or non-finite is
    /// invalid.
    pub dir: [f64; 3],
    /// Number of copies in this direction, the original included; at least 1.
    pub count: usize,
    /// Distance between neighboring copies; must be finite. A negative
    /// spacing runs the row against `dir`.
    pub spacing: f64,
    /// Spread the copies on both sides of the original instead of only on
    /// its positive side.
    pub midplane: bool,
}

/// The step index `k` of copy 0 in a direction: `−⌊(count − 1)/2⌋` with
/// `midplane`, else 0. Copy i then has `k = i + first_step`.
pub(crate) fn first_step(count: usize, midplane: bool) -> f64 {
    if midplane {
        -(((count.saturating_sub(1)) / 2) as f64)
    } else {
        0.0
    }
}

/// The translation of each copy of a rectangular pattern, in row-major
/// order (i outer, j inner): copy (i, j) moves by
/// `i·spacing1·d̂1 + j·spacing2·d̂2`, with `d̂` the normalized directions and
/// `count2 = 1, spacing2 = 0` without `dir2`. The first offset is zero.
///
/// A count of 0, a non-finite spacing, or a zero or non-finite direction is
/// `InvalidInput`.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn rectangular_offsets(
    dir1: [f64; 3],
    count1: usize,
    spacing1: f64,
    dir2: Option<([f64; 3], usize, f64)>,
) -> Result<Vec<[f64; 3]>, KernelError> {
    let plain = |dir, count, spacing| PatternDirection {
        dir,
        count,
        spacing,
        midplane: false,
    };
    rectangular_offsets_dirs(
        plain(dir1, count1, spacing1),
        dir2.map(|(dir, count, spacing)| plain(dir, count, spacing)),
    )
}

/// The translation of each copy of a rectangular pattern with a midplane
/// option per direction, in row-major order (i outer, j inner): copy (i, j)
/// moves by `k1·p1·d̂1 + k2·p2·d̂2`, with `k` as [`PatternDirection`]
/// describes, `d̂` the normalized directions and `count2 = 1, p2 = 0`
/// without `d2`.
///
/// A count of 0, a non-finite spacing, or a zero or non-finite direction, in
/// either direction, is `InvalidInput`.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn rectangular_offsets_dirs(
    d1: PatternDirection,
    d2: Option<PatternDirection>,
) -> Result<Vec<[f64; 3]>, KernelError> {
    let u1 = normalized("pattern direction 1", d1.dir)?;
    check_count("pattern count 1", d1.count)?;
    check_spacing("pattern spacing 1", d1.spacing)?;
    let (u2, count2, spacing2, k2) = match d2 {
        Some(d) => {
            let u = normalized("pattern direction 2", d.dir)?;
            check_count("pattern count 2", d.count)?;
            check_spacing("pattern spacing 2", d.spacing)?;
            (u, d.count, d.spacing, first_step(d.count, d.midplane))
        }
        None => ([0.0; 3], 1, 0.0, 0.0),
    };
    let k1 = first_step(d1.count, d1.midplane);
    let mut offsets = Vec::with_capacity(d1.count.saturating_mul(count2));
    for i in 0..d1.count {
        for j in 0..count2 {
            let a = (i as f64 + k1) * d1.spacing;
            let b = (j as f64 + k2) * spacing2;
            offsets.push([0, 1, 2].map(|k| a * u1[k] + b * u2[k]));
        }
    }
    Ok(offsets)
}

/// The index of the original's copy (k = 0) in a direction: `⌊(count − 1)/2⌋`
/// with `midplane`, else 0.
fn original_index(count: usize, midplane: bool) -> usize {
    if midplane {
        count.saturating_sub(1) / 2
    } else {
        0
    }
}

/// As [`rectangular_offsets_dirs`], without the copies named in `skip`
/// ([`Kernel::pattern_rectangular_skip`], M6-01g): copy (i, j) is the offset
/// at row-major index `i·count2 + j`, and the kept offsets stay in the same
/// order. Naming a copy twice is the same as naming it once.
///
/// Everything [`rectangular_offsets_dirs`] rejects, a skipped copy with
/// `i ≥ count1` or `j ≥ count2` (`count2 = 1` without `d2`), and skipping the
/// original's copy (k1 = k2 = 0, see [`PatternDirection`]) are
/// `InvalidInput`.
///
/// [`Kernel::pattern_rectangular_skip`]: crate::Kernel::pattern_rectangular_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn rectangular_offsets_skip(
    d1: PatternDirection,
    d2: Option<PatternDirection>,
    skip: &[(usize, usize)],
) -> Result<Vec<[f64; 3]>, KernelError> {
    let offsets = rectangular_offsets_dirs(d1, d2)?;
    let count2 = d2.map_or(1, |d| d.count);
    let original = (
        original_index(d1.count, d1.midplane),
        d2.map_or(0, |d| original_index(d.count, d.midplane)),
    );
    let mut kept = vec![true; offsets.len()];
    for &(i, j) in skip {
        if i >= d1.count || j >= count2 {
            return Err(invalid(format!(
                "skipped copy ({i}, {j}) is outside the {} × {count2} pattern",
                d1.count
            )));
        }
        if (i, j) == original {
            return Err(invalid(format!(
                "skipped copy ({i}, {j}) is the original, which can't be skipped"
            )));
        }
        kept[i * count2 + j] = false;
    }
    Ok(offsets
        .into_iter()
        .zip(kept)
        .filter_map(|(offset, keep)| keep.then_some(offset))
        .collect())
}

/// The axis origin, unit axis direction and rotation angle of each copy of
/// a circular pattern. Copy k turns by `k·total/count` when `total_angle`
/// is a full turn (2π within [`FULL_TURN_TOLERANCE`]), so the copies are
/// evenly spaced around the circle without the last landing on the first.
/// Otherwise it turns by `k·total/(count − 1)`, so the last copy lands on
/// `total_angle`; a count of 1 gives the single angle 0.
///
/// A count of 0, a `total_angle` that is not finite, ≤ 0 or above 2π (more
/// than the tolerance), a non-finite axis origin, or a zero or non-finite
/// axis direction is `InvalidInput`.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn circular_angles(
    axis: Axis,
    count: usize,
    total_angle: f64,
) -> Result<(Point3, [f64; 3], Vec<f64>), KernelError> {
    finite("pattern axis origin", &axis.origin)?;
    let dir = normalized("pattern axis direction", axis.dir)?;
    check_count("pattern count", count)?;
    if !total_angle.is_finite() || total_angle <= 0.0 || total_angle > TAU + FULL_TURN_TOLERANCE {
        return Err(invalid(format!(
            "pattern total angle must be in (0, 2π] radians, got {total_angle}"
        )));
    }
    let step = if (total_angle - TAU).abs() <= FULL_TURN_TOLERANCE {
        TAU / count as f64
    } else if count == 1 {
        0.0
    } else {
        total_angle / (count - 1) as f64
    };
    let angles = (0..count).map(|k| k as f64 * step).collect();
    Ok((axis.origin, dir, angles))
}

/// As [`circular_angles`], for a circular pattern with the midplane option
/// ([`Kernel::pattern_circular_midplane`], M6-01f): the same step, but copy
/// i turns by `k·step` with `k = i − ⌊(count − 1)/2⌋`. So copy
/// `⌊(count − 1)/2⌋` is the original (angle 0), the copies spread on both
/// sides of it, and with an even count the extra copy is on the positive
/// side. The same inputs are `InvalidInput` as for [`circular_angles`].
///
/// [`Kernel::pattern_circular_midplane`]: crate::Kernel::pattern_circular_midplane
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn circular_angles_midplane(
    axis: Axis,
    count: usize,
    total_angle: f64,
) -> Result<(Point3, [f64; 3], Vec<f64>), KernelError> {
    let (origin, dir, angles) = circular_angles(axis, count, total_angle)?;
    // `angles[1]` is exactly `1.0 * step`; a count of 1 has no step.
    let step = angles.get(1).copied().unwrap_or(0.0);
    let first = -(((count - 1) / 2) as f64);
    let angles = (0..count).map(|i| (i as f64 + first) * step).collect();
    Ok((origin, dir, angles))
}

/// As [`circular_angles`], without the copies named in `skip`
/// ([`Kernel::pattern_circular_skip`], M6-01i): copy k is the angle at index
/// k, and the kept angles stay in the same order. Naming a copy twice is the
/// same as naming it once.
///
/// Everything [`circular_angles`] rejects, a skipped copy with `k ≥ count`,
/// and skipping copy 0 (the original, `s` unmoved) are `InvalidInput`.
///
/// [`Kernel::pattern_circular_skip`]: crate::Kernel::pattern_circular_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn circular_angles_skip(
    axis: Axis,
    count: usize,
    total_angle: f64,
    skip: &[usize],
) -> Result<(Point3, [f64; 3], Vec<f64>), KernelError> {
    let (origin, dir, angles) = circular_angles(axis, count, total_angle)?;
    let mut kept = vec![true; count];
    for &k in skip {
        if k >= count {
            return Err(invalid(format!(
                "skipped copy {k} is outside the pattern of {count} copies"
            )));
        }
        if k == 0 {
            return Err(invalid(
                "skipped copy 0 is the original, which can't be skipped".to_string(),
            ));
        }
        kept[k] = false;
    }
    let angles = angles
        .into_iter()
        .zip(kept)
        .filter_map(|(angle, keep)| keep.then_some(angle))
        .collect();
    Ok((origin, dir, angles))
}

/// The axis origin, unit axis direction and rotation angle of each copy of
/// a circular pattern given the angle between neighboring copies
/// ([`Kernel::pattern_circular_step`], M6-01h): copy i turns by `k·step`,
/// with `k = i` without `midplane` and `k = i − ⌊(count − 1)/2⌋` with it
/// (as [`first_step`]). So the original (k = 0) is always one of the copies;
/// a negative `step` turns the other way.
///
/// A count of 0, a `step` that is zero or not finite, `(count − 1)·|step|`
/// at or above `2π − FULL_TURN_TOLERANCE` (two copies would land on the same
/// angle), a non-finite axis origin, or a zero or non-finite axis direction
/// is `InvalidInput`.
///
/// [`Kernel::pattern_circular_step`]: crate::Kernel::pattern_circular_step
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn circular_angles_step(
    axis: Axis,
    count: usize,
    step: f64,
    midplane: bool,
) -> Result<(Point3, [f64; 3], Vec<f64>), KernelError> {
    finite("pattern axis origin", &axis.origin)?;
    let dir = normalized("pattern axis direction", axis.dir)?;
    check_count("pattern count", count)?;
    if !step.is_finite() || step == 0.0 {
        return Err(invalid(format!(
            "pattern step angle must be finite and non-zero, got {step}"
        )));
    }
    let span = (count - 1) as f64 * step.abs();
    if span >= TAU - FULL_TURN_TOLERANCE {
        return Err(invalid(format!(
            "pattern copies span {span} radians; (count − 1)·|step| must be below 2π"
        )));
    }
    let first = first_step(count, midplane);
    let angles = (0..count).map(|i| (i as f64 + first) * step).collect();
    Ok((axis.origin, dir, angles))
}

/// As [`circular_angles_step`], without the copies named in `skip`
/// ([`Kernel::pattern_circular_step_skip`], M6-01p): copy i is the angle at
/// index i, and the kept angles stay in the same order. Naming a copy twice
/// is the same as naming it once.
///
/// Everything [`circular_angles_step`] rejects, a skipped copy with
/// `i ≥ count`, and skipping the original (`s` unmoved: index 0 without
/// `midplane`, `⌊(count − 1)/2⌋` with it) are `InvalidInput`.
///
/// [`Kernel::pattern_circular_step_skip`]: crate::Kernel::pattern_circular_step_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn circular_angles_step_skip(
    axis: Axis,
    count: usize,
    step: f64,
    midplane: bool,
    skip: &[usize],
) -> Result<(Point3, [f64; 3], Vec<f64>), KernelError> {
    let (origin, dir, angles) = circular_angles_step(axis, count, step, midplane)?;
    let original = if midplane { (count - 1) / 2 } else { 0 };
    Ok((origin, dir, drop_skipped_keeping(angles, skip, original)?))
}

/// Arc length of one path edge: its length for a line, `radius · |sweep|`
/// for an arc (the arc-length formula `s = rθ`; e.g. Stewart, *Calculus*,
/// §10.2).
fn edge_length(e: &Edge2) -> f64 {
    match e.kind {
        EdgeKind::Line => (e.to[0] - e.from[0]).hypot(e.to[1] - e.from[1]),
        _ => e.radius * e.sweep().abs(),
    }
}

/// The 2D point at arc length `t` (clamped to `0..=len`) along `e`, walked
/// from `e.from` to `e.to`.
fn point_on_edge(e: &Edge2, len: f64, t: f64) -> [f64; 2] {
    let t = t.clamp(0.0, len);
    match e.kind {
        EdgeKind::Line if len > 0.0 => {
            let f = t / len;
            [0, 1].map(|k| e.from[k] + f * (e.to[k] - e.from[k]))
        }
        EdgeKind::Line => e.from,
        _ => {
            let [cx, cy] = e.center;
            let a0 = (e.from[1] - cy).atan2(e.from[0] - cx);
            let a = a0 + e.sweep().signum() * t / e.radius;
            [cx + e.radius * a.cos(), cy + e.radius * a.sin()]
        }
    }
}

/// The translation of each copy of a path pattern: copy k moves by
/// `P(sₖ) − P(0)`, where `P(t)` is the model-space point at arc length `t`
/// along the path (mapped through `plane` as [`Kernel::sweep`] maps its
/// path) and `sₖ = k·L/(count − 1)`, `L` being the path's total length. So
/// the first offset is zero, the last copy sits at the path's end, and a
/// count of 1 gives the single offset zero.
///
/// The path is checked and chained as [`Kernel::sweep`] checks its path
/// (`prepare_path`): from the first segment's start, later segments may run
/// either way. A count of 0, and every path or plane that check rejects
/// (empty, a `Circle`, segments that don't meet, non-finite numbers, a
/// radius ≤ 0, an invalid plane), is `InvalidInput`.
///
/// [`Kernel::sweep`]: crate::Kernel::sweep
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_offsets(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
) -> Result<Vec<[f64; 3]>, KernelError> {
    let (_, _, copies) = path_aligned_placements(plane, path, count)?;
    Ok(copies.into_iter().map(|(_, offset)| offset).collect())
}

/// As [`path_offsets`], without the copies named in `skip`
/// ([`Kernel::pattern_path_skip`], M6-01k): copy k is the offset at index k,
/// and the kept offsets stay in the same order. Naming a copy twice is the
/// same as naming it once.
///
/// Everything [`path_offsets`] rejects, a skipped copy with `k ≥ count`, and
/// skipping copy 0 (the original, `s` unmoved) are `InvalidInput`.
///
/// [`Kernel::pattern_path_skip`]: crate::Kernel::pattern_path_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_offsets_skip(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    skip: &[usize],
) -> Result<Vec<[f64; 3]>, KernelError> {
    drop_skipped(path_offsets(plane, path, count)?, skip)
}

/// `copies` (copy k at index k) without the copies named in `skip`, in the
/// same order. Naming a copy twice is the same as naming it once. A skipped
/// copy with `k ≥ copies.len()`, and skipping copy 0 (the original, `s`
/// unmoved), are `InvalidInput`.
fn drop_skipped<T>(copies: Vec<T>, skip: &[usize]) -> Result<Vec<T>, KernelError> {
    drop_skipped_keeping(copies, skip, 0)
}

/// As [`drop_skipped`], with the original (`s` unmoved, which can't be
/// skipped) at index `original` instead of 0.
fn drop_skipped_keeping<T>(
    copies: Vec<T>,
    skip: &[usize],
    original: usize,
) -> Result<Vec<T>, KernelError> {
    let count = copies.len();
    let mut kept = vec![true; count];
    for &k in skip {
        if k >= count {
            return Err(invalid(format!(
                "skipped copy {k} is outside the pattern of {count} copies"
            )));
        }
        if k == original {
            return Err(invalid(format!(
                "skipped copy {k} is the original, which can't be skipped"
            )));
        }
        kept[k] = false;
    }
    Ok(copies
        .into_iter()
        .zip(kept)
        .filter_map(|(copy, keep)| keep.then_some(copy))
        .collect())
}

/// Largest amount a spaced path pattern's last copy may lie beyond the end
/// of the path ([`path_offsets_spacing`]).
pub(crate) const PATH_SPACING_TOLERANCE: f64 = 1e-9;

/// The spacing checks of a spaced path pattern on a path of length
/// `total`: a `spacing` that is not finite or ≤ 0, and `(count − 1)·spacing`
/// above `total` plus [`PATH_SPACING_TOLERANCE`], are `InvalidInput`.
/// `count` must already be checked to be ≥ 1.
fn check_path_spacing(count: usize, spacing: f64, total: f64) -> Result<(), KernelError> {
    if !spacing.is_finite() || spacing <= 0.0 {
        return Err(invalid(format!(
            "pattern spacing must be finite and > 0, got {spacing}"
        )));
    }
    let span = (count - 1) as f64 * spacing;
    if span > total + PATH_SPACING_TOLERANCE {
        return Err(invalid(format!(
            "pattern copies span {span} along the path, which is only {total} long"
        )));
    }
    Ok(())
}

/// As [`path_offsets`], with the distance between neighboring copies given
/// instead of spreading them over the whole path
/// ([`Kernel::pattern_path_spacing`], M6-01j): `sₖ = k·spacing`, so the
/// first offset is zero and a count of 1 gives the single offset zero.
///
/// Everything [`path_offsets`] rejects, a `spacing` that is not finite or
/// ≤ 0, and `(count − 1)·spacing` above the path length L plus
/// [`PATH_SPACING_TOLERANCE`] (a copy would lie past the end of the path)
/// are `InvalidInput`.
///
/// [`Kernel::pattern_path_spacing`]: crate::Kernel::pattern_path_spacing
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_offsets_spacing(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    spacing: f64,
) -> Result<Vec<[f64; 3]>, KernelError> {
    check_count("pattern count", count)?;
    let prepared = prepare_path(plane, path, PATTERN_PATH)?;
    let edges = &prepared.loops[0];
    let lengths: Vec<f64> = edges.iter().map(edge_length).collect();
    check_path_spacing(count, spacing, lengths.iter().sum())?;
    let start = prepared.point_3d(edges[0].from);
    let last = edges.len() - 1;
    Ok((0..count)
        .map(|k| {
            // The edge holding path length `s`; a joint belongs to the edge
            // ending there, and the last edge takes any rounding overshoot.
            let mut rest = k as f64 * spacing;
            let mut i = 0;
            while i < last && rest > lengths[i] {
                rest -= lengths[i];
                i += 1;
            }
            let q = prepared.point_3d(point_on_edge(&edges[i], lengths[i], rest));
            [0, 1, 2].map(|j| q[j] - start[j])
        })
        .collect())
}

/// As [`path_offsets_spacing`], without the copies named in `skip`
/// ([`Kernel::pattern_path_spacing_skip`], M6-01n): copy k is the offset at
/// index k, and the kept offsets stay in the same order. Naming a copy twice
/// is the same as naming it once.
///
/// Everything [`path_offsets_spacing`] rejects, a skipped copy with
/// `k ≥ count`, and skipping copy 0 (the original, `s` unmoved) are
/// `InvalidInput`.
///
/// [`Kernel::pattern_path_spacing_skip`]: crate::Kernel::pattern_path_spacing_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_offsets_spacing_skip(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    spacing: f64,
    skip: &[usize],
) -> Result<Vec<[f64; 3]>, KernelError> {
    let offsets = path_offsets_spacing(plane, path, count, spacing)?;
    let mut kept = vec![true; count];
    for &k in skip {
        if k >= count {
            return Err(invalid(format!(
                "skipped copy {k} is outside the pattern of {count} copies"
            )));
        }
        if k == 0 {
            return Err(invalid(
                "skipped copy 0 is the original, which can't be skipped".to_string(),
            ));
        }
        kept[k] = false;
    }
    Ok(offsets
        .into_iter()
        .zip(kept)
        .filter_map(|(offset, keep)| keep.then_some(offset))
        .collect())
}

/// One copy of an aligned path pattern: its rotation angle in radians and
/// then its translation.
pub(crate) type AlignedCopy = (f64, [f64; 3]);

/// The placements of a path pattern whose copies turn with the path: the
/// pivot `P(0)`, the unit plane normal, and per copy the rotation angle
/// `θ(sₖ) − θ(0)` about the axis through the pivot along the normal
/// (applied first) and the translation `P(sₖ) − P(0)` (applied second, the
/// same offsets as [`path_offsets`]).
///
/// `θ(t)` is the 2D angle of the path's direction of travel at arc length
/// `t`, measured from the plane's `x_dir` toward `normal × x_dir`: a line's
/// direction, or for an arc the radius angle plus ±π/2 (the tangent of a
/// circle is perpendicular to its radius; e.g. Stewart, *Calculus*, §13.2).
/// Where two segments meet exactly at `sₖ`, the segment ending there gives
/// the tangent. Angles are reduced to (−π, π]; a rotation by a multiple of
/// 2π more is the same placement.
///
/// The same inputs are `InvalidInput` as for [`path_offsets`].
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_aligned_placements(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
) -> Result<(Point3, [f64; 3], Vec<AlignedCopy>), KernelError> {
    check_count("pattern count", count)?;
    let prepared = prepare_path(plane, path, PATTERN_PATH)?;
    let edges = &prepared.loops[0];
    let lengths: Vec<f64> = edges.iter().map(edge_length).collect();
    let total: f64 = lengths.iter().sum();
    let last = edges.len() - 1;
    // The edge index and the arc length into that edge at path length `s`;
    // a joint belongs to the edge ending there.
    let locate = |s: f64| -> (usize, f64) {
        let mut rest = s;
        for (i, &len) in lengths.iter().enumerate() {
            if rest <= len || i == last {
                return (i, rest);
            }
            rest -= len;
        }
        (last, rest)
    };
    let sample = |i: usize, t: f64| -> ([f64; 2], f64) {
        let (e, len) = (&edges[i], lengths[i]);
        (point_on_edge(e, len, t), tangent_on_edge(e, len, t))
    };
    let (_, theta0) = sample(0, 0.0);
    let start = prepared.point_3d(edges[0].from);
    let copies = (0..count)
        .map(|k| {
            let (p, theta) = if k == 0 {
                (edges[0].from, theta0)
            } else if k + 1 == count {
                (edges[last].to, sample(last, lengths[last]).1)
            } else {
                let (i, t) = locate(k as f64 * total / (count - 1) as f64);
                sample(i, t)
            };
            let q = prepared.point_3d(p);
            let offset = [0, 1, 2].map(|i| q[i] - start[i]);
            (wrap_angle(theta - theta0), offset)
        })
        .collect();
    Ok((start, prepared.normal, copies))
}

/// As [`path_aligned_placements`], without the copies named in `skip`
/// ([`Kernel::pattern_path_aligned_skip`], M6-01m): copy k is the placement
/// at index k, and the kept placements stay in the same order. Naming a
/// copy twice is the same as naming it once.
///
/// Everything [`path_aligned_placements`] rejects, a skipped copy with
/// `k ≥ count`, and skipping copy 0 (the original, `s` unmoved) are
/// `InvalidInput`.
///
/// [`Kernel::pattern_path_aligned_skip`]: crate::Kernel::pattern_path_aligned_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_aligned_placements_skip(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    skip: &[usize],
) -> Result<(Point3, [f64; 3], Vec<AlignedCopy>), KernelError> {
    let (origin, dir, copies) = path_aligned_placements(plane, path, count)?;
    Ok((origin, dir, drop_skipped(copies, skip)?))
}

/// As [`path_aligned_placements`], with the distance between neighboring
/// copies given instead of spreading them over the whole path
/// ([`Kernel::pattern_path_aligned_spacing`], M6-01l): `sₖ = k·spacing`, as
/// in [`path_offsets_spacing`]. Copy 0 is not turned or moved, and where two
/// segments meet exactly at `sₖ`, the segment ending there gives the
/// tangent.
///
/// Everything [`path_offsets_spacing`] rejects is `InvalidInput`, in the
/// same order: the count, the path and plane, then the spacing and span.
///
/// [`Kernel::pattern_path_aligned_spacing`]: crate::Kernel::pattern_path_aligned_spacing
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_aligned_placements_spacing(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    spacing: f64,
) -> Result<(Point3, [f64; 3], Vec<AlignedCopy>), KernelError> {
    check_count("pattern count", count)?;
    let prepared = prepare_path(plane, path, PATTERN_PATH)?;
    let edges = &prepared.loops[0];
    let lengths: Vec<f64> = edges.iter().map(edge_length).collect();
    check_path_spacing(count, spacing, lengths.iter().sum())?;
    let last = edges.len() - 1;
    let theta0 = tangent_on_edge(&edges[0], lengths[0], 0.0);
    let start = prepared.point_3d(edges[0].from);
    let copies = (0..count)
        .map(|k| {
            // The edge holding path length `s`; a joint belongs to the edge
            // ending there, and the last edge takes any rounding overshoot.
            let mut rest = k as f64 * spacing;
            let mut i = 0;
            while i < last && rest > lengths[i] {
                rest -= lengths[i];
                i += 1;
            }
            let (e, len) = (&edges[i], lengths[i]);
            let q = prepared.point_3d(point_on_edge(e, len, rest));
            let offset = [0, 1, 2].map(|j| q[j] - start[j]);
            (wrap_angle(tangent_on_edge(e, len, rest) - theta0), offset)
        })
        .collect();
    Ok((start, prepared.normal, copies))
}

/// As [`path_aligned_placements_spacing`], without the copies named in
/// `skip` ([`Kernel::pattern_path_aligned_spacing_skip`], M6-01o): copy k is
/// the placement at index k, and the kept placements stay in the same
/// order. Naming a copy twice is the same as naming it once.
///
/// Everything [`path_aligned_placements_spacing`] rejects, a skipped copy
/// with `k ≥ count`, and skipping copy 0 (the original, `s` unmoved) are
/// `InvalidInput`.
///
/// [`Kernel::pattern_path_aligned_spacing_skip`]: crate::Kernel::pattern_path_aligned_spacing_skip
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_aligned_placements_spacing_skip(
    plane: &Workplane,
    path: &[Segment2],
    count: usize,
    spacing: f64,
    skip: &[usize],
) -> Result<(Point3, [f64; 3], Vec<AlignedCopy>), KernelError> {
    let (origin, dir, copies) = path_aligned_placements_spacing(plane, path, count, spacing)?;
    Ok((origin, dir, drop_skipped(copies, skip)?))
}

/// `a` reduced to (−π, π].
fn wrap_angle(a: f64) -> f64 {
    let r = a.rem_euclid(TAU);
    if r > PI {
        r - TAU
    } else {
        r
    }
}

/// The 2D angle of the direction of travel at arc length `t` (clamped to
/// `0..=len`) along `e`: the line's direction, or for an arc the radius
/// angle turned by +π/2 when counterclockwise and −π/2 when clockwise.
fn tangent_on_edge(e: &Edge2, len: f64, t: f64) -> f64 {
    match e.kind {
        EdgeKind::Line => (e.to[1] - e.from[1]).atan2(e.to[0] - e.from[0]),
        _ => {
            let [cx, cy] = e.center;
            let sign = e.sweep().signum();
            let a0 = (e.from[1] - cy).atan2(e.from[0] - cx);
            a0 + sign * (t.clamp(0.0, len) / e.radius + FRAC_PI_2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    fn is_invalid<T: std::fmt::Debug>(r: Result<T, KernelError>) -> bool {
        matches!(r, Err(KernelError::InvalidInput(_)))
    }

    const X: [f64; 3] = [1.0, 0.0, 0.0];
    const Y: [f64; 3] = [0.0, 1.0, 0.0];
    const Z_AXIS: Axis = Axis {
        origin: [0.0; 3],
        dir: [0.0, 0.0, 1.0],
    };

    #[test]
    fn mirror_normalizes_and_rejects_bad_planes() {
        let plane = Workplane {
            origin: [20.0, 0.0, 0.0],
            x_dir: Y,
            normal: [2.0, 0.0, 0.0],
        };
        assert_eq!(prepare_mirror(&plane).unwrap(), ([20.0, 0.0, 0.0], X));
        for normal in [[0.0; 3], [f64::NAN, 0.0, 1.0], [f64::INFINITY, 0.0, 0.0]] {
            assert!(is_invalid(prepare_mirror(&Workplane { normal, ..plane })));
        }
        for origin in [[f64::NAN, 0.0, 0.0], [0.0, f64::NEG_INFINITY, 0.0]] {
            assert!(is_invalid(prepare_mirror(&Workplane { origin, ..plane })));
        }
    }

    #[test]
    fn rectangular_offsets_are_row_major_from_zero() {
        let o = rectangular_offsets([3.0, 0.0, 0.0], 3, 15.0, Some((Y, 2, 8.0))).unwrap();
        assert_eq!(
            o,
            vec![
                [0.0, 0.0, 0.0],
                [0.0, 8.0, 0.0],
                [15.0, 0.0, 0.0],
                [15.0, 8.0, 0.0],
                [30.0, 0.0, 0.0],
                [30.0, 8.0, 0.0],
            ]
        );
        let single = rectangular_offsets(X, 2, -5.0, None).unwrap();
        assert_eq!(single, vec![[0.0; 3], [-5.0, 0.0, 0.0]]);
    }

    fn pd(dir: [f64; 3], count: usize, spacing: f64, midplane: bool) -> PatternDirection {
        PatternDirection {
            dir,
            count,
            spacing,
            midplane,
        }
    }

    #[test]
    fn first_step_spreads_midplane_copies_around_the_original() {
        let ks = |c: usize, m: bool| {
            (0..c)
                .map(|i| i as f64 + first_step(c, m))
                .collect::<Vec<_>>()
        };
        assert_eq!(ks(1, false), vec![0.0]);
        assert_eq!(ks(4, false), vec![0.0, 1.0, 2.0, 3.0]);
        assert_eq!(ks(1, true), vec![0.0]);
        assert_eq!(ks(2, true), vec![0.0, 1.0]);
        assert_eq!(ks(3, true), vec![-1.0, 0.0, 1.0]);
        assert_eq!(ks(4, true), vec![-1.0, 0.0, 1.0, 2.0]);
    }

    #[test]
    fn rectangular_dirs_midplane_offsets_are_row_major() {
        let o = rectangular_offsets_dirs(
            pd([2.0, 0.0, 0.0], 3, 15.0, true),
            Some(pd(Y, 4, 8.0, true)),
        )
        .unwrap();
        assert_eq!(o.len(), 12);
        assert_eq!(o[0], [-15.0, -8.0, 0.0]);
        assert_eq!(o[1], [-15.0, 0.0, 0.0]);
        assert_eq!(o[5], [0.0, 0.0, 0.0]);
        assert_eq!(o[11], [15.0, 16.0, 0.0]);
        // Midplane in one direction only.
        let o = rectangular_offsets_dirs(pd(X, 3, 15.0, false), Some(pd(Y, 3, 8.0, true))).unwrap();
        assert_eq!(o[0], [0.0, -8.0, 0.0]);
        assert_eq!(o[8], [30.0, 8.0, 0.0]);
        let o = rectangular_offsets_dirs(pd(X, 2, 15.0, true), None).unwrap();
        assert_eq!(o, vec![[0.0; 3], [15.0, 0.0, 0.0]]);
    }

    #[test]
    fn rectangular_dirs_without_midplane_match_rectangular_offsets() {
        let a = rectangular_offsets([3.0, 0.0, 0.0], 3, 15.0, Some((Y, 2, 8.0))).unwrap();
        let b = rectangular_offsets_dirs(
            pd([3.0, 0.0, 0.0], 3, 15.0, false),
            Some(pd(Y, 2, 8.0, false)),
        )
        .unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn rectangular_dirs_reject_bad_input_in_either_direction() {
        let ok = pd(X, 2, 1.0, true);
        let bad = [
            rectangular_offsets_dirs(pd(X, 0, 1.0, true), None),
            rectangular_offsets_dirs(pd(X, 2, f64::NAN, true), None),
            rectangular_offsets_dirs(pd([0.0; 3], 2, 1.0, true), None),
            rectangular_offsets_dirs(ok, Some(pd(Y, 0, 1.0, true))),
            rectangular_offsets_dirs(ok, Some(pd(Y, 2, f64::NAN, true))),
            rectangular_offsets_dirs(ok, Some(pd([0.0; 3], 2, 1.0, true))),
            rectangular_offsets_dirs(ok, Some(pd([f64::INFINITY, 0.0, 0.0], 2, 1.0, false))),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    #[test]
    fn rectangular_skip_drops_named_copies_in_row_major_order() {
        let (d1, d2) = (pd(X, 3, 15.0, false), Some(pd(Y, 2, 8.0, false)));
        let all = rectangular_offsets_dirs(d1, d2).unwrap();
        assert_eq!(rectangular_offsets_skip(d1, d2, &[]).unwrap(), all);
        let o = rectangular_offsets_skip(d1, d2, &[(1, 0), (2, 1)]).unwrap();
        assert_eq!(
            o,
            vec![
                [0.0, 0.0, 0.0],
                [0.0, 8.0, 0.0],
                [15.0, 8.0, 0.0],
                [30.0, 0.0, 0.0],
            ]
        );
        // A duplicate is the same as naming the copy once.
        assert_eq!(
            rectangular_offsets_skip(d1, d2, &[(1, 0), (1, 0)]).unwrap(),
            rectangular_offsets_skip(d1, d2, &[(1, 0)]).unwrap()
        );
        assert_eq!(
            rectangular_offsets_skip(d1, d2, &[(1, 0)]).unwrap().len(),
            5
        );
        // Midplane: the original is copy (1, 0), so copy (0, 0) may be skipped.
        let o = rectangular_offsets_skip(pd(X, 3, 15.0, true), None, &[(0, 0)]).unwrap();
        assert_eq!(o, vec![[0.0; 3], [15.0, 0.0, 0.0]]);
        // Midplane in direction 2 only: the original is copy (0, 1).
        let o =
            rectangular_offsets_skip(pd(X, 2, 15.0, false), Some(pd(Y, 3, 8.0, true)), &[(0, 0)])
                .unwrap();
        assert_eq!(o.len(), 5);
        assert_eq!(o[0], [0.0; 3]);
    }

    #[test]
    fn rectangular_skip_rejects_out_of_range_and_the_original() {
        let (d1, d2) = (pd(X, 3, 15.0, false), Some(pd(Y, 2, 8.0, false)));
        let bad = [
            rectangular_offsets_skip(d1, d2, &[(0, 0)]),
            rectangular_offsets_skip(d1, d2, &[(3, 0)]),
            rectangular_offsets_skip(d1, d2, &[(0, 2)]),
            rectangular_offsets_skip(d1, d2, &[(1, 0), (0, 0)]),
            rectangular_offsets_skip(d1, None, &[(1, 1)]),
            rectangular_offsets_skip(pd(X, 3, 15.0, true), None, &[(1, 0)]),
            rectangular_offsets_skip(pd(X, 0, 15.0, false), None, &[]),
            rectangular_offsets_skip(d1, Some(pd([0.0; 3], 2, 8.0, false)), &[]),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    #[test]
    fn rectangular_rejects_bad_counts_spacings_and_directions() {
        let bad = [
            rectangular_offsets(X, 0, 1.0, None),
            rectangular_offsets(X, 2, f64::NAN, None),
            rectangular_offsets(X, 2, f64::INFINITY, None),
            rectangular_offsets([0.0; 3], 2, 1.0, None),
            rectangular_offsets([f64::NAN, 0.0, 0.0], 2, 1.0, None),
            rectangular_offsets(X, 2, 1.0, Some((Y, 0, 1.0))),
            rectangular_offsets(X, 2, 1.0, Some((Y, 2, f64::NEG_INFINITY))),
            rectangular_offsets(X, 2, 1.0, Some(([0.0; 3], 2, 1.0))),
            rectangular_offsets(X, 2, 1.0, Some(([0.0, f64::INFINITY, 0.0], 2, 1.0))),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    #[test]
    fn circular_full_turn_and_partial_spacing() {
        let (_, dir, a) = circular_angles(
            Axis {
                dir: [0.0, 0.0, 4.0],
                ..Z_AXIS
            },
            6,
            TAU,
        )
        .unwrap();
        assert_eq!(dir, [0.0, 0.0, 1.0]);
        assert_eq!(a.len(), 6);
        assert!((a[1] - PI / 3.0).abs() < 1e-15 && (a[5] - 5.0 * PI / 3.0).abs() < 1e-15);
        // Within the tolerance above 2π still counts as a full turn.
        let (_, _, a) = circular_angles(Z_AXIS, 4, TAU + 0.5e-12).unwrap();
        assert!((a[1] - FRAC_PI_2).abs() < 1e-15);
        let (_, _, a) = circular_angles(Z_AXIS, 3, FRAC_PI_2).unwrap();
        assert_eq!(a, vec![0.0, FRAC_PI_2 / 2.0, FRAC_PI_2]);
        let (_, _, a) = circular_angles(Z_AXIS, 1, PI).unwrap();
        assert_eq!(a, vec![0.0]);
    }

    #[test]
    fn circular_rejects_bad_counts_angles_and_axes() {
        let bad = [
            circular_angles(Z_AXIS, 0, TAU),
            circular_angles(Z_AXIS, 3, 0.0),
            circular_angles(Z_AXIS, 3, -1.0),
            circular_angles(Z_AXIS, 3, TAU + 1e-9),
            circular_angles(Z_AXIS, 3, f64::NAN),
            circular_angles(Z_AXIS, 3, f64::INFINITY),
            circular_angles(
                Axis {
                    dir: [0.0; 3],
                    ..Z_AXIS
                },
                3,
                PI,
            ),
            circular_angles(
                Axis {
                    dir: [0.0, f64::NAN, 1.0],
                    ..Z_AXIS
                },
                3,
                PI,
            ),
            circular_angles(
                Axis {
                    origin: [f64::INFINITY, 0.0, 0.0],
                    ..Z_AXIS
                },
                3,
                PI,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    fn midplane_angles(count: usize, total: f64) -> Vec<f64> {
        circular_angles_midplane(Z_AXIS, count, total).unwrap().2
    }

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!(
                (a - e).abs() <= 1e-15,
                "expected {expected:?}, got {actual:?}"
            );
        }
    }

    #[test]
    fn circular_midplane_centers_partial_and_full_turns() {
        let q = FRAC_PI_2;
        assert_close(&midplane_angles(1, q), &[0.0]);
        assert_close(&midplane_angles(2, q), &[0.0, q]);
        assert_close(&midplane_angles(3, q), &[-q / 2.0, 0.0, q / 2.0]);
        assert_close(
            &midplane_angles(4, q),
            &[-PI / 6.0, 0.0, PI / 6.0, PI / 3.0],
        );
        assert_close(&midplane_angles(1, TAU), &[0.0]);
        assert_close(&midplane_angles(2, TAU), &[0.0, PI]);
        assert_close(&midplane_angles(3, TAU), &[-TAU / 3.0, 0.0, TAU / 3.0]);
        assert_close(&midplane_angles(4, TAU), &[-FRAC_PI_2, 0.0, FRAC_PI_2, PI]);
        let six = midplane_angles(6, TAU);
        assert!((six[0] + 2.0 * PI / 3.0).abs() <= 1e-15 && (six[5] - PI).abs() <= 1e-15);
    }

    #[test]
    fn circular_midplane_rejects_what_circular_rejects() {
        let bad = [
            circular_angles_midplane(Z_AXIS, 0, TAU),
            circular_angles_midplane(Z_AXIS, 3, 0.0),
            circular_angles_midplane(Z_AXIS, 3, 7.0),
            circular_angles_midplane(Z_AXIS, 3, f64::NAN),
            circular_angles_midplane(
                Axis {
                    dir: [0.0; 3],
                    ..Z_AXIS
                },
                3,
                PI,
            ),
            circular_angles_midplane(
                Axis {
                    origin: [f64::NAN, 0.0, 0.0],
                    ..Z_AXIS
                },
                3,
                PI,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    fn skip_angles(count: usize, total: f64, skip: &[usize]) -> Vec<f64> {
        circular_angles_skip(Z_AXIS, count, total, skip).unwrap().2
    }

    #[test]
    fn circular_skip_drops_named_copies_in_order() {
        let all = circular_angles(Z_AXIS, 6, TAU).unwrap();
        assert_eq!(circular_angles_skip(Z_AXIS, 6, TAU, &[]).unwrap(), all);
        assert_close(
            &skip_angles(6, TAU, &[1, 4]),
            &[0.0, 2.0 * PI / 3.0, PI, 5.0 * PI / 3.0],
        );
        assert_close(&skip_angles(3, FRAC_PI_2, &[2]), &[0.0, FRAC_PI_2 / 2.0]);
        // A duplicate or a different order changes nothing.
        assert_eq!(
            skip_angles(6, TAU, &[4, 1, 4]),
            skip_angles(6, TAU, &[1, 4])
        );
        // Every copy but the original can go.
        assert_close(&skip_angles(4, TAU, &[1, 2, 3]), &[0.0]);
    }

    #[test]
    fn circular_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let bad = [
            circular_angles_skip(Z_AXIS, 6, TAU, &[0]),
            circular_angles_skip(Z_AXIS, 6, TAU, &[6]),
            circular_angles_skip(Z_AXIS, 6, TAU, &[1, 0]),
            circular_angles_skip(Z_AXIS, 1, PI, &[1]),
            circular_angles_skip(Z_AXIS, 0, TAU, &[]),
            circular_angles_skip(Z_AXIS, 3, 7.0, &[1]),
            circular_angles_skip(
                Axis {
                    dir: [0.0; 3],
                    ..Z_AXIS
                },
                3,
                PI,
                &[1],
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    fn step_angles(count: usize, step: f64, midplane: bool) -> Vec<f64> {
        let (origin, dir, angles) = circular_angles_step(Z_AXIS, count, step, midplane).unwrap();
        assert_eq!((origin, dir), ([0.0; 3], [0.0, 0.0, 1.0]));
        angles
    }

    #[test]
    fn circular_step_angles_with_and_without_midplane() {
        let s = PI / 6.0;
        assert_close(&step_angles(1, s, false), &[0.0]);
        assert_close(&step_angles(1, s, true), &[0.0]);
        assert_close(&step_angles(2, s, false), &[0.0, s]);
        assert_close(&step_angles(2, s, true), &[0.0, s]);
        assert_close(&step_angles(3, s, false), &[0.0, s, 2.0 * s]);
        assert_close(&step_angles(3, s, true), &[-s, 0.0, s]);
        assert_close(&step_angles(4, s, true), &[-s, 0.0, s, 2.0 * s]);
        // A negative step turns the other way; 3·π/2 is below a full turn.
        let q = -FRAC_PI_2;
        assert_close(&step_angles(4, q, false), &[0.0, q, 2.0 * q, 3.0 * q]);
        assert_close(&step_angles(3, q, true), &[-q, 0.0, q]);
    }

    #[test]
    fn circular_step_skip_drops_named_copies_in_order() {
        let (q, s) = (FRAC_PI_2, PI / 6.0);
        let skip = |count, step, mid, k: &[usize]| {
            circular_angles_step_skip(Z_AXIS, count, step, mid, k).unwrap()
        };
        for (count, step, mid) in [(4, q, false), (3, s, true), (4, s, true)] {
            let all = circular_angles_step(Z_AXIS, count, step, mid).unwrap();
            assert_eq!(skip(count, step, mid, &[]), all);
        }
        // Without midplane: skip 2 leaves 0°, 90°, 270°.
        let (origin, dir, a) = skip(4, q, false, &[2]);
        assert_eq!((origin, dir), (Z_AXIS.origin, [0.0, 0.0, 1.0]));
        assert_close(&a, &[0.0, q, 3.0 * q]);
        assert_eq!(skip(4, q, false, &[2, 3, 2]), skip(4, q, false, &[2, 3]));
        assert_close(&skip(4, q, false, &[2, 3]).2, &[0.0, q]);
        // Midplane, count 3: the original is index 1; skip 0 leaves 0°, 30°.
        assert_close(&skip(3, s, true, &[0]).2, &[0.0, s]);
        assert_close(&skip(3, s, true, &[2]).2, &[-s, 0.0]);
        // Midplane, even count 4: the original is index 1; copy 0 can go.
        assert_close(&skip(4, s, true, &[0, 3]).2, &[0.0, s]);
    }

    #[test]
    fn circular_step_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let (q, s) = (FRAC_PI_2, PI / 6.0);
        let f =
            |count, step, mid, k: &[usize]| circular_angles_step_skip(Z_AXIS, count, step, mid, k);
        for r in [
            f(4, q, false, &[0]),
            f(4, q, false, &[4]),
            f(4, q, false, &[2, 0]),
            f(3, s, true, &[1]),
            f(4, s, true, &[1]),
            f(3, s, true, &[3]),
            f(1, q, true, &[0]),
            f(0, q, false, &[]),
            f(3, 0.0, false, &[]),
            f(3, f64::NAN, true, &[]),
            f(5, q, false, &[]),
            circular_angles_step_skip(
                Axis {
                    dir: [0.0; 3],
                    ..Z_AXIS
                },
                3,
                s,
                false,
                &[1],
            ),
        ] {
            assert!(matches!(r, Err(KernelError::InvalidInput(_))), "{r:?}");
        }
        assert_eq!(
            message(f(3, s, true, &[1])),
            "skipped copy 1 is the original, which can't be skipped"
        );
    }

    #[test]
    fn circular_step_rejects_bad_counts_steps_spans_and_axes() {
        let bad = [
            circular_angles_step(Z_AXIS, 0, 0.5, false),
            circular_angles_step(Z_AXIS, 3, 0.0, false),
            circular_angles_step(Z_AXIS, 3, f64::NAN, true),
            circular_angles_step(Z_AXIS, 3, f64::INFINITY, false),
            circular_angles_step(Z_AXIS, 5, FRAC_PI_2, false),
            circular_angles_step(Z_AXIS, 5, -FRAC_PI_2, true),
            circular_angles_step(Z_AXIS, 2, TAU, false),
            circular_angles_step(
                Axis {
                    dir: [0.0; 3],
                    ..Z_AXIS
                },
                3,
                0.5,
                false,
            ),
            circular_angles_step(
                Axis {
                    origin: [f64::NAN, 0.0, 0.0],
                    ..Z_AXIS
                },
                3,
                0.5,
                false,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
        // Just below a full turn is fine; a count of 1 never spans anything.
        assert!(circular_angles_step(Z_AXIS, 2, TAU - 1e-9, false).is_ok());
        assert!(circular_angles_step(Z_AXIS, 1, 100.0, false).is_ok());
    }

    fn line(start: [f64; 2], end: [f64; 2]) -> Segment2 {
        Segment2::Line { start, end }
    }

    /// `Line (0,0)→(30,0)` then a quarter arc centered (30,10), radius 10,
    /// from −π/2 to 0, ending at (40,10).
    fn line_then_arc() -> Vec<Segment2> {
        vec![
            line([0.0, 0.0], [30.0, 0.0]),
            Segment2::Arc {
                center: [30.0, 10.0],
                radius: 10.0,
                start_angle: -FRAC_PI_2,
                end_angle: 0.0,
            },
        ]
    }

    fn assert_offset(actual: [f64; 3], expected: [f64; 3]) {
        for k in 0..3 {
            assert!(
                (actual[k] - expected[k]).abs() <= 1e-9,
                "expected {expected:?}, got {actual:?}"
            );
        }
    }

    #[test]
    fn path_offsets_along_a_line_then_an_arc() {
        let xy = Workplane::XY;
        let l = 30.0 + 5.0 * PI;
        let o = path_offsets(&xy, &line_then_arc(), 3).unwrap();
        assert_eq!(o.len(), 3);
        assert_offset(o[0], [0.0; 3]);
        assert_offset(o[1], [l / 2.0, 0.0, 0.0]);
        assert_offset(o[2], [40.0, 10.0, 0.0]);
        let o = path_offsets(&xy, &line_then_arc(), 5).unwrap();
        let phi = (3.0 * l / 4.0 - 30.0) / 10.0;
        assert_offset(
            o[3],
            [30.0 + 10.0 * phi.sin(), 10.0 - 10.0 * phi.cos(), 0.0],
        );
        assert_eq!(
            path_offsets(&xy, &line_then_arc(), 1).unwrap(),
            vec![[0.0; 3]]
        );
    }

    #[test]
    fn path_offsets_follow_a_segment_given_end_first() {
        let path = [
            line([0.0, 0.0], [30.0, 0.0]),
            line([30.0, 20.0], [30.0, 0.0]),
        ];
        let o = path_offsets(&Workplane::XY, &path, 3).unwrap();
        assert_offset(o[0], [0.0; 3]);
        assert_offset(o[1], [25.0, 0.0, 0.0]);
        assert_offset(o[2], [30.0, 20.0, 0.0]);
    }

    #[test]
    fn path_offsets_reject_bad_counts_paths_and_planes() {
        let xy = Workplane::XY;
        let ok = line_then_arc();
        let arc = |radius: f64| Segment2::Arc {
            center: [0.0, 0.0],
            radius,
            start_angle: 0.0,
            end_angle: 1.0,
        };
        let circle = Segment2::Circle {
            center: [0.0, 0.0],
            radius: 5.0,
        };
        let bad = [
            path_offsets(&xy, &ok, 0),
            path_offsets(&xy, &[], 3),
            path_offsets(&xy, &[circle], 3),
            path_offsets(&xy, &[line([0.0, 0.0], [1.0, 0.0]), circle], 3),
            path_offsets(
                &xy,
                &[line([0.0, 0.0], [1.0, 0.0]), line([5.0, 5.0], [6.0, 5.0])],
                3,
            ),
            path_offsets(&xy, &[line([f64::NAN, 0.0], [1.0, 0.0])], 3),
            path_offsets(&xy, &[line([0.0, 0.0], [f64::INFINITY, 0.0])], 3),
            path_offsets(&xy, &[arc(0.0)], 3),
            path_offsets(&xy, &[arc(-2.0)], 3),
            path_offsets(
                &Workplane {
                    normal: [0.0; 3],
                    ..xy
                },
                &ok,
                3,
            ),
            path_offsets(
                &Workplane {
                    x_dir: [0.0, 0.0, 1.0],
                    ..xy
                },
                &ok,
                3,
            ),
            path_offsets(
                &Workplane {
                    origin: [f64::NAN, 0.0, 0.0],
                    ..xy
                },
                &ok,
                3,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    #[test]
    fn path_skip_drops_named_copies_in_order() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let all = path_offsets(&xy, &path, 4).unwrap();
        assert_eq!(path_offsets_skip(&xy, &path, 4, &[]).unwrap(), all);
        assert_eq!(
            path_offsets_skip(&xy, &path, 4, &[2]).unwrap(),
            vec![all[0], all[1], all[3]]
        );
        assert_eq!(
            path_offsets_skip(&xy, &path, 4, &[1, 2]).unwrap(),
            vec![all[0], all[3]]
        );
        assert_eq!(
            path_offsets_skip(&xy, &path, 4, &[2, 1, 2]).unwrap(),
            path_offsets_skip(&xy, &path, 4, &[1, 2]).unwrap()
        );
        assert_eq!(
            path_offsets_skip(&xy, &path, 4, &[1, 2, 3]).unwrap(),
            vec![[0.0; 3]]
        );
    }

    #[test]
    fn path_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        for r in [
            path_offsets_skip(&xy, &path, 4, &[0]),
            path_offsets_skip(&xy, &path, 4, &[4]),
            path_offsets_skip(&xy, &path, 4, &[1, 0]),
            path_offsets_skip(&xy, &path, 1, &[1]),
            path_offsets_skip(&xy, &path, 0, &[]),
            path_offsets_skip(&xy, &[], 4, &[1]),
        ] {
            assert!(matches!(r, Err(KernelError::InvalidInput(_))), "{r:?}");
        }
    }

    #[test]
    fn aligned_skip_drops_named_copies_in_order() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let all = path_aligned_placements(&xy, &path, 4).unwrap();
        let skip = |s: &[usize]| path_aligned_placements_skip(&xy, &path, 4, s).unwrap();
        assert_eq!(skip(&[]), all);
        let (origin, dir, one) = skip(&[1]);
        assert_eq!((origin, dir), (all.0, all.1));
        assert_eq!(one, vec![all.2[0], all.2[2], all.2[3]]);
        assert_eq!(skip(&[1, 2]).2, vec![all.2[0], all.2[3]]);
        assert_eq!(skip(&[2, 1, 2]), skip(&[1, 2]));
        assert_eq!(skip(&[1, 2, 3]).2, vec![(0.0, [0.0; 3])]);
    }

    #[test]
    fn aligned_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        for r in [
            path_aligned_placements_skip(&xy, &path, 4, &[0]),
            path_aligned_placements_skip(&xy, &path, 4, &[4]),
            path_aligned_placements_skip(&xy, &path, 4, &[2, 0]),
            path_aligned_placements_skip(&xy, &path, 1, &[1]),
            path_aligned_placements_skip(&xy, &path, 0, &[]),
            path_aligned_placements_skip(&xy, &[], 4, &[1]),
        ] {
            assert!(matches!(r, Err(KernelError::InvalidInput(_))), "{r:?}");
        }
    }

    /// The point at arc length `s` past the line on `line_then_arc`, as an
    /// offset from the path's start.
    fn on_arc(s: f64) -> [f64; 3] {
        let phi = s / 10.0;
        [30.0 + 10.0 * phi.sin(), 10.0 - 10.0 * phi.cos(), 0.0]
    }

    #[test]
    fn path_offsets_spacing_counts_one_to_four() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let o = |count, spacing| path_offsets_spacing(&xy, &path, count, spacing).unwrap();
        assert_eq!(o(1, 12.0), vec![[0.0; 3]]);
        let two = o(2, 12.0);
        assert_offset(two[1], [12.0, 0.0, 0.0]);
        let three = o(3, 12.0);
        assert_offset(three[2], [24.0, 0.0, 0.0]);
        let four = o(4, 12.0);
        assert_eq!(four.len(), 4);
        assert_offset(four[0], [0.0; 3]);
        assert_offset(four[1], [12.0, 0.0, 0.0]);
        assert_offset(four[2], [24.0, 0.0, 0.0]);
        assert_offset(four[3], on_arc(6.0));
        let fifteen = o(4, 15.0);
        assert_offset(fifteen[2], [30.0, 0.0, 0.0]);
        assert_offset(fifteen[3], on_arc(15.0));
    }

    #[test]
    fn path_offsets_spacing_may_end_exactly_at_the_path_end() {
        let xy = Workplane::XY;
        let l = 30.0 + 5.0 * PI;
        let o = path_offsets_spacing(&xy, &line_then_arc(), 3, l / 2.0).unwrap();
        assert_offset(o[1], [l / 2.0, 0.0, 0.0]);
        assert_offset(o[2], [40.0, 10.0, 0.0]);
        // Within the tolerance past the end still counts as on the path.
        let o = path_offsets_spacing(&xy, &line_then_arc(), 2, l + 0.5e-9).unwrap();
        assert_offset(o[1], [40.0, 10.0, 0.0]);
    }

    #[test]
    fn spacing_skip_drops_named_copies_in_order() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let all = path_offsets_spacing(&xy, &path, 4, 15.0).unwrap();
        let skip = |s: &[usize]| path_offsets_spacing_skip(&xy, &path, 4, 15.0, s).unwrap();
        assert_eq!(skip(&[]), all);
        assert_eq!(skip(&[2]), vec![all[0], all[1], all[3]]);
        assert_eq!(skip(&[1, 3]), vec![all[0], all[2]]);
        assert_eq!(skip(&[3, 1, 3]), skip(&[1, 3]));
        assert_eq!(skip(&[1, 2, 3]), vec![[0.0; 3]]);
    }

    #[test]
    fn spacing_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        for r in [
            path_offsets_spacing_skip(&xy, &path, 4, 15.0, &[0]),
            path_offsets_spacing_skip(&xy, &path, 4, 15.0, &[4]),
            path_offsets_spacing_skip(&xy, &path, 4, 15.0, &[2, 0]),
            path_offsets_spacing_skip(&xy, &path, 1, 15.0, &[1]),
            path_offsets_spacing_skip(&xy, &path, 0, 15.0, &[]),
            path_offsets_spacing_skip(&xy, &path, 5, 12.0, &[]),
            path_offsets_spacing_skip(&xy, &path, 4, 0.0, &[]),
            path_offsets_spacing_skip(&xy, &path, 4, -1.0, &[]),
            path_offsets_spacing_skip(&xy, &path, 4, f64::NAN, &[]),
            path_offsets_spacing_skip(&xy, &[], 4, 15.0, &[1]),
        ] {
            assert!(matches!(r, Err(KernelError::InvalidInput(_))), "{r:?}");
        }
    }

    #[test]
    fn aligned_spacing_skip_drops_named_copies_in_order() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let all = path_aligned_placements_spacing(&xy, &path, 4, 15.0).unwrap();
        let skip =
            |s: &[usize]| path_aligned_placements_spacing_skip(&xy, &path, 4, 15.0, s).unwrap();
        assert_eq!(skip(&[]), all);
        let (origin, dir, one) = skip(&[2]);
        assert_eq!((origin, dir), (all.0, all.1));
        assert_eq!(one, vec![all.2[0], all.2[1], all.2[3]]);
        assert_eq!(skip(&[1, 3]).2, vec![all.2[0], all.2[2]]);
        assert_eq!(skip(&[3, 1, 3]), skip(&[1, 3]));
        assert_eq!(skip(&[1, 2, 3]).2, vec![(0.0, [0.0; 3])]);
    }

    #[test]
    fn aligned_spacing_skip_rejects_out_of_range_the_original_and_bad_inputs() {
        let xy = Workplane::XY;
        let path = line_then_arc();
        let f = |count, spacing, s: &[usize]| {
            path_aligned_placements_spacing_skip(&xy, &path, count, spacing, s)
        };
        for r in [
            f(4, 15.0, &[0]),
            f(4, 15.0, &[4]),
            f(4, 15.0, &[2, 0]),
            f(1, 15.0, &[1]),
            f(0, 15.0, &[]),
            f(5, 12.0, &[]),
            f(4, 0.0, &[]),
            f(4, -1.0, &[]),
            f(4, f64::NAN, &[]),
            f(4, f64::INFINITY, &[]),
            path_aligned_placements_spacing_skip(&xy, &[], 4, 15.0, &[1]),
        ] {
            assert!(matches!(r, Err(KernelError::InvalidInput(_))), "{r:?}");
        }
    }

    #[test]
    fn path_offsets_spacing_rejects_bad_spacings_spans_and_paths() {
        let xy = Workplane::XY;
        let ok = line_then_arc();
        let l = 30.0 + 5.0 * PI;
        let bad = [
            path_offsets_spacing(&xy, &ok, 5, 12.0),
            path_offsets_spacing(&xy, &ok, 2, l + 1e-8),
            path_offsets_spacing(&xy, &ok, 4, 0.0),
            path_offsets_spacing(&xy, &ok, 4, -1.0),
            path_offsets_spacing(&xy, &ok, 4, f64::NAN),
            path_offsets_spacing(&xy, &ok, 4, f64::INFINITY),
            path_offsets_spacing(&xy, &ok, 0, 12.0),
            path_offsets_spacing(&xy, &[], 4, 12.0),
            path_offsets_spacing(
                &Workplane {
                    normal: [0.0; 3],
                    ..xy
                },
                &ok,
                4,
                12.0,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    fn aligned_spacing(count: usize, spacing: f64) -> Vec<AlignedCopy> {
        let (pivot, normal, copies) =
            path_aligned_placements_spacing(&Workplane::XY, &line_then_arc(), count, spacing)
                .unwrap();
        assert_eq!((pivot, normal), ([0.0; 3], [0.0, 0.0, 1.0]));
        copies
    }

    #[test]
    fn aligned_spacing_counts_one_to_four_and_the_joint() {
        assert_eq!(aligned_spacing(1, 15.0), vec![(0.0, [0.0; 3])]);
        let c = aligned_spacing(4, 15.0);
        assert_eq!(c.len(), 4);
        let expected = [
            (0.0, [0.0; 3]),
            (0.0, [15.0, 0.0, 0.0]),
            // On the joint: the line's tangent, not turned.
            (0.0, [30.0, 0.0, 0.0]),
            (1.5, on_arc(15.0)),
        ];
        for ((angle, offset), (ea, eo)) in c.into_iter().zip(expected) {
            assert!((angle - ea).abs() <= 1e-12, "angle {angle} vs {ea}");
            assert_offset(offset, eo);
        }
        let c = aligned_spacing(3, 20.0);
        assert!((c[2].0 - 1.0).abs() <= 1e-12);
        assert_offset(c[2].1, on_arc(10.0));
        // The offsets are those of `path_offsets_spacing`.
        let plain = path_offsets_spacing(&Workplane::XY, &line_then_arc(), 3, 20.0).unwrap();
        assert_eq!(c.iter().map(|&(_, o)| o).collect::<Vec<_>>(), plain);
    }

    #[test]
    fn aligned_spacing_may_end_exactly_at_the_path_end() {
        let l = 30.0 + 5.0 * PI;
        let c = aligned_spacing(2, l);
        assert!((c[1].0 - FRAC_PI_2).abs() <= 1e-12);
        assert_offset(c[1].1, [40.0, 10.0, 0.0]);
        let (_, _, aligned) = path_aligned_placements(&Workplane::XY, &line_then_arc(), 2).unwrap();
        assert!((c[1].0 - aligned[1].0).abs() <= 1e-12);
    }

    #[test]
    fn aligned_spacing_rejects_what_spacing_rejects() {
        let xy = Workplane::XY;
        let ok = line_then_arc();
        let l = 30.0 + 5.0 * PI;
        let bad = [
            path_aligned_placements_spacing(&xy, &ok, 5, 12.0),
            path_aligned_placements_spacing(&xy, &ok, 2, l + 1e-8),
            path_aligned_placements_spacing(&xy, &ok, 4, 0.0),
            path_aligned_placements_spacing(&xy, &ok, 4, -1.0),
            path_aligned_placements_spacing(&xy, &ok, 4, f64::NAN),
            path_aligned_placements_spacing(&xy, &ok, 4, f64::INFINITY),
            path_aligned_placements_spacing(&xy, &ok, 0, 12.0),
            path_aligned_placements_spacing(&xy, &[], 4, 12.0),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    fn angles(plane: &Workplane, path: &[Segment2], count: usize) -> Vec<f64> {
        let (_, _, copies) = path_aligned_placements(plane, path, count).unwrap();
        copies.into_iter().map(|(a, _)| a).collect()
    }

    fn assert_angles(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!(
                (a - e).abs() <= 1e-9,
                "expected {expected:?}, got {actual:?}"
            );
        }
    }

    #[test]
    fn aligned_placements_along_a_line_then_an_arc() {
        let xy = Workplane::XY;
        let l = 30.0 + 5.0 * PI;
        let (pivot, normal, copies) = path_aligned_placements(&xy, &line_then_arc(), 3).unwrap();
        assert_eq!(pivot, [0.0; 3]);
        assert_eq!(normal, [0.0, 0.0, 1.0]);
        assert_angles(
            &copies.iter().map(|c| c.0).collect::<Vec<_>>(),
            &[0.0, 0.0, FRAC_PI_2],
        );
        assert_offset(copies[0].1, [0.0; 3]);
        assert_offset(copies[1].1, [l / 2.0, 0.0, 0.0]);
        assert_offset(copies[2].1, [40.0, 10.0, 0.0]);
        let phi = (3.0 * l / 4.0 - 30.0) / 10.0;
        assert!((angles(&xy, &line_then_arc(), 5)[3] - phi).abs() <= 1e-9);
        assert_angles(&angles(&xy, &line_then_arc(), 1), &[0.0]);
    }

    #[test]
    fn aligned_placements_turn_at_a_joint_given_end_first() {
        let path = [
            line([0.0, 0.0], [30.0, 0.0]),
            line([30.0, 20.0], [30.0, 0.0]),
        ];
        assert_angles(&angles(&Workplane::XY, &path, 3), &[0.0, 0.0, FRAC_PI_2]);
        // L = 50, so count 6 puts copy 3 exactly on the joint at s = 30:
        // the segment ending there (along +X) gives the tangent.
        assert_angles(
            &angles(&Workplane::XY, &path, 6),
            &[0.0, 0.0, 0.0, 0.0, FRAC_PI_2, FRAC_PI_2],
        );
    }

    #[test]
    fn aligned_placements_never_turn_on_a_straight_path() {
        let path = [line([10.0, 0.0], [0.0, 0.0])];
        assert_angles(&angles(&Workplane::XY, &path, 2), &[0.0, 0.0]);
    }

    #[test]
    fn aligned_placements_reject_what_path_offsets_rejects() {
        let xy = Workplane::XY;
        let circle = Segment2::Circle {
            center: [0.0, 0.0],
            radius: 5.0,
        };
        let bad = [
            path_aligned_placements(&xy, &line_then_arc(), 0),
            path_aligned_placements(&xy, &[], 3),
            path_aligned_placements(&xy, &[circle], 3),
            path_aligned_placements(
                &xy,
                &[line([0.0, 0.0], [1.0, 0.0]), line([5.0, 5.0], [6.0, 5.0])],
                3,
            ),
            path_aligned_placements(&xy, &[line([f64::NAN, 0.0], [1.0, 0.0])], 3),
            path_aligned_placements(
                &xy,
                &[Segment2::Arc {
                    center: [0.0, 0.0],
                    radius: 0.0,
                    start_angle: 0.0,
                    end_angle: 1.0,
                }],
                3,
            ),
            path_aligned_placements(
                &Workplane {
                    normal: [0.0; 3],
                    ..xy
                },
                &line_then_arc(),
                3,
            ),
        ];
        for (n, r) in bad.into_iter().enumerate() {
            assert!(is_invalid(r), "case {n}");
        }
    }

    /// The message of an `InvalidInput` error; panics on anything else.
    fn message<T: std::fmt::Debug>(r: Result<T, KernelError>) -> String {
        match r {
            Err(KernelError::InvalidInput(m)) => m,
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }

    #[test]
    fn path_pattern_errors_name_the_pattern_path() {
        let xy = Workplane::XY;
        let circle = Segment2::Circle {
            center: [0.0, 0.0],
            radius: 5.0,
        };
        let gap = [line([0.0, 0.0], [1.0, 0.0]), line([5.0, 5.0], [6.0, 5.0])];
        let expected = [
            "pattern path is empty".to_string(),
            "pattern path: segment 1 doesn't meet segment 0 within 0.0000001".to_string(),
            "pattern path: circles (closed paths) are not supported".to_string(),
        ];
        let paths: [&[Segment2]; 3] = [&[], &gap, &[circle]];
        for (path, want) in paths.iter().zip(&expected) {
            assert_eq!(&message(path_offsets(&xy, path, 3)), want);
            assert_eq!(&message(path_aligned_placements(&xy, path, 3)), want);
        }
    }
}
