//! Saulitwerx geometry kernel.
//!
//! [`Kernel`] is the backend-neutral interface the rest of Saulitwerx uses for
//! solid modeling. Its public signatures carry no backend types, so a
//! different kernel can be swapped in later.
//!
//! The B-rep backend is OpenCascade (OCCT), enabled by the `occt` cargo
//! feature (off by default) as [`OcctKernel`]. OCCT is reached through a small
//! C ABI shim in `cpp/occt_shim.cpp` and linked dynamically against the system
//! libraries; see the M1-01 ADR in `docs/ARCHITECTURE.md`.

use std::ffi::CString;
use std::fmt;
use std::path::Path;

mod datum;
mod feature;
mod helix;
mod hole;
mod loft;
mod mass;
mod measure;
mod mesh;
mod pattern;
mod profile;
mod split;
mod thread;
mod topo;

#[cfg(feature = "occt")]
mod ffi;
#[cfg(feature = "occt")]
mod occt;

pub use datum::{plane_axis_intersection, DATUM_TOLERANCE, ORIGIN};
pub use feature::{
    extrude_feature, revolve_feature, ExtrudeMode, EMPTY_VOLUME_TOLERANCE, FACE_DISTANCE_TOLERANCE,
    PARALLEL_FACE_TOLERANCE,
};
pub use hole::{HoleDepth, HoleKind};
pub use loft::MIN_LOFT_SECTIONS;
pub use mass::{principal_moments, MassProperties};
pub use measure::{Circle, Distance};
pub use mesh::Mesh;
#[cfg(feature = "occt")]
pub use occt::{OcctKernel, OcctShape};
pub use pattern::PatternDirection;
pub use profile::{
    Axis, Extent, ProfileLoop, Segment2, ThroughDirection, Workplane, LOOP_GAP_TOLERANCE,
    PERPENDICULAR_TOLERANCE, REVOLVE_AXIS_TOLERANCE,
};
pub use thread::{metric_coarse, MetricThread, METRIC_COARSE};
pub use topo::{
    BooleanOp, ChamferSize, CombineHistory, EdgeOnFace, ExtrudeHistory, OpHistory, Operand,
    ShellSide, SubShape, TopoKind,
};

/// A point or vector in model space, `[x, y, z]`.
pub type Point3 = [f64; 3];

/// Errors reported by kernel operations.
#[derive(Debug, Clone, PartialEq)]
pub enum KernelError {
    /// An input was rejected before reaching the kernel.
    InvalidInput(String),
    /// The kernel itself failed (e.g. an OCCT exception).
    Backend(String),
    /// The operation succeeded but left no solid (e.g. a cut that removes
    /// the whole body, or an intersect with no overlap).
    EmptyResult(String),
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            KernelError::Backend(msg) => write!(f, "kernel failure: {msg}"),
            KernelError::EmptyResult(msg) => write!(f, "empty result: {msg}"),
        }
    }
}

impl std::error::Error for KernelError {}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    /// Minimum corner.
    pub min: Point3,
    /// Maximum corner.
    pub max: Point3,
}

/// Backend-neutral solid modeling operations.
///
/// Constructors validate their inputs before reaching the backend: sizes must
/// be finite and strictly positive, positions must be finite.
pub trait Kernel {
    /// The backend's solid shape. Opaque to callers.
    type Shape;

