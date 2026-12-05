//! FFI boundary to the OCCT C ABI shim (`cpp/occt_shim.cpp`).
//!
//! This is the only module in the workspace allowed to use `unsafe`. Each
//! `unsafe` block documents why it is sound. The shim functions are `noexcept`
//! and catch all C++ exceptions, so nothing unwinds into Rust.

#![allow(unsafe_code)]

use std::ffi::CStr;
use std::os::raw::{c_char, c_double, c_float, c_int};
use std::ptr::{self, NonNull};

use crate::profile::RevolveProfile;
use crate::{BooleanOp, Mesh};

/// Opaque C++ shape record (`struct SwxShape` in the shim).
#[repr(C)]
struct RawShape {
    _private: [u8; 0],
}

/// Opaque C++ mesh record (`struct SwxMesh` in the shim).
#[repr(C)]
struct RawMesh {
    _private: [u8; 0],
}

extern "C" {
    fn swx_occt_make_box(
        x: c_double,
        y: c_double,
        z: c_double,
        dx: c_double,
        dy: c_double,
        dz: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_make_cylinder(
        x: c_double,
        y: c_double,
        z: c_double,
        radius: c_double,
        height: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_make_sphere(
        x: c_double,
        y: c_double,
        z: c_double,
        radius: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_boolean(
        op: c_int,
        a: *const RawShape,
        b: *const RawShape,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_transform(
        s: *const RawShape,
        kind: c_int,
        params: *const c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_split_half(
        s: *const RawShape,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        nx: c_double,
        ny: c_double,
        nz: c_double,
        side: c_int,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_split_faces_by_face(
        s: *const RawShape,
        tool: *const RawShape,
        index: usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_split_faces(
        s: *const RawShape,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        nx: c_double,
        ny: c_double,
        nz: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_split_by_face(
        s: *const RawShape,
        tool: *const RawShape,
        face: usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_solid_count(s: *const RawShape, out: *mut usize) -> c_int;
    fn swx_occt_solid(s: *const RawShape, index: usize, out: *mut *mut RawShape) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_boolean_tracked(
        op: c_int,
        a: *const RawShape,
        b: *const RawShape,
        n_in: usize,
        counts: *mut usize,
        images: *mut usize,
        cap: usize,
        needed: *mut usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_make_face(
        plane: *const c_double,
        n_loops: usize,
        loop_sizes: *const usize,
        edges: *const c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_make_face_tracked(
        plane: *const c_double,
        n_loops: usize,
        loop_sizes: *const usize,
        edges: *const c_double,
        n_edges: usize,
        edge_indices: *mut usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_extrude(
        s: *const RawShape,
        offset: c_double,
        length: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_extrude_tracked(
        s: *const RawShape,
        offset: c_double,
        length: c_double,
        caps: *mut usize,
        sides: *mut usize,
        n_sides: usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_revolve(
        s: *const RawShape,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        dx: c_double,
        dy: c_double,
        dz: c_double,
        angle: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_revolve_profile(
        s: *const RawShape,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        dx: c_double,
        dy: c_double,
        dz: c_double,
        out: *mut c_double,
    ) -> c_int;
    fn swx_occt_sweep_profile(s: *const RawShape, out: *mut c_double) -> c_int;
    fn swx_occt_sweep(
        s: *const RawShape,
        plane: *const c_double,
        n: usize,
        edges: *const c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_helical_sweep(
        s: *const RawShape,
        params: *const c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_fillet_chamfer(
        op: c_int,
        s: *const RawShape,
        edges: *const usize,
        n: usize,
        value: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_fillet_variable(
        s: *const RawShape,
        edge: usize,
        start: usize,
        r_start: c_double,
        r_end: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_shell(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        thickness: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_shell_outward(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        thickness: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_shell_both(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        thickness: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_shell_varying(
        s: *const RawShape,
        open: *const usize,
        n_open: usize,
        thickness: c_double,
        faces: *const usize,
        thicknesses: *const c_double,
        n_faces: usize,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_shell_closed(
        s: *const RawShape,
        thickness: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_cut_fuse_unify(
        a: *const RawShape,
        b: *const RawShape,
        c: *const RawShape,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_draft(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        dx: c_double,
        dy: c_double,
        dz: c_double,
        angle: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_draft_parting(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        nx: c_double,
        ny: c_double,
        nz: c_double,
        angle: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_draft_parting_asymmetric(
        s: *const RawShape,
        faces: *const usize,
        n: usize,
        ox: c_double,
        oy: c_double,
        oz: c_double,
        nx: c_double,
        ny: c_double,
        nz: c_double,
        angle_front: c_double,
        angle_back: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn swx_occt_draft_planes(
        s: *const RawShape,
        faces: *const usize,
        origins: *const c_double,
        n: usize,
        dx: c_double,
        dy: c_double,
        dz: c_double,
        angle: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_chamfer_asymmetric(
        mode: c_int,
        s: *const RawShape,
        edges: *const usize,
        faces: *const usize,
        n: usize,
        v1: c_double,
        v2: c_double,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_volume(s: *const RawShape, out: *mut c_double) -> c_int;
    fn swx_occt_mass_properties(s: *const RawShape, out: *mut c_double) -> c_int;
    fn swx_occt_is_valid(s: *const RawShape) -> c_int;
    fn swx_occt_planar_face_wires(s: *const RawShape, out: *mut usize) -> c_int;
    fn swx_occt_loft(
        sections: *const *const RawShape,
        n: usize,
        ruled: c_int,
        out: *mut *mut RawShape,
    ) -> c_int;
    fn swx_occt_surface_area(s: *const RawShape, out: *mut c_double) -> c_int;
    fn swx_occt_bounding_box(s: *const RawShape, out: *mut c_double) -> c_int;
    fn swx_occt_sub_shape_bounding_box(
        s: *const RawShape,
        kind: c_int,
        index: usize,
        out: *mut c_double,
    ) -> c_int;
    fn swx_occt_sub_shape_measure(
        s: *const RawShape,
        kind: c_int,
        index: usize,
        out: *mut c_double,
    ) -> c_int;
    fn swx_occt_min_distance(
        a: *const RawShape,
        a_kind: c_int,
        a_index: usize,
        b: *const RawShape,
        b_kind: c_int,
        b_index: usize,
        out: *mut c_double,
    ) -> c_int;
    fn swx_occt_shape_free(s: *mut RawShape);
    fn swx_occt_face_count(s: *const RawShape, out: *mut usize) -> c_int;
    fn swx_occt_sub_shape_count(s: *const RawShape, kind: c_int, out: *mut usize) -> c_int;
    fn swx_occt_face_plane(s: *const RawShape, index: usize, out: *mut c_double) -> c_int;
    fn swx_occt_sub_shape_axis(
        s: *const RawShape,
        kind: c_int,
        index: usize,
        out: *mut c_double,
    ) -> c_int;
    fn swx_occt_vertex_point(s: *const RawShape, index: usize, out: *mut c_double) -> c_int;
    fn swx_occt_face_cylinder(s: *const RawShape, index: usize, out: *mut c_double) -> c_int;
    fn swx_occt_edge_circle(s: *const RawShape, index: usize, out: *mut c_double) -> c_int;
    fn swx_occt_edge_midpoint(s: *const RawShape, index: usize, out: *mut c_double) -> c_int;
    fn swx_occt_adjacent(
        s: *const RawShape,
        of_kind: c_int,
        of_index: usize,
        kind: c_int,
        out: *mut usize,
        cap: usize,
        len: *mut usize,
    ) -> c_int;
    fn swx_occt_export_step(s: *const RawShape, path: *const c_char) -> c_int;
    fn swx_occt_import_step(path: *const c_char, out: *mut *mut RawShape) -> c_int;
    fn swx_occt_write_brep(
        s: *const RawShape,
        buf: *mut c_char,
        cap: usize,
        len: *mut usize,
    ) -> c_int;
    fn swx_occt_read_brep(text: *const c_char, len: usize, out: *mut *mut RawShape) -> c_int;
    fn swx_occt_tessellate(
        s: *const RawShape,
        deflection: c_double,
        out: *mut *mut RawMesh,
    ) -> c_int;
    fn swx_occt_mesh_sizes(m: *const RawMesh, vertices: *mut usize, indices: *mut usize) -> c_int;
    fn swx_occt_mesh_copy(
        m: *const RawMesh,
        positions: *mut c_float,
        normals: *mut c_float,
        indices: *mut u32,
    ) -> c_int;
    fn swx_occt_mesh_free(m: *mut RawMesh);
}

/// Owning handle to a shim-allocated shape. Freed exactly once on drop.
#[derive(Debug)]
pub(crate) struct ShapeHandle(NonNull<RawShape>);

impl Drop for ShapeHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a successful shim constructor, is
        // uniquely owned by this handle (no `Clone`), and is freed only here.
        unsafe { swx_occt_shape_free(self.0.as_ptr()) }
    }
}

/// Turns a status code plus out-pointer into an owned handle.
fn take(status: c_int, raw: *mut RawShape) -> Option<ShapeHandle> {
    if status == 0 {
        NonNull::new(raw).map(ShapeHandle)
    } else {
        None
    }
}

pub(crate) fn make_box(origin: [f64; 3], size: [f64; 3]) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `raw` is a valid writable out-pointer on our stack; the shim
    // writes a fresh heap handle to it only on success and never throws.
    let status = unsafe {
        swx_occt_make_box(
            origin[0], origin[1], origin[2], size[0], size[1], size[2], &mut raw,
        )
    };
    take(status, raw)
}

pub(crate) fn make_cylinder(base: [f64; 3], radius: f64, height: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: as in `make_box`: valid out-pointer, plain doubles by value.
    let status =
        unsafe { swx_occt_make_cylinder(base[0], base[1], base[2], radius, height, &mut raw) };
    take(status, raw)
}

pub(crate) fn make_sphere(center: [f64; 3], radius: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: as in `make_box`: valid out-pointer, plain doubles by value.
    let status = unsafe { swx_occt_make_sphere(center[0], center[1], center[2], radius, &mut raw) };
    take(status, raw)
}

pub(crate) fn boolean(op: BooleanOp, a: &ShapeHandle, b: &ShapeHandle) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `a` and `b` are live handles borrowed for the call; the shim
    // only reads them and does not retain the pointers. `raw` is a valid
    // out-pointer that receives a new, independently owned handle.
    let status = unsafe { swx_occt_boolean(op as c_int, a.0.as_ptr(), b.0.as_ptr(), &mut raw) };
    take(status, raw)
}

/// Number of distinct solids in `s`. `None` on any failure.
pub(crate) fn solid_count(s: &ShapeHandle) -> Option<usize> {
    let mut out = 0usize;
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `out` is a valid writable `usize` on our stack (`size_t` layout).
    let status = unsafe { swx_occt_solid_count(s.0.as_ptr(), &mut out) };
    (status == 0).then_some(out)
}

/// Solid `index` (0-based) of `s` as a new shape. `None` on any failure,
/// including an index out of range.
pub(crate) fn solid(s: &ShapeHandle, index: usize) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `raw` is a valid
    // out-pointer that receives a new, independently owned handle.
    let status = unsafe { swx_occt_solid(s.0.as_ptr(), index, &mut raw) };
    take(status, raw)
}

/// As [`boolean`], plus the face history: for each of the `n_in` input faces
/// (those of `a` in index order, then those of `b`), its image face indices
/// in the result, sorted. `op` is passed as its discriminant (`BooleanOp`
/// codes match the shim's).
pub(crate) fn boolean_tracked(
    op: BooleanOp,
    a: &ShapeHandle,
    b: &ShapeHandle,
    n_in: usize,
) -> Option<(ShapeHandle, Vec<Vec<usize>>)> {
    let mut cap = 2 * n_in + 16;
    // At most two calls: the first reports the size needed when `cap` is short.
    for _ in 0..2 {
        let mut counts = vec![0usize; n_in];
        let mut images = vec![0usize; cap];
        let mut needed = 0usize;
        let mut raw = ptr::null_mut();
        // SAFETY: `a` and `b` are live handles read-only for the call and not
        // retained. `counts` is a writable buffer of exactly `n_in` `usize`s
        // (`size_t` layout) and `images` one of exactly `cap`; the shim writes
        // no more than those sizes and fails if the faces don't number `n_in`.
        // `needed` is a valid out-pointer, and `raw` receives a new owned
        // handle only on success (status 0).
        let status = unsafe {
            swx_occt_boolean_tracked(
                op as c_int,
                a.0.as_ptr(),
                b.0.as_ptr(),
                n_in,
                counts.as_mut_ptr(),
                images.as_mut_ptr(),
                cap,
                &mut needed,
                &mut raw,
            )
        };
        if status == 2 && needed > cap {
            cap = needed;
            continue;
        }
        let handle = take(status, raw)?;
        if needed > cap || counts.iter().sum::<usize>() != needed {
            return None;
        }
        let mut rest = &images[..needed];
        let mut per_face = Vec::with_capacity(n_in);
        for &n in &counts {
            let (head, tail) = rest.split_at(n);
            per_face.push(head.to_vec());
            rest = tail;
        }
        return Some((handle, per_face));
    }
    None
}

/// Builds a planar face. `plane` is origin, x direction and normal;
/// `loop_sizes` gives each loop's edge count and `edges` holds 8 doubles per
/// edge, in the layout of `PreparedFace::encode`.
pub(crate) fn make_face(
    plane: &[f64; 9],
    loop_sizes: &[usize],
    edges: &[f64],
) -> Option<ShapeHandle> {
    if loop_sizes.is_empty() || edges.len() != 8 * loop_sizes.iter().sum::<usize>() {
        return None;
    }
    let mut raw = ptr::null_mut();
    // SAFETY: `plane` points to the 9 doubles the shim reads; `loop_sizes` has
    // `n_loops` entries, and `edges` holds exactly 8 doubles for each edge they
    // count (checked above). The shim only reads them during the call and
    // retains nothing. `raw` is a valid out-pointer for a new owned handle.
    let status = unsafe {
        swx_occt_make_face(
            plane.as_ptr(),
            loop_sizes.len(),
            loop_sizes.as_ptr(),
            edges.as_ptr(),
            &mut raw,
        )
    };
    take(status, raw)
}

/// As [`make_face`], plus, for each input edge in order, the 0-based index of
/// the face's edge built from it.
pub(crate) fn make_face_tracked(
    plane: &[f64; 9],
    loop_sizes: &[usize],
    edges: &[f64],
) -> Option<(ShapeHandle, Vec<usize>)> {
    let n_edges = loop_sizes.iter().sum::<usize>();
    if loop_sizes.is_empty() || edges.len() != 8 * n_edges {
        return None;
    }
    let mut indices = vec![0usize; n_edges];
    let mut raw = ptr::null_mut();
    // SAFETY: as in `make_face` for `plane`, `loop_sizes` and `edges` (sizes
    // checked above). `indices` is a valid writable buffer of exactly
    // `n_edges` `usize`s (`size_t` layout), the count the shim writes. No
    // pointer is retained; `raw` is a valid out-pointer for a new owned handle.
    let status = unsafe {
        swx_occt_make_face_tracked(
            plane.as_ptr(),
            loop_sizes.len(),
            loop_sizes.as_ptr(),
            edges.as_ptr(),
            n_edges,
            indices.as_mut_ptr(),
            &mut raw,
        )
    };
    take(status, raw).map(|h| (h, indices))
}

/// As [`extrude`], plus the 0-based face indices in the result of the start
/// cap, the end cap, and the side swept from each of the face's `n_edges` edges.
pub(crate) fn extrude_tracked(
    face: &ShapeHandle,
    offset: f64,
    length: f64,
    n_edges: usize,
) -> Option<(ShapeHandle, [usize; 2], Vec<usize>)> {
    let mut caps = [0usize; 2];
    let mut sides = vec![0usize; n_edges];
    let mut raw = ptr::null_mut();
    // SAFETY: `face` is a live handle read-only for the call and not
    // retained. `caps` is a valid writable array of the 2 `usize`s the shim
    // writes, and `sides` one of exactly `n_edges` (`size_t` layout); the shim
    // fails rather than write more. `raw` receives a new owned handle.
    let status = unsafe {
        swx_occt_extrude_tracked(
            face.0.as_ptr(),
            offset,
            length,
            caps.as_mut_ptr(),
            sides.as_mut_ptr(),
            n_edges,
            &mut raw,
        )
    };
    take(status, raw).map(|h| (h, caps, sides))
}

pub(crate) fn extrude(face: &ShapeHandle, offset: f64, length: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: as in `boolean`: `face` is a live handle read-only for the call
    // and not retained; `raw` receives a new, independently owned handle.
    let status = unsafe { swx_occt_extrude(face.0.as_ptr(), offset, length, &mut raw) };
    take(status, raw)
}

/// Revolves `face` by `angle` radians about the axis through `origin` along
/// `dir` (already validated: finite, `dir` normalized, `0 < angle ≤ 2π`).
pub(crate) fn revolve(
    face: &ShapeHandle,
    origin: [f64; 3],
    dir: [f64; 3],
    angle: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: as in `boolean`: `face` is a live handle read-only for the call
    // and not retained; the other arguments are plain doubles by value; `raw`
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_revolve(
            face.0.as_ptr(),
            origin[0],
            origin[1],
            origin[2],
            dir[0],
            dir[1],
            dir[2],
            angle,
            &mut raw,
        )
    };
    take(status, raw)
}

/// A rigid transform understood by `swx_occt_transform`. Inputs are
/// validated by the caller (`pattern.rs`): finite, directions normalized.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Transform {
    /// Reflection across the plane through `origin` with unit `normal`.
    Mirror { origin: [f64; 3], normal: [f64; 3] },
    /// Translation by `offset`.
    Translate { offset: [f64; 3] },
    /// Rotation by `angle` radians about the axis through `origin` along
    /// the unit `dir` (right-hand rule).
    Rotate {
        origin: [f64; 3],
        dir: [f64; 3],
        angle: f64,
    },
}

/// A transformed copy of `s`; `s` is unchanged.
pub(crate) fn transform(s: &ShapeHandle, t: Transform) -> Option<ShapeHandle> {
    let (kind, p): (c_int, [f64; 7]) = match t {
        Transform::Mirror {
            origin: o,
            normal: n,
        } => (0, [o[0], o[1], o[2], n[0], n[1], n[2], 0.0]),
        Transform::Translate { offset: v } => (1, [v[0], v[1], v[2], 0.0, 0.0, 0.0, 0.0]),
        Transform::Rotate {
            origin: o,
            dir: d,
            angle,
        } => (2, [o[0], o[1], o[2], d[0], d[1], d[2], angle]),
    };
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `p` is a 7-element array on our stack, and the shim reads at most 7
    // doubles from it (indices 0..=6) during the call only; `raw` is a valid
    // out-pointer that receives a new, independently owned handle on success.
    let status = unsafe { swx_occt_transform(s.0.as_ptr(), kind, p.as_ptr(), &mut raw) };
    take(status, raw)
}

/// The part of `s` on one side of the infinite plane through `origin` with
/// unit `normal` (validated by the caller, `pattern.rs`): the normal's side
/// when `positive`, the other side otherwise. It may hold several solids or
/// none. `s` is unchanged.
pub(crate) fn split_half(
    s: &ShapeHandle,
    origin: [f64; 3],
    normal: [f64; 3],
    positive: bool,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // every other input is passed by value; `raw` is a valid out-pointer that
    // receives a new, independently owned handle on success.
    let status = unsafe {
        swx_occt_split_half(
            s.0.as_ptr(),
            origin[0],
            origin[1],
            origin[2],
            normal[0],
            normal[1],
            normal[2],
            if positive { 1 } else { -1 },
            &mut raw,
        )
    };
    take(status, raw)
}

/// The solids of `s` with every face that face `index` of `tool` (in range,
/// checked by the caller, `occt.rs`) crosses divided along the intersection.
/// `s` and `tool` are unchanged.
pub(crate) fn split_faces_by_face(
    s: &ShapeHandle,
    tool: &ShapeHandle,
    index: usize,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` and `tool` are live handles read-only for the call and not
    // retained; `index` is passed by value; `raw` is a valid out-pointer that
    // receives a new, independently owned handle on success.
    let status =
        unsafe { swx_occt_split_faces_by_face(s.0.as_ptr(), tool.0.as_ptr(), index, &mut raw) };
    take(status, raw)
}

/// The solids of `s` with every face that the infinite plane through
/// `origin` with unit `normal` (validated by the caller, `split.rs`) crosses
/// divided along the intersection. `s` is unchanged.
pub(crate) fn split_faces(
    s: &ShapeHandle,
    origin: [f64; 3],
    normal: [f64; 3],
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // every other input is passed by value; `raw` is a valid out-pointer that
    // receives a new, independently owned handle on success.
    let status = unsafe {
        swx_occt_split_faces(
            s.0.as_ptr(),
            origin[0],
            origin[1],
            origin[2],
            normal[0],
            normal[1],
            normal[2],
            &mut raw,
        )
    };
    take(status, raw)
}

/// `s` cut by face `face` (0-based) of `tool`, used as it is: a compound of
/// the pieces of `s`. `None` for a face index out of range or any failure.
/// `s` and `tool` are unchanged.
pub(crate) fn split_by_face(
    s: &ShapeHandle,
    tool: &ShapeHandle,
    face: usize,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` and `tool` are live handles read-only for the call and not
    // retained; `face` is a plain value; `raw` is a valid out-pointer that
    // receives a new, independently owned handle on success.
    let status = unsafe { swx_occt_split_by_face(s.0.as_ptr(), tool.0.as_ptr(), face, &mut raw) };
    take(status, raw)
}

/// Edge treatment codes understood by `swx_occt_fillet_chamfer`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EdgeOp {
    Fillet = 0,
    Chamfer = 1,
}

/// Fillets or chamfers the edges of `s` at the 0-based `edges` indices by
/// `value` (radius or distance). `None` on any failure, including an empty
/// list or an index out of range.
pub(crate) fn fillet_chamfer(
    op: EdgeOp,
    s: &ShapeHandle,
    edges: &[usize],
    value: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `edges` points to `edges.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; `raw` is a valid out-pointer that
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_fillet_chamfer(
            op as c_int,
            s.0.as_ptr(),
            edges.as_ptr(),
            edges.len(),
            value,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Serializes [`fillet_variable`] calls (see the comment there).
static VARIABLE_FILLET_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Fillets the edge at 0-based index `edge` of `s` with a radius that goes
/// linearly from `r_start` at the vertex with 0-based index `start` to
/// `r_end` at the edge's other vertex. `None` on any failure, including an
/// index out of range, a vertex not on the edge, or an edge that is part of
/// a longer tangent chain.
pub(crate) fn fillet_variable(
    s: &ShapeHandle,
    edge: usize,
    start: usize,
    r_start: f64,
    r_end: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // OCCT's variable-radius blend code is not safe to run on two threads at
    // once: concurrent calls intermittently fail on inputs that build fine
    // alone (27 of 100 parallel runs of the variable-fillet tests, 0 of 40
    // serial runs). Serialize the call. A poisoned lock only means another
    // call panicked on the Rust side, which cannot leave OCCT state behind.
    let _guard = VARIABLE_FILLET_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // the indices and radii are plain values; `raw` is a valid out-pointer
    // that receives a new, independently owned handle.
    let status =
        unsafe { swx_occt_fillet_variable(s.0.as_ptr(), edge, start, r_start, r_end, &mut raw) };
    take(status, raw)
}

/// Hollows `s` inward by `thickness`, removing the faces at the 0-based
/// `faces` indices. `None` on any failure, including an empty list, an index
/// out of range or a result the shim finds invalid.
pub(crate) fn shell(s: &ShapeHandle, faces: &[usize], thickness: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; `raw` is a valid out-pointer that
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_shell(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            thickness,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Hollows `s` outward by `thickness` (the original faces become the inner
/// faces, sharp joins), removing the faces at the 0-based `faces` indices.
/// `None` on any failure, including an empty list, an index out of range or
/// a result the shim finds invalid.
pub(crate) fn shell_outward(
    s: &ShapeHandle,
    faces: &[usize],
    thickness: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; `raw` is a valid out-pointer that
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_shell_outward(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            thickness,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Hollows `s` with the wall centered on the original faces, `thickness / 2`
/// on each side (sharp joins outside), removing the faces at the 0-based
/// `faces` indices. `None` on any failure, including an empty list, an index
/// out of range or a result the shim finds invalid.
pub(crate) fn shell_both(s: &ShapeHandle, faces: &[usize], thickness: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; `raw` is a valid out-pointer that
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_shell_both(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            thickness,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Hollows `s` inward like [`shell`], removing the faces at the 0-based
/// `open` indices, with the faces at the 0-based `faces` indices offset by
/// their own thickness (`thicknesses`, same length) instead of `thickness`.
/// `None` on any failure, including an empty `open`, mismatched lengths, an
/// index out of range or a result the shim finds invalid.
pub(crate) fn shell_varying(
    s: &ShapeHandle,
    open: &[usize],
    thickness: f64,
    faces: &[usize],
    thicknesses: &[f64],
) -> Option<ShapeHandle> {
    if faces.len() != thicknesses.len() {
        return None;
    }
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `open` points to `open.len()` readable `usize`s and `faces` /
    // `thicknesses` to `faces.len()` readable `usize`s / `f64`s (`size_t` /
    // `double` layout, equal lengths checked above) that the shim only reads
    // during the call; `raw` is a valid out-pointer that receives a new,
    // independently owned handle.
    let status = unsafe {
        swx_occt_shell_varying(
            s.0.as_ptr(),
            open.as_ptr(),
            open.len(),
            thickness,
            faces.as_ptr(),
            thicknesses.as_ptr(),
            faces.len(),
            &mut raw,
        )
    };
    take(status, raw)
}

/// Hollows `s` inward by `thickness` with no face removed, leaving a closed
/// inner cavity. `None` on any failure, including a thickness not > 0, a
/// wall too thick for the part or a result the shim finds invalid.
pub(crate) fn shell_closed(s: &ShapeHandle, thickness: f64) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `raw` is a valid out-pointer that receives a new, independently owned
    // handle.
    let status = unsafe { swx_occt_shell_closed(s.0.as_ptr(), thickness, &mut raw) };
    take(status, raw)
}

/// `a` minus `b`, joined with `c`, with faces and edges on the same surface
/// or curve merged. `None` on any failure, including a result the shim finds
/// invalid.
pub(crate) fn cut_fuse_unify(
    a: &ShapeHandle,
    b: &ShapeHandle,
    c: &ShapeHandle,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `a`, `b` and `c` are live handles read-only for the call and
    // not retained; `raw` is a valid out-pointer that receives a new,
    // independently owned handle.
    let status =
        unsafe { swx_occt_cut_fuse_unify(a.0.as_ptr(), b.0.as_ptr(), c.0.as_ptr(), &mut raw) };
    take(status, raw)
}

/// Tilts the faces at the 0-based `faces` indices of `s` by `angle` radians
/// (positive: smaller along `dir`) about their lines on the plane through `origin`
/// normal to `dir`. `None` on any failure, including an empty list, an index
/// out of range, a zero `dir` or a result the shim finds invalid.
pub(crate) fn draft(
    s: &ShapeHandle,
    faces: &[usize],
    origin: [f64; 3],
    dir: [f64; 3],
    angle: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; the coordinates and angle are plain
    // values; `raw` is a valid out-pointer that receives a new, independently
    // owned handle.
    let status = unsafe {
        swx_occt_draft(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            origin[0],
            origin[1],
            origin[2],
            dir[0],
            dir[1],
            dir[2],
            angle,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Drafts the faces at the 0-based `faces` indices of `s` by `angle` radians
/// about the parting plane through `origin` normal to `normal`: each face is
/// split where the plane crosses it, and each piece is drafted with the pull
/// pointing away from the plane on its side (positive: smaller moving away).
/// `None` on any failure, including an empty list, an index out of range, a
/// zero `normal` or a result the shim finds invalid.
pub(crate) fn draft_parting(
    s: &ShapeHandle,
    faces: &[usize],
    origin: [f64; 3],
    normal: [f64; 3],
    angle: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; the coordinates and angle are plain
    // values; `raw` is a valid out-pointer that receives a new, independently
    // owned handle.
    let status = unsafe {
        swx_occt_draft_parting(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            origin[0],
            origin[1],
            origin[2],
            normal[0],
            normal[1],
            normal[2],
            angle,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Like [`draft_parting`], but the pieces on the side `normal` points to are
/// drafted by `angle_front` and the others by `angle_back`. `None` on the
/// same failures.
pub(crate) fn draft_parting_asymmetric(
    s: &ShapeHandle,
    faces: &[usize],
    origin: [f64; 3],
    normal: [f64; 3],
    angle_front: f64,
    angle_back: f64,
) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `faces` points to `faces.len()` readable `usize`s (`size_t` layout) that
    // the shim only reads during the call; the coordinates and angles are
    // plain values; `raw` is a valid out-pointer that receives a new,
    // independently owned handle.
    let status = unsafe {
        swx_occt_draft_parting_asymmetric(
            s.0.as_ptr(),
            faces.as_ptr(),
            faces.len(),
            origin[0],
            origin[1],
            origin[2],
            normal[0],
            normal[1],
            normal[2],
            angle_front,
            angle_back,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Tilts each face `faces[i].0` of `s` (0-based index) by `angle` radians
/// (positive: smaller along `dir`) about its line on its own neutral plane,
/// the plane through `faces[i].1` normal to `dir`. `None` on any failure,
/// including an empty list, an index out of range, a zero `dir` or a result
/// the shim finds invalid.
pub(crate) fn draft_planes(
    s: &ShapeHandle,
    faces: &[(usize, [f64; 3])],
    dir: [f64; 3],
    angle: f64,
) -> Option<ShapeHandle> {
    let indices: Vec<usize> = faces.iter().map(|&(i, _)| i).collect();
    let origins: Vec<f64> = faces.iter().flat_map(|&(_, o)| o).collect();
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `indices` points to `faces.len()` readable `usize`s (`size_t` layout)
    // and `origins` to `3 * faces.len()` readable `f64`s, both only read by
    // the shim during the call; the direction and angle are plain values;
    // `raw` is a valid out-pointer that receives a new, independently owned
    // handle.
    let status = unsafe {
        swx_occt_draft_planes(
            s.0.as_ptr(),
            indices.as_ptr(),
            origins.as_ptr(),
            indices.len(),
            dir[0],
            dir[1],
            dir[2],
            angle,
            &mut raw,
        )
    };
    take(status, raw)
}

/// Asymmetric chamfer modes understood by `swx_occt_chamfer_asymmetric`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ChamferMode {
    /// `v1` on the reference face, `v2` on the other face.
    TwoDistances = 0,
    /// `v1` on the reference face, `v2` the angle in radians.
    DistanceAngle = 1,
}

/// Chamfers each `(edge, face)` index pair of `s`, with `face` the reference
/// face of `edge`. `None` on any failure, including an index out of range or
/// a face that does not bound its edge.
pub(crate) fn chamfer_asymmetric(
    mode: ChamferMode,
    s: &ShapeHandle,
    pairs: &[(usize, usize)],
    v1: f64,
    v2: f64,
) -> Option<ShapeHandle> {
    let (edges, faces): (Vec<usize>, Vec<usize>) = pairs.iter().copied().unzip();
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `edges` and `faces` each point to `pairs.len()` readable `usize`s
    // (`size_t` layout) that the shim only reads during the call; `raw` is a
    // valid out-pointer that receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_chamfer_asymmetric(
            mode as c_int,
            s.0.as_ptr(),
            edges.as_ptr(),
            faces.as_ptr(),
            pairs.len(),
            v1,
            v2,
            &mut raw,
        )
    };
    take(status, raw)
}

pub(crate) fn volume(s: &ShapeHandle) -> Option<f64> {
    let mut out: c_double = 0.0;
    // SAFETY: `s` is a live handle read-only for the call; `out` is a valid
    // writable `f64` on our stack that outlives the call.
    let status = unsafe { swx_occt_volume(s.0.as_ptr(), &mut out) };
    (status == 0).then_some(out)
}

/// Unit-density volume properties of `s`: the volume, the center of mass
/// (3) and the inertia tensor about it (9, row-major). `None` on any failure.
pub(crate) fn mass_properties(s: &ShapeHandle) -> Option<[f64; 13]> {
    let mut out = [0.0 as c_double; 13];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `out` is a writable array of 13 `f64` on our stack, exactly the 13
    // values the shim writes, and it outlives the call.
    let status = unsafe { swx_occt_mass_properties(s.0.as_ptr(), out.as_mut_ptr()) };
    (status == 0).then_some(out)
}

/// Whether `s` is a valid shape according to OCCT's shape checker
/// (OCCT reference documentation: `BRepCheck_Analyzer::IsValid`). A failure
/// inside the check counts as invalid.
pub(crate) fn is_valid(s: &ShapeHandle) -> bool {
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // the shim takes no other arguments and returns a plain status.
    let status = unsafe { swx_occt_is_valid(s.0.as_ptr()) };
    status == 1
}

/// Number of wires of `s` when it is a single planar face (1 = outer loop
/// only, more = holes). `None` for anything else or on any failure.
pub(crate) fn planar_face_wires(s: &ShapeHandle) -> Option<usize> {
    let mut out = 0usize;
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `out` is a valid writable `usize` on our stack (`size_t` layout).
    let status = unsafe { swx_occt_planar_face_wires(s.0.as_ptr(), &mut out) };
    (status == 0).then_some(out)
}

/// Solid lofted through the outer wires of the planar faces `sections`, in
/// order; `ruled` joins neighbors with ruled surfaces. `None` on any failure,
/// including a result the shim finds invalid.
pub(crate) fn loft(sections: &[&ShapeHandle], ruled: bool) -> Option<ShapeHandle> {
    let ptrs: Vec<*const RawShape> = sections
        .iter()
        .map(|s| s.0.as_ptr() as *const RawShape)
        .collect();
    let mut raw = ptr::null_mut();
    // SAFETY: `ptrs` holds `ptrs.len()` pointers to live handles borrowed for
    // the whole call (via `sections`); the shim only reads them and retains
    // none; `ruled` is a plain int; `raw` is a valid out-pointer that receives
    // a new, independently owned handle.
    let status = unsafe { swx_occt_loft(ptrs.as_ptr(), ptrs.len(), c_int::from(ruled), &mut raw) };
    take(status, raw)
}

pub(crate) fn surface_area(s: &ShapeHandle) -> Option<f64> {
    let mut out: c_double = 0.0;
    // SAFETY: as in `volume`.
    let status = unsafe { swx_occt_surface_area(s.0.as_ptr(), &mut out) };
    (status == 0).then_some(out)
}

/// Returns `[xmin, ymin, zmin, xmax, ymax, zmax]`.
/// Data for the revolve input checks: a point on the planar `face`'s plane,
/// the plane's unit normal `n`, and the minimum and maximum over the face of
/// `(P - origin) · (dir × n)`. `None` when the face is not planar or on any
/// failure. `dir` must already be normalized.
pub(crate) fn revolve_profile(
    face: &ShapeHandle,
    origin: [f64; 3],
    dir: [f64; 3],
) -> Option<RevolveProfile> {
    let mut out = [0.0 as c_double; 8];
    // SAFETY: `face` is a live handle read-only for the call and not
    // retained; the other arguments are plain doubles by value; `out` is a
    // valid writable array of exactly the 8 doubles the shim writes.
    let status = unsafe {
        swx_occt_revolve_profile(
            face.0.as_ptr(),
            origin[0],
            origin[1],
            origin[2],
            dir[0],
            dir[1],
            dir[2],
            out.as_mut_ptr(),
        )
    };
    (status == 0).then_some(RevolveProfile {
        plane_point: [out[0], out[1], out[2]],
        normal: [out[3], out[4], out[5]],
        side_min: out[6],
        side_max: out[7],
    })
}

/// For a single planar face `s`: a point on its plane, the plane's unit
/// normal, and its number of wires (1 = outer loop only, more = holes).
/// `None` for anything else or on any failure.
pub(crate) fn sweep_profile(s: &ShapeHandle) -> Option<([f64; 3], [f64; 3], usize)> {
    let mut out = [0.0 as c_double; 7];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `out` is a valid writable array of exactly the 7 doubles the shim writes.
    let status = unsafe { swx_occt_sweep_profile(s.0.as_ptr(), out.as_mut_ptr()) };
    (status == 0).then(|| {
        (
            [out[0], out[1], out[2]],
            [out[3], out[4], out[5]],
            out[6] as usize,
        )
    })
}

/// Sweeps the planar face `s` along the open path `edges` (8 doubles per
/// edge, see `PreparedFace::encode`) on `plane` (9 doubles, see
/// `PreparedFace::plane_array`). `None` on any failure, including a result
/// the shim finds invalid.
pub(crate) fn sweep(s: &ShapeHandle, plane: &[f64; 9], edges: &[f64]) -> Option<ShapeHandle> {
    if edges.is_empty() || edges.len() % 8 != 0 {
        return None;
    }
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `plane` points to 9 readable doubles and `edges` to `edges.len()`
    // readable doubles (8 per edge, so `edges.len() / 8` edges), which the
    // shim only reads during the call; `raw` is a valid out-pointer that
    // receives a new, independently owned handle.
    let status = unsafe {
        swx_occt_sweep(
            s.0.as_ptr(),
            plane.as_ptr(),
            edges.len() / 8,
            edges.as_ptr(),
            &mut raw,
        )
    };
    take(status, raw)
}

/// Sweeps the planar face `s` along a right-handed constant-pitch helix.
/// `params` (13 doubles, already validated): axis origin (3), unit axis
/// direction (3), unit radial direction towards the profile (3), radius,
/// start height along the axis, pitch, turns. `None` on any failure,
/// including a result that is invalid or not exactly one solid.
pub(crate) fn helical_sweep(s: &ShapeHandle, params: &[f64; 13]) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `params` points to the 13 readable doubles the shim reads during the
    // call only; `raw` is a valid out-pointer that receives a new,
    // independently owned handle.
    let status = unsafe { swx_occt_helical_sweep(s.0.as_ptr(), params.as_ptr(), &mut raw) };
    take(status, raw)
}

pub(crate) fn bounding_box(s: &ShapeHandle) -> Option<[f64; 6]> {
    let mut out = [0.0 as c_double; 6];
    // SAFETY: `s` is a live handle read-only for the call; `out` is a valid
    // writable array of exactly the 6 doubles the shim writes.
    let status = unsafe { swx_occt_bounding_box(s.0.as_ptr(), out.as_mut_ptr()) };
    (status == 0).then_some(out)
}

/// Bounding box `[xmin, ymin, zmin, xmax, ymax, zmax]` of sub-shape `index`
/// of shim kind code `kind`. `None` when `index` is out of range.
pub(crate) fn sub_shape_bounding_box(s: &ShapeHandle, kind: i32, index: usize) -> Option<[f64; 6]> {
    let mut out = [0.0 as c_double; 6];
    // SAFETY: `s` is a live handle read-only for the call; `out` is a valid
    // writable array of exactly the 6 doubles the shim writes.
    let status =
        unsafe { swx_occt_sub_shape_bounding_box(s.0.as_ptr(), kind, index, out.as_mut_ptr()) };
    (status == 0).then_some(out)
}

/// Area of face `index` (shim kind code 0) or length of edge `index` (kind
/// code 1) of `s`. `None` for any other kind, an index out of range, or any
/// failure.
pub(crate) fn sub_shape_measure(s: &ShapeHandle, kind: i32, index: usize) -> Option<f64> {
    let mut out: c_double = 0.0;
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `kind` and `index` are plain values; `out` is a valid out-pointer to
    // the one double the shim writes.
    let status = unsafe { swx_occt_sub_shape_measure(s.0.as_ptr(), kind, index, &mut out) };
    (status == 0).then_some(out)
}

/// Minimum distance `[value, a.x, a.y, a.z, b.x, b.y, b.z]` between `a` and
/// `b`, each the whole shape when its `(kind, index)` is `None`, else its
/// sub-shape `index` of shim kind code `kind`. `None` on any failure,
/// including an index out of range.
pub(crate) fn min_distance(
    a: &ShapeHandle,
    a_sub: Option<(i32, usize)>,
    b: &ShapeHandle,
    b_sub: Option<(i32, usize)>,
) -> Option<[f64; 7]> {
    let (a_kind, a_index) = a_sub.unwrap_or((-1, 0));
    let (b_kind, b_index) = b_sub.unwrap_or((-1, 0));
    let mut out = [0.0 as c_double; 7];
    // SAFETY: `a` and `b` are live handles, read-only for the call and not
    // retained (they may be the same handle; the shim only reads both);
    // `out` is a writable array of exactly the 7 doubles the shim writes,
    // on our stack, and it outlives the call.
    let status = unsafe {
        swx_occt_min_distance(
            a.0.as_ptr(),
            a_kind,
            a_index,
            b.0.as_ptr(),
            b_kind,
            b_index,
            out.as_mut_ptr(),
        )
    };
    (status == 0).then_some(out)
}

pub(crate) fn face_count(s: &ShapeHandle) -> Option<usize> {
    let mut out = 0usize;
    // SAFETY: `s` is a live handle read-only for the call; `out` is a valid
    // writable `usize` on our stack (`size_t` and `usize` share a layout).
    let status = unsafe { swx_occt_face_count(s.0.as_ptr(), &mut out) };
    (status == 0).then_some(out)
}

/// Number of distinct sub-shapes of shim kind code `kind` (0 face, 1 edge, 2 vertex).
pub(crate) fn sub_shape_count(s: &ShapeHandle, kind: i32) -> Option<usize> {
    let mut out = 0usize;
    // SAFETY: `s` is a live handle read-only for the call; `out` is a valid
    // writable `usize` on our stack (`size_t` and `usize` share a layout).
    let status = unsafe { swx_occt_sub_shape_count(s.0.as_ptr(), kind, &mut out) };
    (status == 0).then_some(out)
}

/// What `swx_occt_face_plane` reports about one face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FacePlane {
    /// A point on the face's plane and its unit outward normal.
    Plane([f64; 3], [f64; 3]),
    /// The face is not planar.
    NotPlanar,
}

/// Plane of face `index` (0-based) of `s`. `None` on any failure, including
/// an index out of range.
pub(crate) fn face_plane(s: &ShapeHandle, index: usize) -> Option<FacePlane> {
    let mut out = [0.0 as c_double; 6];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `out` is a valid
    // writable array of exactly the 6 doubles the shim writes.
    let status = unsafe { swx_occt_face_plane(s.0.as_ptr(), index, out.as_mut_ptr()) };
    match status {
        0 => Some(FacePlane::Plane(
            [out[0], out[1], out[2]],
            [out[3], out[4], out[5]],
        )),
        1 => Some(FacePlane::NotPlanar),
        _ => None,
    }
}

/// What `swx_occt_sub_shape_axis` reports about one edge or face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SubShapeAxis {
    /// A point on the line and its unit direction.
    Line([f64; 3], [f64; 3]),
    /// The edge is not straight, or the face is not cylindrical.
    NoLine,
}

/// Line of sub-shape `index` of shim kind code `kind` (0 face, 1 edge) of
/// `s`: a straight edge's line or a cylindrical face's axis. `None` on any
/// failure, including an index out of range or a vertex kind.
pub(crate) fn sub_shape_axis(s: &ShapeHandle, kind: i32, index: usize) -> Option<SubShapeAxis> {
    let mut out = [0.0 as c_double; 6];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `kind` and `index` are plain values; `out` is a valid writable array of
    // exactly the 6 doubles the shim writes.
    let status = unsafe { swx_occt_sub_shape_axis(s.0.as_ptr(), kind, index, out.as_mut_ptr()) };
    match status {
        0 => Some(SubShapeAxis::Line(
            [out[0], out[1], out[2]],
            [out[3], out[4], out[5]],
        )),
        1 => Some(SubShapeAxis::NoLine),
        _ => None,
    }
}

/// Position of vertex `index` (0-based) of `s`. `None` on any failure,
/// including an index out of range.
pub(crate) fn vertex_point(s: &ShapeHandle, index: usize) -> Option<[f64; 3]> {
    let mut out = [0.0 as c_double; 3];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `out` is a valid
    // writable array of exactly the 3 doubles the shim writes.
    let status = unsafe { swx_occt_vertex_point(s.0.as_ptr(), index, out.as_mut_ptr()) };
    (status == 0).then_some(out)
}

/// What `swx_occt_face_cylinder` reports about one face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FaceCylinder {
    /// A point on the cylinder's axis, the axis's unit direction, and the
    /// radius.
    Cylinder([f64; 3], [f64; 3], f64),
    /// The face is not cylindrical.
    NotCylindrical,
}

/// Cylinder of face `index` (0-based) of `s`. `None` on any failure,
/// including an index out of range.
pub(crate) fn face_cylinder(s: &ShapeHandle, index: usize) -> Option<FaceCylinder> {
    let mut out = [0.0 as c_double; 7];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `out` is a valid
    // writable array of exactly the 7 doubles the shim writes.
    let status = unsafe { swx_occt_face_cylinder(s.0.as_ptr(), index, out.as_mut_ptr()) };
    match status {
        0 => Some(FaceCylinder::Cylinder(
            [out[0], out[1], out[2]],
            [out[3], out[4], out[5]],
            out[6],
        )),
        1 => Some(FaceCylinder::NotCylindrical),
        _ => None,
    }
}

/// What `swx_occt_edge_circle` reports about one edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EdgeCircle {
    /// The circle's center, the unit normal of its plane, and the radius.
    Circle([f64; 3], [f64; 3], f64),
    /// The edge's curve is not a circle.
    NotCircular,
}

/// Circle of edge `index` (0-based) of `s`. `None` on any failure,
/// including an index out of range.
pub(crate) fn edge_circle(s: &ShapeHandle, index: usize) -> Option<EdgeCircle> {
    let mut out = [0.0 as c_double; 7];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `out` is a valid
    // writable array of exactly the 7 doubles the shim writes.
    let status = unsafe { swx_occt_edge_circle(s.0.as_ptr(), index, out.as_mut_ptr()) };
    match status {
        0 => Some(EdgeCircle::Circle(
            [out[0], out[1], out[2]],
            [out[3], out[4], out[5]],
            out[6],
        )),
        1 => Some(EdgeCircle::NotCircular),
        _ => None,
    }
}

/// Point at half the arc length of edge `index` (0-based) of `s`. `None` on
/// any failure, including an index out of range.
pub(crate) fn edge_midpoint(s: &ShapeHandle, index: usize) -> Option<[f64; 3]> {
    let mut out = [0.0 as c_double; 3];
    // SAFETY: `s` is a live handle read-only for the call and not retained;
    // `index` is a plain `usize` (`size_t` layout) by value; `out` is a valid
    // writable array of exactly the 3 doubles the shim writes.
    let status = unsafe { swx_occt_edge_midpoint(s.0.as_ptr(), index, out.as_mut_ptr()) };
    (status == 0).then_some(out)
}

/// 0-based indices of the sub-shapes of kind code `kind` adjacent to
/// sub-shape `of_index` of kind code `of_kind`, possibly with duplicates.
/// `cap` is the first buffer size; if the shim finds more, it reports how
/// many and the call is repeated once with a buffer that large.
pub(crate) fn adjacent(
    s: &ShapeHandle,
    of_kind: i32,
    of_index: usize,
    kind: i32,
    cap: usize,
) -> Option<Vec<usize>> {
    let mut cap = cap;
    for _ in 0..2 {
        let mut out = vec![0usize; cap];
        let mut len = 0usize;
        // SAFETY: `s` is a live handle read-only for the call; `out` is a
        // valid writable buffer of exactly `cap` `usize`s (`size_t` layout),
        // and the shim writes at most `cap` of them; `len` is a valid
        // writable `usize`. Neither pointer is retained.
        let status = unsafe {
            swx_occt_adjacent(
                s.0.as_ptr(),
                of_kind,
                of_index,
                kind,
                out.as_mut_ptr(),
                cap,
                &mut len,
            )
        };
        if status == 0 && len <= cap {
            out.truncate(len);
            return Some(out);
        }
        if len <= cap {
            return None;
        }
        cap = len;
    }
    None
}

/// Writes `s` as STEP to `path`. Returns `false` on any failure.
pub(crate) fn export_step(s: &ShapeHandle, path: &CStr) -> bool {
    // SAFETY: `s` is a live handle read-only for the call; `path` is a valid
    // NUL-terminated string that outlives the call and is not retained.
    unsafe { swx_occt_export_step(s.0.as_ptr(), path.as_ptr()) == 0 }
}

pub(crate) fn import_step(path: &CStr) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `path` is a valid NUL-terminated string that outlives the call
    // and is not retained; `raw` is a valid out-pointer that receives a new,
    // independently owned handle on success.
    let status = unsafe { swx_occt_import_step(path.as_ptr(), &mut raw) };
    take(status, raw)
}

/// `s` as OCCT BRep text (no triangulation). `None` on any failure, or if
/// the text isn't UTF-8.
pub(crate) fn write_brep(s: &ShapeHandle) -> Option<String> {
    // First call with no buffer to learn the length, then once with exactly
    // that room; a size change between the calls counts as a failure.
    let mut len = 0usize;
    // SAFETY: `s` is a live handle read-only for the call; a null buffer
    // with `cap` 0 is never written; `len` is a valid writable `usize`
    // (`size_t` layout). No pointer is retained.
    unsafe { swx_occt_write_brep(s.0.as_ptr(), ptr::null_mut(), 0, &mut len) };
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len];
    let mut written = 0usize;
    // SAFETY: `s` is live; `buf` is a valid writable buffer of exactly `len`
    // bytes and the shim writes at most `cap` = `len` of them; `written` is a
    // valid writable `usize`. No pointer is retained.
    let status = unsafe {
        swx_occt_write_brep(
            s.0.as_ptr(),
            buf.as_mut_ptr().cast::<c_char>(),
            len,
            &mut written,
        )
    };
    if status != 0 || written != len {
        return None;
    }
    String::from_utf8(buf).ok()
}

/// Reads OCCT BRep text back into a shape. `None` on any failure.
pub(crate) fn read_brep(text: &str) -> Option<ShapeHandle> {
    let mut raw = ptr::null_mut();
    // SAFETY: `text` points to `text.len()` readable bytes that outlive the
    // call and are not retained (the shim copies them); `raw` is a valid
    // out-pointer that receives a new, independently owned handle on success.
    let status =
        unsafe { swx_occt_read_brep(text.as_ptr().cast::<c_char>(), text.len(), &mut raw) };
    take(status, raw)
}

/// Owning handle to a shim-allocated mesh, freed on drop.
struct MeshHandle(NonNull<RawMesh>);

impl Drop for MeshHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a successful `swx_occt_tessellate`, is
        // uniquely owned by this handle, and is freed only here.
        unsafe { swx_occt_mesh_free(self.0.as_ptr()) }
    }
}

pub(crate) fn tessellate(s: &ShapeHandle, deflection: f64) -> Option<Mesh> {
    let mut raw = ptr::null_mut();
    // SAFETY: `s` is a live handle for the call; the shim only replaces its
    // cached triangulation and does not retain the pointer. `raw` is a valid
    // out-pointer that receives a new, independently owned mesh on success.
    let status = unsafe { swx_occt_tessellate(s.0.as_ptr(), deflection, &mut raw) };
    if status != 0 {
        return None;
    }
    let handle = MeshHandle(NonNull::new(raw)?);

    let (mut nv, mut ni) = (0usize, 0usize);
    // SAFETY: `handle` is live; both out-pointers are valid `usize`s on our
    // stack (`size_t` and `usize` have the same layout on supported targets).
    let status = unsafe { swx_occt_mesh_sizes(handle.0.as_ptr(), &mut nv, &mut ni) };
    if status != 0 {
        return None;
    }

    let mut mesh = Mesh {
        positions: vec![[0.0; 3]; nv],
        normals: vec![[0.0; 3]; nv],
        indices: vec![0; ni],
    };
    // SAFETY: `handle` is live. Each buffer is allocated with exactly the
    // length the shim writes: `[f32; 3]` is three contiguous `f32`s, so
    // `positions`/`normals` hold `3 * nv` floats and `indices` holds `ni` u32s.
    let status = unsafe {
        swx_occt_mesh_copy(
            handle.0.as_ptr(),
            mesh.positions.as_mut_ptr().cast::<c_float>(),
            mesh.normals.as_mut_ptr().cast::<c_float>(),
            mesh.indices.as_mut_ptr(),
        )
    };
    (status == 0).then_some(mesh)
}