    /// Axis-aligned box with its minimum corner at `corner` and edge lengths `size`.
    fn make_box(&self, corner: Point3, size: Point3) -> Result<Self::Shape, KernelError>;
    /// Cylinder along +Z whose base circle is centered at `base`.
    fn make_cylinder(
        &self,
        base: Point3,
        radius: f64,
        height: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Sphere centered at `center`.
    fn make_sphere(&self, center: Point3, radius: f64) -> Result<Self::Shape, KernelError>;

    /// Planar face on `plane` bounded by `outer`, with `holes` cut out.
    ///
    /// Loops may be given in either direction. It is an error, never a panic,
    /// when a loop is empty or doesn't close within [`LOOP_GAP_TOLERANCE`],
    /// when a number isn't finite or a radius isn't > 0, when `plane.x_dir`
    /// and `plane.normal` are zero or not perpendicular within
    /// [`PERPENDICULAR_TOLERANCE`], or when the backend finds the face
    /// invalid (e.g. a self-intersecting loop or a hole outside the outer loop).
    fn make_face(
        &self,
        plane: &Workplane,
        outer: &ProfileLoop,
        holes: &[ProfileLoop],
    ) -> Result<Self::Shape, KernelError>;
    /// Solid swept from a planar `face` along its plane normal by `extent`.
    ///
    /// A zero or non-finite length is an error.
    fn extrude(&self, face: &Self::Shape, extent: Extent) -> Result<Self::Shape, KernelError>;
    /// [`Kernel::make_face`], plus where each segment went: for each loop
    /// (`outer` first, then `holes` in order) and each of its segments in the
    /// caller's order, the face's edge built from it. Same inputs and errors
    /// as `make_face`.
    fn make_face_tracked(
        &self,
        plane: &Workplane,
        outer: &ProfileLoop,
        holes: &[ProfileLoop],
    ) -> Result<(Self::Shape, Vec<Vec<SubShape>>), KernelError>;
    /// [`Kernel::extrude`], plus its [`ExtrudeHistory`]: the start and end
    /// caps and, for every edge of `face`, the side face it swept. The same
    /// input checks as `extrude` apply; [`Extent::ThroughAll`],
    /// [`Extent::ToFace`] and [`Extent::BetweenFaces`] are
    /// [`KernelError::InvalidInput`], since they need a target body.
    fn extrude_tracked(
        &self,
        face: &Self::Shape,
        extent: Extent,
    ) -> Result<(Self::Shape, ExtrudeHistory), KernelError>;
    /// Solid swept by turning a planar `face` `angle` radians about `axis`.
    ///
    /// `axis.dir` is normalized first; a positive angle turns counterclockwise
    /// looking down it (right-hand rule). It is [`KernelError::InvalidInput`],
    /// checked before the backend, when the angle is not finite, is ≤ 0 or is
    /// above 2π (2π itself, within 1e-12, is a full turn), or when the axis
    /// origin is not finite or its direction is zero or not finite. It is
    /// also `InvalidInput`, checked before the revolve itself, when `face` is
    /// not a single planar face, when the axis is not in the face's plane
    /// (its direction is not perpendicular to the plane normal, or its origin
    /// is off the plane), or when the face crosses the axis (has points
    /// strictly on both sides of it). Each check allows
    /// [`REVOLVE_AXIS_TOLERANCE`]; a face that touches the axis is valid.
    fn revolve(
        &self,
        face: &Self::Shape,
        axis: Axis,
        angle: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Closed solid swept by moving the planar `profile` face along the open
    /// `path` of lines and arcs drawn on `plane`.
    ///
    /// The path runs from the first segment's start (a `Line`'s `start`, an
    /// `Arc`'s point at `start_angle`) through the segments in order; each
    /// next segment must begin where the previous one ends, within
    /// [`LOOP_GAP_TOLERANCE`] (either of its endpoints may meet it). The
    /// path's start must lie in the profile's plane (within the same
    /// tolerance). The profile keeps the backend's default orientation along
    /// the path. Method: OCCT reference documentation,
    /// `BRepOffsetAPI_MakePipe` (spine = the path as one wire).
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// the path is empty or contains a `Circle` (closed paths are out of
    /// scope), when a radius is ≤ 0 or a number is not finite, when `plane`
    /// is invalid (as for [`Kernel::make_face`]), when consecutive segments
    /// don't meet, when the path's start is off the profile's plane, when
    /// `profile` is not a single planar face, when it has a hole, or when an
    /// arc of the path has a radius ≤ the profile's largest distance from
    /// the path's start, measured in the profile's plane (the bend would
    /// fold the solid through itself; the message names the arc's segment
    /// index, its radius and that distance). A sweep
    /// the backend can't build (e.g. a path that starts along the profile's
    /// plane), or a result it finds invalid or empty, is an error. `profile`
    /// is unchanged either way.
    fn sweep(
        &self,
        profile: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
    ) -> Result<Self::Shape, KernelError>;
    /// Solid swept by moving the planar `profile` face along a
    /// constant-pitch helix about `axis`, with the profile staying in the
    /// rotating plane through the axis (a screw motion).
    ///
    /// The helix is right-handed about `axis.dir` (counterclockwise seen from
    /// the tip of `axis.dir`), advances `pitch` along `axis.dir` per turn and
    /// makes `turns` turns; it starts at the profile's position, so the
    /// profile is the start face. `axis.dir` is normalized first. With no
    /// self-overlap, the volume is `turns · 2π · r_c · A` (A = the profile's
    /// area, r_c = its centroid's distance from the axis), independent of the
    /// pitch: the axial part of the motion lies in the profile's plane and
    /// sweeps no volume (Pappus–Guldin centroid theorem; e.g. Weisstein,
    /// "Pappus's Centroid Theorem", MathWorld). Method: OCCT reference
    /// documentation, `Geom_CylindricalSurface`, `Geom2d_Line` and
    /// `BRepBuilderAPI_MakeEdge` (the helix as a line on the cylinder's
    /// parameter plane), `BRepLib::BuildCurves3d`, and
    /// `BRepOffsetAPI_MakePipeShell` with `SetMode(gp_Dir)` (fixed binormal =
    /// the axis), then `MakeSolid`.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the sweep, when
    /// `pitch` or `turns` is not finite or ≤ 0; when the axis origin is not
    /// finite or its direction is zero or not finite; when `profile` is not a
    /// single planar face, or has a hole; when the axis is not in the
    /// profile's plane (within [`PERPENDICULAR_TOLERANCE`] for the direction
    /// and [`LOOP_GAP_TOLERANCE`] for the origin); when the profile touches
    /// or crosses the axis (within `LOOP_GAP_TOLERANCE`); or when the
    /// profile's extent along the axis is ≥ `pitch` (the turns would
    /// overlap). A sweep the backend can't build, or a result that is not
    /// exactly one solid valid under OCCT's `BRepCheck_Analyzer`, is an
    /// error. `profile` is unchanged either way.
    fn helical_sweep(
        &self,
        profile: &Self::Shape,
        axis: Axis,
        pitch: f64,
        turns: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Rounds `edges` of `s` with a constant-radius fillet.
    ///
    /// Duplicate edges count once. It is [`KernelError::InvalidInput`],
    /// checked before the backend, when `radius` is not finite or ≤ 0, when
    /// `edges` is empty, or when an entry is not an edge or its index is out
    /// of range. A radius the backend can't build (e.g. larger than a face it
    /// touches) is an error, and `s` is unchanged either way.
    fn fillet(
        &self,
        s: &Self::Shape,
        edges: &[SubShape],
        radius: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Full-round fillet: replaces the face `center` of `s` with a round
    /// tangent to `side1`, `center` and `side2`, as on the top of a rib.
    ///
    /// This covers planar `side1` and `side2` that are parallel, face away
    /// from each other at distance `w`, and a planar `center` face
    /// perpendicular to both that shares an edge with each. The round is
    /// then a half cylinder of radius `r = w / 2` whose axis runs along
    /// `center`, `r` inside both sides and `r` below `center`. The block of
    /// `s` between the sides, from the axis level up to `center` and over
    /// the length of `center`, is replaced by that half cylinder, so the side
    /// and end faces are trimmed to meet it and nothing outside the block
    /// changes, except that faces of the result lying on one surface are
    /// merged into one (e.g. the end of the round and the end face below
    /// it). `s` itself is unchanged.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// an entry is not a face or its index is out of range, and when the
    /// same face is given twice. Side faces that are not parallel planes
    /// facing away from each other, a center face that is not planar, not
    /// perpendicular to the sides or does not share an edge with both
    /// sides, and sides that reach less than `r` below `center` (the body is
    /// too short for the round) are also `InvalidInput`. A cut the backend
    /// can't build is an error.
    fn fillet_full_round(
        &self,
        s: &Self::Shape,
        side1: SubShape,
        center: SubShape,
        side2: SubShape,
    ) -> Result<Self::Shape, KernelError>;
    /// Face fillet: rounds every edge of `s` shared by a face of `set1` and
    /// a face of `set2` with a constant-radius fillet of `radius`, exactly as
    /// [`Kernel::fillet`] on those edges, and changes nothing else.
    ///
    /// Duplicate faces count once. It is [`KernelError::InvalidInput`],
    /// checked before the backend, when `radius` is not finite or ≤ 0, when
    /// a set is empty, when an entry is not a face or its index is out of
    /// range, or when a face is in both sets. Sets that share no edge are
    /// also `InvalidInput`. A radius the backend can't build is an error,
    /// and `s` is unchanged either way.
    fn fillet_faces(
        &self,
        s: &Self::Shape,
        set1: &[SubShape],
        set2: &[SubShape],
        radius: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Rounds one `edge` of `s` with a variable-radius fillet: the radius is
    /// `r_start` at `start`, a vertex of `edge`, and `r_end` at the edge's
    /// other vertex. Between the two ends the radius follows a linear
    /// evolution law along the edge (OCCT reference documentation,
    /// `BRepFilletAPI_MakeFillet::SetRadius(R1, R2, IC, IinC)`).
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// a radius is not finite or ≤ 0, when `edge` is not an edge or `start`
    /// not a vertex, when an index is out of range, or when `start` is not a
    /// vertex of `edge`. A radius the backend can't build, or an edge that
    /// continues tangentially into others (the backend would round the whole
    /// tangent chain), is an error, and `s` is unchanged either way. The
    /// larger of the two radii must also build as a constant fillet of
    /// `edge` ([`Kernel::fillet`]); otherwise it is an error.
    fn fillet_variable(
        &self,
        s: &Self::Shape,
        edge: SubShape,
        start: SubShape,
        r_start: f64,
        r_end: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Bevels `edges` of `s` with an equal-distance chamfer: `distance` is
    /// set back along both faces of each edge. Same checks as
    /// [`Kernel::fillet`].
    fn chamfer(
        &self,
        s: &Self::Shape,
        edges: &[SubShape],
        distance: f64,
    ) -> Result<Self::Shape, KernelError>;
    /// Bevels `edges` of `s` with a chamfer whose two setbacks may differ.
    ///
    /// Each entry names an edge and its reference face; `size` follows the
    /// convention on [`ChamferSize`]: the first distance is measured on the
    /// reference face, the second (or the one the angle gives) on the other
    /// face of the edge. An identical entry listed twice counts once.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the chamfer
    /// reaches the backend, when a distance is not finite or ≤ 0, when the
    /// angle is not finite or not strictly between 0 and π/2, when `edges`
    /// is empty, when an `edge` is not an edge or a `face` not a face, when
    /// an index is out of range, when a face does not bound its edge, or
    /// when the same edge is listed with two different faces. A size the
    /// backend can't build is an error, and `s` is unchanged either way.
    fn chamfer_asymmetric(
        &self,
        s: &Self::Shape,
        edges: &[EdgeOnFace],
        size: ChamferSize,
    ) -> Result<Self::Shape, KernelError>;

    /// Hollows `s` into a shell with walls of constant `thickness`, leaving
    /// the `open` faces open.
    ///
    /// The walls grow inward from the original faces, so the outer size
    /// (bounding box) is unchanged; corners of the inner cavity are joined
    /// with arcs where the offset needs them. Duplicate faces count once. It
    /// is [`KernelError::InvalidInput`], checked before the backend, when
    /// `thickness` is not finite or ≤ 0, when `open` is empty, or when an
    /// entry is not a face or its index is out of range. A thickness the
    /// backend can't build (e.g. half the part's width or more) is an error,
    /// and `s` is unchanged either way.
    fn shell(
        &self,
        s: &Self::Shape,
        open: &[SubShape],
        thickness: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Hollows `s` like [`Kernel::shell`], with the wall on `side` of the
    /// original faces.
    ///
    /// [`ShellSide::Inside`] gives the same result as [`Kernel::shell`].
    /// [`ShellSide::Outside`] keeps the original faces (minus `open`) as the
    /// inner faces and offsets the wall outward by `thickness`, so the
    /// bounding box grows by `thickness` on every side that isn't open; the
    /// offset faces meet in sharp edges. The open faces' rim is flush with
    /// where they were. [`ShellSide::Both`] centers the wall on the original
    /// faces, `thickness / 2` inside and `thickness / 2` outside, with sharp
    /// edges outside, so the bounding box grows by `thickness / 2` on every
    /// side that isn't open and the open faces' rim stays where they were.
    /// The inputs [`Kernel::shell`] rejects are
    /// [`KernelError::InvalidInput`] here too, checked before the backend,
    /// for every side. A thickness the backend can't build is an error, and
    /// `s` is unchanged either way.
    fn shell_toward(
        &self,
        s: &Self::Shape,
        open: &[SubShape],
        thickness: f64,
        side: ShellSide,
    ) -> Result<Self::Shape, KernelError>;

    /// Hollows `s` like [`Kernel::shell`] (walls grow inward, `open` faces
    /// removed), but each face in `faces` gets its own wall thickness; the
    /// other remaining faces get `thickness`. An empty `faces` gives the same
    /// result as [`Kernel::shell`].
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, for
    /// every input [`Kernel::shell`] rejects, and when an entry of `faces` is
    /// not a face, its index is out of range, it is also in `open`, it appears
    /// twice, or its thickness is not finite or ≤ 0. A thickness the backend
    /// can't build is an error, and `s` is unchanged either way.
    fn shell_varying(
        &self,
        s: &Self::Shape,
        open: &[SubShape],
        thickness: f64,
        faces: &[(SubShape, f64)],
    ) -> Result<Self::Shape, KernelError>;

    /// Hollows `s` into a closed shell: the walls grow inward by `thickness`
    /// from every face, no face is removed, and the result is one solid
    /// enclosing a closed inner cavity (a sealed float or tank).
    ///
    /// The outer faces and the bounding box are unchanged; corners of the
    /// cavity are joined with arcs where the offset needs them, as in
    /// [`Kernel::shell`]. It is [`KernelError::InvalidInput`], checked before
    /// the backend, when `thickness` is not finite or ≤ 0, or when `s` has no
    /// solid. A thickness the backend can't build (e.g. half the part's
    /// smallest width or more) is an error, and `s` is unchanged either way.
    fn shell_closed(&self, s: &Self::Shape, thickness: f64) -> Result<Self::Shape, KernelError>;

    /// Drafts (tilts) the `faces` of `s` by a constant `angle` in radians.
    ///
    /// The neutral plane passes through `neutral.origin` and is normal to
    /// `neutral.dir` (normalized first), which is the pull direction. Each
    /// face turns about its line on the neutral plane, which stays where it
    /// is. A positive `angle` tilts each face so the solid gets smaller
    /// moving along the pull direction; a negative one makes it larger.
    /// Duplicate faces count once. It is [`KernelError::InvalidInput`],
    /// checked before the backend, when `faces` is empty, an entry is not a
    /// face or its index is out of range, `neutral.dir` is zero-length or not
    /// finite, `neutral.origin` is not finite, or `angle` is zero, not finite
    /// or has |angle| ≥ π/2. A face the backend can't draft (e.g. one
    /// parallel to the neutral plane) is an error, and `s` is unchanged
    /// either way.
    fn draft(
        &self,
        s: &Self::Shape,
        faces: &[SubShape],
        neutral: Axis,
        angle: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Drafts (tilts) the `faces` of `s` by a constant `angle` in radians
    /// about a parting plane, as both halves of a mold would.
    ///
    /// The parting plane passes through `parting.origin` and is normal to
    /// `parting.dir` (normalized first). Each face is split where the plane
    /// crosses it; on each side the piece turns by `angle` about its line on
    /// the plane, which stays where it is. A positive `angle` makes the
    /// solid smaller moving away from the plane on both sides; a negative one
    /// makes it larger. A face on one side only is drafted as
    /// [`Kernel::draft`] would with the pull pointing away from the plane.
    /// Duplicate faces count once.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, for
    /// every input [`Kernel::draft`] rejects: `faces` empty, an entry that is
    /// not a face or whose index is out of range, `parting.dir` zero-length
    /// or not finite, `parting.origin` not finite, or `angle` zero, not
    /// finite or with |angle| ≥ π/2. A face the backend can't draft (e.g.
    /// one lying in the parting plane), or a crossed face of a shape with
    /// more than one solid, is an error, and `s` is unchanged either way.
    fn draft_parting(
        &self,
        s: &Self::Shape,
        faces: &[SubShape],
        parting: Axis,
        angle: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Drafts the `faces` of `s` about a parting plane like
    /// [`Kernel::draft_parting`], with a different angle on each side, as
    /// when one mold half needs more draft than the other.
    ///
    /// The pieces on the side `parting.dir` points to turn by `angle_front`,
    /// those on the other side by `angle_back`, each about its line on the
    /// plane. A positive angle makes the solid smaller moving away from the
    /// plane on its side; a negative one makes it larger. A face on one side
    /// only takes that side's angle. With equal angles the result is that of
    /// [`Kernel::draft_parting`]. `s` is unchanged.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, for
    /// every input [`Kernel::draft_parting`] rejects, with each of the two
    /// angles checked as its `angle` is (zero, not finite, or |angle| ≥ π/2).
    /// A face the backend can't draft is an error, and `s` is unchanged
    /// either way.
    fn draft_parting_asymmetric(
        &self,
        s: &Self::Shape,
        faces: &[SubShape],
        parting: Axis,
        angle_front: f64,
        angle_back: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Drafts (tilts) faces of `s` by a constant `angle` in radians, each
    /// about its own fixed edge.
    ///
    /// Each pair in `faces` is (face, fixed edge of that face). The face
    /// turns by `angle` about its fixed edge, which stays where it is, so
    /// faces can pivot at different heights. `pull` (normalized first) is
    /// the pull direction; as in [`Kernel::draft`], a positive `angle` makes
    /// the solid smaller moving along `pull` and a negative one larger.
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// `faces` is empty; when a pair's first entry is not a face or its
    /// second is not an edge, or an index is out of range; when the same face
    /// appears twice; when an edge does not bound its face; when an edge is
    /// not straight or not perpendicular to `pull` (|cos| > 1e-9); when
    /// `pull` is zero-length or not finite; or when `angle` is zero, not
    /// finite or has |angle| ≥ π/2. A face the backend can't draft is an
    /// error, and `s` is unchanged either way.
    fn draft_fixed_edges(
        &self,
        s: &Self::Shape,
        faces: &[(SubShape, SubShape)],
        pull: [f64; 3],
        angle: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Removes a hole of `kind` and `depth` from `s`.
    ///
    /// `at.origin` is the hole's center on the start face and `at.dir`
    /// (normalized first) points into the material. A blind depth, and a
    /// counterbore's depth, are measured from `at.origin` along the drill
    /// direction to a flat bottom (no drill point). [`HoleDepth::ThroughAll`]
    /// cuts through the whole solid along the direction from `at.origin`.
    /// A countersink's cone starts at `at.origin` with `csk_diameter` and
    /// narrows to `diameter` (see [`HoleKind::Countersink`]).
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// a diameter, blind depth, `cb_diameter`, `cb_depth` or `csk_diameter`
    /// is not finite or ≤ 0, when `cb_diameter` or `csk_diameter` ≤
    /// `diameter`, when `csk_angle` is not finite or not strictly between 0
    /// and π, when a blind depth ≤ `cb_depth` or ≤ the countersink's cone
    /// depth, when `at.dir` is zero-length or not finite, or when `at.origin` is not
    /// finite. A hole that removes nothing (its axis misses the solid) is
    /// `InvalidInput` too, and a result the backend finds invalid is an
    /// error. `s` is unchanged either way.
    fn hole(
        &self,
        s: &Self::Shape,
        at: Axis,
        kind: HoleKind,
        depth: HoleDepth,
    ) -> Result<Self::Shape, KernelError>;

    /// Closed solid lofted through the outer loops of the planar section
    /// faces `sections` (each made with [`Kernel::make_face`]), in the order
    /// given.
    ///
    /// With `ruled`, each pair of neighboring sections is joined by
    /// straight-line (ruled) surfaces; otherwise one smooth surface passes
    /// through all sections. The ends are capped with the first and last
    /// sections. Method: OCCT reference documentation,
    /// `BRepOffsetAPI_ThruSections` (solid mode, compatibility check on, one
    /// wire per section from `BRepTools::OuterWire`).
    ///
    /// It is [`KernelError::InvalidInput`], checked before the backend, when
    /// there are fewer than [`MIN_LOFT_SECTIONS`] sections, when a section is
    /// not a single planar face (e.g. a solid), or when a section face has a
    /// hole. Sections the backend can't loft (e.g. two equal sections in the
    /// same plane), or a result it finds invalid or empty, are an error. The
    /// sections are unchanged either way.
    fn loft(&self, sections: &[Self::Shape], ruled: bool) -> Result<Self::Shape, KernelError>;

    /// Boolean union `a ∪ b`.
    fn union(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;
    /// Boolean difference `a − b`.
    fn cut(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;
    /// Boolean intersection `a ∩ b`.
    fn intersect(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;
    /// The same solid as [`Kernel::union`], [`Kernel::cut`] or
    /// [`Kernel::intersect`] (by `op`), plus its [`OpHistory`].
    ///
    /// `modified` has exactly one entry per face of `a` (as [`Operand::A`])
    /// and then per face of `b` ([`Operand::B`]), each in face index order,
    /// with its images in the result: itself if unchanged, several if split,
    /// none if deleted. `generated` is empty (faces only, see [`OpHistory`]).
    /// Errors are those of the untracked call.
    fn boolean_tracked(
        &self,
        op: BooleanOp,
        a: &Self::Shape,
        b: &Self::Shape,
    ) -> Result<(Self::Shape, OpHistory), KernelError>;

    /// Number of distinct solid bodies in `s` (0 for a lone face).
    fn body_count(&self, s: &Self::Shape) -> Result<usize, KernelError>;

    /// Each solid body of `s` as its own shape, sorted by bounding-box
    /// minimum (x, then y, then z). A shape with no solids (a lone face)
    /// gives an empty list. `s` is unchanged.
    fn bodies(&self, s: &Self::Shape) -> Result<Vec<Self::Shape>, KernelError>;

    /// The solids of `s` cut by the infinite plane through `plane.origin`
    /// with normal `plane.normal` (`plane.x_dir` is not used). The first list
    /// holds the solids on the normal's side, the second those on the other
    /// side. Each list is ordered as [`Kernel::bodies`] orders solids: by
    /// bounding-box minimum (x, then y, then z). A side with nothing on it is
    /// an empty list. `s` is unchanged.
    ///
    /// A non-finite origin, or a zero or non-finite normal, is
    /// [`KernelError::InvalidInput`], checked before the backend.
    #[allow(clippy::type_complexity)]
    fn split(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
    ) -> Result<(Vec<Self::Shape>, Vec<Self::Shape>), KernelError>;

    /// `s` with every face that face `face` of `tool` crosses divided along
    /// the intersection. The tool face is used as it is, not extended. The
    /// body stays whole: the result has the same solids, volume and surface
    /// area, only more faces, edges and vertices. A tool face that crosses no
    /// face of `s` gives the same face count. Only the solids of `s` are
    /// kept; a shape with no solid is a [`KernelError::Backend`] error. `s`
    /// and `tool` are unchanged.
    ///
    /// A `face` whose kind isn't [`TopoKind::Face`], or whose index is out of
    /// range for `tool`, is [`KernelError::InvalidInput`], checked before the
    /// backend.
    fn split_faces_by_face(
        &self,
        s: &Self::Shape,
        tool: &Self::Shape,
        face: SubShape,
    ) -> Result<Self::Shape, KernelError>;

    /// `s` with every face that the infinite plane through `plane.origin`
    /// with normal `plane.normal` crosses divided along the intersection
    /// (`plane.x_dir` is not used). The body stays whole: the result has the
    /// same solids, volume and surface area, only more faces, edges and
    /// vertices. A plane that crosses no face, or only touches the shape
    /// along an existing face or edge, gives the same face count. Only the
    /// solids of `s` are kept; a shape with no solid is a
    /// [`KernelError::Backend`] error. `s` is unchanged.
    ///
    /// A non-finite origin, or a zero or non-finite normal, is
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn split_faces(&self, s: &Self::Shape, plane: &Workplane) -> Result<Self::Shape, KernelError>;

    /// Combines `target` with each of `tools` in turn by `op`: the same
    /// result as `op(op(target, tools[0]), tools[1])…`, in order. The inputs
    /// are unchanged.
    ///
    /// No tools, or a target or tool with no solid body (e.g. a lone face),
    /// is [`KernelError::InvalidInput`], checked before the backend. A
    /// result that encloses no volume (at most [`EMPTY_VOLUME_TOLERANCE`]),
    /// such as an intersect with no common volume, is
    /// [`KernelError::EmptyResult`].
    fn combine(
        &self,
        op: BooleanOp,
        target: &Self::Shape,
        tools: &[Self::Shape],
    ) -> Result<Self::Shape, KernelError>;

    /// The same solid as [`Kernel::combine`], plus its [`CombineHistory`]:
    /// for each face of `target`, and of each tool in order, its face images
    /// in the result. Each step is a [`Kernel::boolean_tracked`]; the images
    /// of earlier inputs are carried through the later steps by composing
    /// the per-step histories. Errors are those of [`Kernel::combine`]. The
    /// inputs are unchanged.
    fn combine_tracked(
        &self,
        op: BooleanOp,
        target: &Self::Shape,
        tools: &[Self::Shape],
    ) -> Result<(Self::Shape, CombineHistory), KernelError>;

    /// The mirror image of `s`: its reflection across the plane through
    /// `plane.origin` with normal `plane.normal` (`plane.x_dir` is not used).
    /// The result is a new shape; `s` is unchanged.
    ///
    /// A non-finite origin, or a zero or non-finite normal, is
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn mirror(&self, s: &Self::Shape, plane: &Workplane) -> Result<Self::Shape, KernelError>;

    /// `count1 × count2` copies of `s` on a grid (`count2 = 1` without
    /// `dir2`, given as `(direction, count, spacing)`). Copy (i, j) is `s`
    /// translated by `i·spacing1·d̂1 + j·spacing2·d̂2`, with `d̂` the
    /// normalized directions. The copies are in row-major order (i outer,
    /// j inner), so the first is `s` unmoved. `s` is unchanged; callers join
    /// the copies with [`Kernel::combine`] if they want one shape.
    ///
    /// A count of 0, a non-finite spacing, or a zero or non-finite direction
    /// is [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_rectangular(
        &self,
        s: &Self::Shape,
        dir1: [f64; 3],
        count1: usize,
        spacing1: f64,
        dir2: Option<([f64; 3], usize, f64)>,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_rectangular`], with a midplane option per
    /// direction: `count1 × count2` copies of `s` (`count2 = 1` without
    /// `d2`), in row-major order (i outer, j inner). Copy (i, j) is `s`
    /// translated by `k1·spacing1·d̂1 + k2·spacing2·d̂2`, with `d̂` the
    /// normalized directions and, in a direction with count c, `k = i`
    /// without midplane and `k = i − ⌊(c − 1)/2⌋` with midplane. So `s`
    /// itself (k = 0) is always one of the copies; with midplane the copies
    /// spread on both sides of it, and with an even count the extra copy is
    /// on the positive side. Without midplane in either direction this is
    /// exactly [`Kernel::pattern_rectangular`]. `s` is unchanged.
    ///
    /// A count of 0, a non-finite spacing, or a zero or non-finite direction,
    /// in either direction, is [`KernelError::InvalidInput`], checked before
    /// the backend.
    fn pattern_rectangular_dirs(
        &self,
        s: &Self::Shape,
        d1: PatternDirection,
        d2: Option<PatternDirection>,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_rectangular_dirs`], without the copies named in
    /// `skip` (M6-01g). Copy (i, j) is the copy `pattern_rectangular_dirs`
    /// puts at row-major index `i·count2 + j` (`count2 = 1` without `d2`);
    /// the result is that list without the skipped copies, in the same
    /// order. Naming a copy twice is the same as naming it once, and an
    /// empty `skip` gives exactly `pattern_rectangular_dirs`. `s` is
    /// unchanged.
    ///
    /// Everything [`Kernel::pattern_rectangular_dirs`] rejects, a skipped
    /// copy with `i ≥ count1` or `j ≥ count2`, and skipping the original's
    /// copy (the one with k1 = k2 = 0, see [`PatternDirection`]) are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_rectangular_skip(
        &self,
        s: &Self::Shape,
        d1: PatternDirection,
        d2: Option<PatternDirection>,
        skip: &[(usize, usize)],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// `count` copies of `s` turned about `axis` (right-hand rule). When
    /// `total_angle` is a full turn (2π within 1e-12), copy k turns by
    /// `k·total_angle/count`, spacing the copies evenly around the circle.
    /// Otherwise copy k turns by `k·total_angle/(count − 1)`, so the last
    /// copy lands on `total_angle`; a count of 1 gives `s` alone. Copy 0 is
    /// `s` unmoved. `s` is unchanged.
    ///
    /// A count of 0, a `total_angle` that is not finite, ≤ 0 or above 2π, a
    /// non-finite axis origin, or a zero or non-finite axis direction (as in
    /// [`Kernel::revolve`]) is [`KernelError::InvalidInput`], checked before
    /// the backend.
    fn pattern_circular(
        &self,
        s: &Self::Shape,
        axis: Axis,
        count: usize,
        total_angle: f64,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_circular`], with the midplane option: the copies
    /// spread on both sides of `s`. The angle step is the same:
    /// `total_angle/count` for a full turn (2π within 1e-12), otherwise
    /// `total_angle/(count − 1)`. Copy i turns about `axis` by `k·step`, with
    /// `k = i − ⌊(count − 1)/2⌋`. So `s` itself (k = 0) is always one of the
    /// copies, a partial pattern is centered on it, and with an even count
    /// the extra copy is on the positive side. A count of 1 gives `s` alone.
    /// `s` is unchanged.
    ///
    /// The same inputs are [`KernelError::InvalidInput`] as for
    /// [`Kernel::pattern_circular`], checked before the backend.
    fn pattern_circular_midplane(
        &self,
        s: &Self::Shape,
        axis: Axis,
        count: usize,
        total_angle: f64,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_circular`], without the copies named in `skip`
    /// (M6-01i), for example to leave a gap in a ring of holes. Copy k is
    /// the copy `pattern_circular` puts at index k; the result is that list
    /// without the copies named in `skip`, in the same order. Copy 0 (`s`
    /// unmoved) can't be skipped. Naming a copy twice is the same as naming
    /// it once, and an empty `skip` gives exactly `pattern_circular`. `s` is
    /// unchanged.
    ///
    /// Everything [`Kernel::pattern_circular`] rejects, a skipped copy with
    /// `k ≥ count`, and skipping copy 0 are [`KernelError::InvalidInput`],
    /// checked before the backend.
    fn pattern_circular_skip(
        &self,
        s: &Self::Shape,
        axis: Axis,
        count: usize,
        total_angle: f64,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// `count` copies of `s` turned about `axis` (right-hand rule), given the
    /// angle `step` between neighboring copies instead of the total angle
    /// (M6-01h). Copy i turns by `k·step`, with `k = i` without `midplane`
    /// and `k = i − ⌊(count − 1)/2⌋` with it. So `s` itself (k = 0) is
    /// always one of the copies; with `midplane` and an even count the extra
    /// copy is on the positive side, and a negative `step` turns the other
    /// way. A count of 1 gives `s` alone. `s` is unchanged.
    ///
    /// A count of 0, a `step` that is zero or not finite,
    /// `(count − 1)·|step|` at or above 2π − 1e-12 (two copies would land
    /// on the same angle), or a bad axis (as in
    /// [`Kernel::pattern_circular`]) is [`KernelError::InvalidInput`],
    /// checked before the backend.
    fn pattern_circular_step(
        &self,
        s: &Self::Shape,
        axis: Axis,
        count: usize,
        step: f64,
        midplane: bool,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_circular_step`], without the copies named in
    /// `skip` (M6-01p). Copy i is the copy `pattern_circular_step` puts at
    /// index i; the result is that list without the copies named in `skip`,
    /// in the same order. The copy that is `s` unmoved can't be skipped:
    /// index 0 without `midplane`, index ⌊(count − 1)/2⌋ with it. Naming a
    /// copy twice is the same as naming it once, and an empty `skip` gives
    /// exactly `pattern_circular_step`. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_circular_step`] rejects (a count of 0, a
    /// `step` that is zero or not finite, `(count − 1)·|step|` at or above
    /// 2π − 1e-12, a bad axis), a skipped copy with `i ≥ count`, and
    /// skipping the copy that is `s` unmoved are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_circular_step_skip(
        &self,
        s: &Self::Shape,
        axis: Axis,
        count: usize,
        step: f64,
        midplane: bool,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// `count` copies of `s` spaced equally along a planar path, each keeping
    /// `s`'s orientation (translation only). The path is a chain of
    /// [`Segment2`] on `plane`, as [`Kernel::sweep`] takes it: from the
    /// first segment's start, later segments may run either way. Copy k is
    /// `s` translated by `P(sₖ) − P(0)`, where `P(t)` is the 3D point at arc
    /// length `t` along the path and `sₖ = k·L/(count − 1)`, `L` being the
    /// path's total length. So copy 0 is `s` unmoved, the last copy sits at
    /// the path's end, and a count of 1 gives `s` alone. `s` is unchanged.
    ///
    /// A count of 0, and every path or plane that [`Kernel::sweep`]'s path
    /// checks reject (empty, containing a `Circle`, segments that don't meet,
    /// non-finite numbers, a radius ≤ 0, an invalid plane), is
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path`], without the copies named in `skip`
    /// (M6-01k). Copy k is the copy `pattern_path` puts at index k; the
    /// result is that list without the copies named in `skip`, in the same
    /// order. Copy 0 (`s` unmoved) can't be skipped. Naming a copy twice is
    /// the same as naming it once, and an empty `skip` gives exactly
    /// `pattern_path`. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path`] rejects, a skipped copy with
    /// `k ≥ count`, and skipping copy 0 are [`KernelError::InvalidInput`],
    /// checked before the backend.
    fn pattern_path_skip(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path`] (same path, `sₖ = k·L/(count − 1)`, copy
    /// 0 is `s`, a count of 1 gives `s` alone), but each copy also turns
    /// with the path's direction of travel. With `θ(t)` the 2D angle of that
    /// direction at arc length `t`, measured on `plane` from `x_dir` toward
    /// `normal × x_dir`, copy k is `s` rotated about the axis through `P(0)`
    /// along `plane.normal` by `θ(sₖ) − θ(0)`, then translated by
    /// `P(sₖ) − P(0)`. Where two segments meet exactly at a copy's position,
    /// the tangent of the segment ending there is used. `s` is unchanged.
    ///
    /// Inputs are checked as for [`Kernel::pattern_path`]: the same cases are
    /// [`KernelError::InvalidInput`], before the backend.
    fn pattern_path_aligned(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path_aligned`], without the copies named in
    /// `skip` (M6-01m). Copy k is the copy `pattern_path_aligned` puts at
    /// index k; the result is that list without the copies named in `skip`,
    /// in the same order. Copy 0 (`s` unmoved) can't be skipped. Naming a
    /// copy twice is the same as naming it once, and an empty `skip` gives
    /// exactly `pattern_path_aligned`. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path_aligned`] rejects, a skipped copy
    /// with `k ≥ count`, and skipping copy 0 are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path_aligned_skip(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path`] (same path, translation only, copy k is
    /// `s` translated by `P(sₖ) − P(0)`), but given the distance between
    /// neighboring copies, measured along the path (M6-01j): `sₖ =
    /// k·spacing`, so the copies stop wherever the count runs out. Copy 0 is
    /// `s` unmoved, and a count of 1 gives `s` alone. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path`] rejects, a `spacing` that is not
    /// finite or ≤ 0, and `(count − 1)·spacing` above the path's length L
    /// plus 1e-9 (a copy would lie past the end of the path) are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path_spacing(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        spacing: f64,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path_spacing`], without the copies named in
    /// `skip` (M6-01n). Copy k is the copy `pattern_path_spacing` puts at
    /// index k; the result is that list without the copies named in `skip`,
    /// in the same order. Copy 0 (`s` unmoved) can't be skipped. Naming a
    /// copy twice is the same as naming it once, and an empty `skip` gives
    /// exactly `pattern_path_spacing`. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path_spacing`] rejects (the path and
    /// plane checks, a count of 0, a `spacing` that is not finite or ≤ 0,
    /// and `(count − 1)·spacing` above the path's length L plus 1e-9), a
    /// skipped copy with `k ≥ count`, and skipping copy 0 are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path_spacing_skip(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        spacing: f64,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path_aligned`] (copy k is `s` rotated about the
    /// axis through `P(0)` along `plane.normal` by `θ(sₖ) − θ(0)`, then
    /// translated by `P(sₖ) − P(0)`; where two segments meet exactly at a
    /// copy's position, the tangent of the segment ending there is used),
    /// but given the distance between neighboring copies, measured along the
    /// path, as in [`Kernel::pattern_path_spacing`] (M6-01l): `sₖ =
    /// k·spacing`. Copy 0 is `s` unmoved, and a count of 1 gives `s` alone.
    /// `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path_spacing`] rejects (the path and
    /// plane checks, a count of 0, a `spacing` that is not finite or ≤ 0,
    /// and `(count − 1)·spacing` above the path's length L plus 1e-9) is
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path_aligned_spacing(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        spacing: f64,
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// As [`Kernel::pattern_path_aligned_spacing`], without the copies named
    /// in `skip` (M6-01o). Copy k is the copy `pattern_path_aligned_spacing`
    /// puts at index k; the result is that list without the copies named in
    /// `skip`, in the same order. Copy 0 (`s` unmoved) can't be skipped.
    /// Naming a copy twice is the same as naming it once, and an empty
    /// `skip` gives exactly `pattern_path_aligned_spacing`. `s` is unchanged.
    ///
    /// Everything [`Kernel::pattern_path_aligned_spacing`] rejects (the path
    /// and plane checks, a count of 0, a `spacing` that is not finite or
    /// ≤ 0, and `(count − 1)·spacing` above the path's length L plus 1e-9), a
    /// skipped copy with `k ≥ count`, and skipping copy 0 are
    /// [`KernelError::InvalidInput`], checked before the backend.
    fn pattern_path_aligned_spacing_skip(
        &self,
        s: &Self::Shape,
        plane: &Workplane,
        path: &[Segment2],
        count: usize,
        spacing: f64,
        skip: &[usize],
    ) -> Result<Vec<Self::Shape>, KernelError>;

    /// Enclosed volume.
    fn volume(&self, s: &Self::Shape) -> Result<f64, KernelError>;
    /// Total area of all faces.
    fn surface_area(&self, s: &Self::Shape) -> Result<f64, KernelError>;
    /// Mass properties of the solids of `s` at the uniform `density`: volume,
    /// area, mass, center of mass, the inertia tensor about the center of
    /// mass and its principal moments, with the conventions of
    /// [`MassProperties`]. `s` is unchanged.
    ///
    /// A density that is not finite or is ≤ 0 is
    /// [`KernelError::InvalidInput`], checked before the backend, and so is a
    /// shape with no solid ([`Kernel::body_count`] 0).
    fn mass_properties(&self, s: &Self::Shape, density: f64)
        -> Result<MassProperties, KernelError>;
    /// Tight axis-aligned bounding box.
    fn bounding_box(&self, s: &Self::Shape) -> Result<BoundingBox, KernelError>;

    /// Triangulates the boundary of `s` into a [`Mesh`].
    ///
    /// `deflection` is the maximum distance between the mesh and the exact
    /// surface, in model units; it must be finite and strictly positive.
    fn tessellate(&self, s: &Self::Shape, deflection: f64) -> Result<Mesh, KernelError>;

    /// Number of distinct faces in `s`.
    fn face_count(&self, s: &Self::Shape) -> Result<usize, KernelError>;

    /// Number of distinct sub-shapes of `kind` in `s` (shared ones counted once).
    ///
    /// Valid [`SubShape`] indices for `kind` are `0..count`.
    fn sub_shape_count(&self, s: &Self::Shape, kind: TopoKind) -> Result<usize, KernelError>;
    /// The sub-shapes of `kind` adjacent to `of` in `s`, sorted by index,
    /// without duplicates.
    ///
    /// Going up, it returns the sub-shapes that contain `of` (faces of an
    /// edge, edges or faces of a vertex); going down, the ones `of` contains
    /// (edges or vertices of a face, vertices of an edge). `of.kind == kind`
    /// and an `of.index` out of range for its kind are
    /// [`KernelError::InvalidInput`], checked before anything reaches the
    /// backend.
    fn adjacent(
        &self,
        s: &Self::Shape,
        of: SubShape,
        kind: TopoKind,
    ) -> Result<Vec<SubShape>, KernelError>;

    /// The plane of the planar face `face` of `s`: a point on it and its unit
    /// outward normal (pointing out of the solid; for a lone face, the
    /// direction a positive [`Kernel::extrude`] distance goes).
    ///
    /// A `face` whose kind isn't [`TopoKind::Face`], an index out of range
    /// and a non-planar face are [`KernelError::InvalidInput`].
    fn face_plane(&self, s: &Self::Shape, face: SubShape) -> Result<(Point3, Point3), KernelError>;

    /// A work plane on the planar face `face` of `s`: `normal` is the face's
    /// outward normal (as [`Kernel::face_plane`]), `origin` is the projection
    /// of the model origin onto the plane, and `x_dir` follows
    /// [`Workplane::from_point_normal`].
    ///
    /// A `face` whose kind isn't [`TopoKind::Face`], an index out of range
    /// and a non-planar face are [`KernelError::InvalidInput`].
    fn work_plane_on_face(&self, s: &Self::Shape, face: SubShape)
        -> Result<Workplane, KernelError>;

    /// A work axis on `of`: the line of a straight edge, or the axis of a
    /// cylindrical face. `dir` is a unit vector (either sign); `origin` is
    /// the point of the line closest to the model origin.
    ///
    /// A vertex, an index out of range, a curved edge and a face that isn't
    /// cylindrical are [`KernelError::InvalidInput`].
    fn work_axis_on(&self, s: &Self::Shape, of: SubShape) -> Result<Axis, KernelError>;

    /// The position of the vertex `vertex` of `s`.
    ///
    /// A `vertex` whose kind isn't [`TopoKind::Vertex`] and an index out of
    /// range are [`KernelError::InvalidInput`].
    fn vertex_point(&self, s: &Self::Shape, vertex: SubShape) -> Result<Point3, KernelError>;

    /// A work plane tangent to the cylindrical face `face` of `s`, on the
    /// side `toward` points to. Only the part of `toward` perpendicular to
    /// the cylinder's axis is used; normalized, it is the plane's `normal`.
    /// `origin` is the projection of the model origin onto the plane, and
    /// `x_dir` follows [`Workplane::from_point_normal`].
    ///
    /// A `face` whose kind isn't [`TopoKind::Face`], an index out of range,
    /// a face that isn't cylindrical, and a `toward` that is zero,
    /// non-finite or parallel to the axis are [`KernelError::InvalidInput`].
    fn work_plane_tangent(
        &self,
        s: &Self::Shape,
        face: SubShape,
        toward: [f64; 3],
    ) -> Result<Workplane, KernelError>;

    /// The work point at half the arc length of the edge `edge` of `s`.
    ///
    /// An `edge` whose kind isn't [`TopoKind::Edge`] and an index out of
    /// range are [`KernelError::InvalidInput`].
    fn edge_midpoint(&self, s: &Self::Shape, edge: SubShape) -> Result<Point3, KernelError>;

    /// The length of the edge `edge` of `s` (its arc length, in model
    /// units). `s` is unchanged.
    ///
    /// An `edge` whose kind isn't [`TopoKind::Edge`] and an index out of
    /// range are [`KernelError::InvalidInput`], checked before the backend.
    fn edge_length(&self, s: &Self::Shape, edge: SubShape) -> Result<f64, KernelError>;

    /// The area of the face `face` of `s`. `s` is unchanged.
    ///
    /// A `face` whose kind isn't [`TopoKind::Face`] and an index out of
    /// range are [`KernelError::InvalidInput`], checked before the backend.
    fn face_area(&self, s: &Self::Shape, face: SubShape) -> Result<f64, KernelError>;

    /// Tight axis-aligned bounding box of one sub-shape of `s`. An index out
    /// of range for `of.kind` is [`KernelError::InvalidInput`], checked
    /// before anything reaches the backend.
    fn sub_shape_bounding_box(
        &self,
        s: &Self::Shape,
        of: SubShape,
    ) -> Result<BoundingBox, KernelError>;

    /// The minimum distance between `a` (or its sub-shape `a_sub`) and `b`
    /// (or its sub-shape `b_sub`), with one pair of closest points: `on_a`
    /// on the first and `on_b` on the second, so that |`on_a` − `on_b`| =
    /// `value` (see [`Distance`]). When several pairs are equally close,
    /// which pair is returned is unspecified. Touching or overlapping inputs
    /// give 0. `a` and `b` may be the same shape, and both are unchanged.
    ///
    /// A sub-shape index out of range for its kind is
    /// [`KernelError::InvalidInput`], checked before anything reaches the
    /// backend, as for [`Kernel::sub_shape_bounding_box`].
    fn min_distance(
        &self,
        a: &Self::Shape,
        a_sub: Option<SubShape>,
        b: &Self::Shape,
        b_sub: Option<SubShape>,
    ) -> Result<Distance, KernelError>;

    /// The angle in radians between the sub-shape `a_sub` of `a` and the
    /// sub-shape `b_sub` of `b`. A planar face gives its outward normal (as
    /// [`Kernel::face_plane`]); a straight edge or a cylindrical face gives a
    /// line direction of either sign (as [`Kernel::work_axis_on`]).
    ///
    /// - face–face: the angle between the two outward normals, in [0, π];
    /// - line–line: the angle between the two lines, in [0, π/2];
    /// - face–line (either order): the angle between the line and the
    ///   plane, in [0, π/2]: 0 when the line is parallel to the plane, π/2
    ///   when it is perpendicular.
    ///
    /// `a` and `b` may be the same shape, and both are unchanged. A vertex,
    /// a curved edge, a face that is neither planar nor cylindrical, and an
    /// index out of range are [`KernelError::InvalidInput`].
    fn angle(
        &self,
        a: &Self::Shape,
        a_sub: SubShape,
        b: &Self::Shape,
        b_sub: SubShape,
    ) -> Result<f64, KernelError> {
        let da = angle_direction(self, a, a_sub)?;
        let db = angle_direction(self, b, b_sub)?;
        Ok(measure::angle_between(da, db))
    }

    /// The circle of the sub-shape `sub` of `s` (see [`Circle`]):
    ///
    /// - a circular edge (a full circle or an arc) gives its circle's
    ///   center, the unit normal of its plane (either sign) and its radius;
    /// - a cylindrical face gives the unit axis direction (either sign), its
    ///   radius, and as center the point on the axis nearest the center of
    ///   the face's bounding box ([`Kernel::sub_shape_bounding_box`]).
    ///
    /// `s` is unchanged. A vertex, a straight or other non-circular edge, a
    /// face that isn't cylindrical, and an index out of range are
    /// [`KernelError::InvalidInput`].
    fn circle_of(&self, s: &Self::Shape, sub: SubShape) -> Result<Circle, KernelError>;

    /// Writes `s` to a STEP (ISO 10303-21) file at `path`, replacing any
    /// existing file. Lengths are written in millimetres.
    fn export_step(&self, s: &Self::Shape, path: &Path) -> Result<(), KernelError>;
    /// Reads every shape in the STEP file at `path` as one shape.
    ///
    /// A missing, unreadable or malformed file is an error.
    ///
    /// **Units.** A STEP file declares its length unit in its global unit
    /// context, as an `SI_UNIT` (e.g. `SI_UNIT(.MILLI.,.METRE.)`) or a
    /// `CONVERSION_BASED_UNIT` (e.g. `'INCH'` = 25.4 mm), per ISO 10303-41
    /// (*Fundamentals of product description and support*, units of
    /// measure). The returned shape is always in millimetres, the kernel's
    /// internal unit: the OCCT STEP reader converts every length to its
    /// session unit, set by `xstep.cascade.unit` and left at its default of
    /// millimetres (OCCT *STEP Translator* user guide, "Reading STEP"). So a
    /// 1 in cube imports as a 25.4 mm cube. A file with a missing or
    /// unreadable unit context is read as millimetres.
    fn import_step(&self, path: &Path) -> Result<Self::Shape, KernelError>;

    /// `s` as OCCT BRep text, the format of `cache/body-<id>.brep`
    /// (`docs/specs/FILE_FORMAT.md`; OCCT documentation, "BRep Format", as
    /// written by `BRepTools::Write`).
    ///
    /// The text holds the exact geometry and topology only, never a
    /// triangulation, so tessellating `s` first does not change it. Lengths
    /// stay in millimetres. The format version is pinned, and the same shape
    /// always gives the same text.
    fn write_brep(&self, s: &Self::Shape) -> Result<String, KernelError>;
    /// Reads OCCT BRep text written by [`Kernel::write_brep`] (or
    /// `BRepTools::Write`) back into a shape.
    ///
    /// Text that isn't BRep, or yields no shape, is an error.
    fn read_brep(&self, text: &str) -> Result<Self::Shape, KernelError>;
}

/// The direction [`Kernel::angle`] uses for `sub` of `s`: a planar face's
/// outward normal, or the line of a straight edge or cylindrical face.
fn angle_direction<K: Kernel + ?Sized>(
    k: &K,
    s: &K::Shape,
    sub: SubShape,
) -> Result<measure::Direction, KernelError> {
    match sub.kind {
        TopoKind::Vertex => Err(KernelError::InvalidInput(format!(
            "vertex {} has no direction to measure an angle with",
            sub.index
        ))),
        TopoKind::Edge => Ok(measure::Direction::Line(k.work_axis_on(s, sub)?.dir)),
        TopoKind::Face => match k.face_plane(s, sub) {
            Ok((_, normal)) => Ok(measure::Direction::Normal(normal)),
            Err(KernelError::InvalidInput(_)) => {
                Ok(measure::Direction::Line(k.work_axis_on(s, sub)?.dir))
            }
            Err(e) => Err(e),
        },
    }
}

/// Rejects a size that is not finite or not strictly positive.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn validate_size(name: &str, v: f64) -> Result<(), KernelError> {
    if !v.is_finite() || v <= 0.0 {
        return Err(KernelError::InvalidInput(format!(
            "{name} must be finite and > 0, got {v}"
        )));
    }
    Ok(())
}

/// Rejects a position with a non-finite coordinate.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn validate_point(name: &str, p: Point3) -> Result<(), KernelError> {
    if p.iter().any(|c| !c.is_finite()) {
        return Err(KernelError::InvalidInput(format!(
            "{name} must have finite coordinates, got {p:?}"
        )));
    }
    Ok(())
}

/// Converts a file path to the NUL-terminated UTF-8 string the backend takes.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn path_to_cstring(path: &Path) -> Result<CString, KernelError> {
    let utf8 = path.to_str().ok_or_else(|| {
        KernelError::InvalidInput(format!("path is not valid UTF-8: {}", path.display()))
    })?;
    CString::new(utf8)
        .map_err(|_| KernelError::InvalidInput(format!("path contains NUL: {}", path.display())))
}

/// Checks that `path` names an existing regular file, then converts it as
/// [`path_to_cstring`] does.
#[cfg_attr(not(feature = "occt"), allow(dead_code))]
pub(crate) fn input_file_cstring(path: &Path) -> Result<CString, KernelError> {
    if !path.is_file() {
        return Err(KernelError::InvalidInput(format!(
            "no such file: {}",
            path.display()
        )));
    }
    path_to_cstring(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_positive_or_non_finite_sizes() {
        assert!(validate_size("dx", 1.0).is_ok());
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                validate_size("dx", bad),
                Err(KernelError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn rejects_non_finite_points() {
        assert!(validate_point("corner", [0.0, -5.0, 1e9]).is_ok());
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(validate_point("corner", [bad, 0.0, 0.0]).is_err());
            assert!(validate_point("corner", [0.0, bad, 0.0]).is_err());
            assert!(validate_point("corner", [0.0, 0.0, bad]).is_err());
        }
    }

    #[test]
    fn input_file_must_exist() {
        let missing = std::env::temp_dir().join("swx-kernel-no-such-file.step");
        assert!(matches!(
            input_file_cstring(&missing),
            Err(KernelError::InvalidInput(_))
        ));
        assert!(matches!(
            input_file_cstring(&std::env::temp_dir()),
            Err(KernelError::InvalidInput(_))
        ));
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(input_file_cstring(&manifest).is_ok());
    }

    #[test]
    fn path_with_nul_is_rejected() {
        assert!(matches!(
            path_to_cstring(Path::new("a\0b.step")),
            Err(KernelError::InvalidInput(_))
        ));
        assert_eq!(
            path_to_cstring(Path::new("out/a.step")).unwrap().as_bytes(),
            b"out/a.step"
        );
    }
}
