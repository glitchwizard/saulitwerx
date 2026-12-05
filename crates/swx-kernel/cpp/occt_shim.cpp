// C ABI shim between swx-kernel (Rust) and OpenCascade (C++).
//
// Every exported function is `noexcept` and catches all C++ exceptions, so no
// exception ever unwinds across the FFI boundary. Failures are reported as a
// negative status code.
//
// Shapes cross the boundary as opaque `SwxShape*` handles that own a heap
// `TopoDS_Shape`. Rust frees each handle exactly once with `swx_occt_shape_free`.

#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_BooleanOperation.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepAlgoAPI_Splitter.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepFilletAPI_MakeChamfer.hxx>
#include <BRepFilletAPI_MakeFillet.hxx>
#include <BRepGProp.hxx>
#include <BRepLib.hxx>
#include <BRepLProp_SLProps.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepOffset_MakeOffset.hxx>
#include <BRepOffsetAPI_DraftAngle.hxx>
#include <BRepOffsetAPI_MakeOffsetShape.hxx>
#include <BRepOffsetAPI_MakePipe.hxx>
#include <BRepOffsetAPI_MakePipeShell.hxx>
#include <BRepOffsetAPI_MakeThickSolid.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakeHalfSpace.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepPrimAPI_MakeRevol.hxx>
#include <BRepPrimAPI_MakeSphere.hxx>
#include <BRepTools.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <ElSLib.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <GProp_GProps.hxx>
#include <Geom2d_Line.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Plane.hxx>
#include <IFSelect_ReturnStatus.hxx>
#include <Poly_Triangulation.hxx>
#include <STEPControl_Reader.hxx>
#include <STEPControl_Writer.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <Standard_Failure.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopLoc_Location.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Shape.hxx>
#include <TopoDS_Vertex.hxx>
#include <TopoDS_Wire.hxx>
#include <TopTools_FormatVersion.hxx>
#include <TopTools_IndexedDataMapOfShapeListOfShape.hxx>
#include <TopTools_IndexedMapOfShape.hxx>
#include <TopTools_ListOfShape.hxx>
#include <TopTools_ListIteratorOfListOfShape.hxx>
#include <gp_Ax1.hxx>
#include <gp_Ax2.hxx>
#include <gp_Ax3.hxx>
#include <gp_Circ.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Dir.hxx>
#include <gp_Dir2d.hxx>
#include <gp_Lin2d.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Lin.hxx>
#include <gp_Mat.hxx>
#include <gp_Pln.hxx>
#include <gp_Pnt.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec.hxx>

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>
#include <memory>
#include <mutex>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

struct SwxShape {
    TopoDS_Shape shape;
};

// Triangle mesh: xyz triples for positions and normals, three indices per triangle.
struct SwxMesh {
    std::vector<float> positions;
    std::vector<float> normals;
    std::vector<uint32_t> indices;
};

namespace {

// Stores a successfully built, non-null shape in a new handle.
int emit(const TopoDS_Shape& shape, SwxShape** out) {
    if (shape.IsNull()) {
        return -1;
    }
    *out = new SwxShape{shape};
    return 0;
}

// Maps a sub-shape kind code (0 face, 1 edge, 2 vertex) to its OCCT type.
bool topo_kind(int kind, TopAbs_ShapeEnum* out) {
    switch (kind) {
        case 0: *out = TopAbs_FACE; return true;
        case 1: *out = TopAbs_EDGE; return true;
        case 2: *out = TopAbs_VERTEX; return true;
        default: return false;
    }
}

// OCCT's data-exchange layer keeps process-global state (static controllers
// and parameter tables), so STEP reads and writes are serialized.
std::mutex step_mutex;

}  // namespace

extern "C" {

// Axis-aligned box with its minimum corner at (x, y, z).
int swx_occt_make_box(double x, double y, double z, double dx, double dy, double dz,
                      SwxShape** out) noexcept {
    if (out == nullptr) {
        return -1;
    }
    try {
        BRepPrimAPI_MakeBox maker(gp_Pnt(x, y, z), dx, dy, dz);
        return emit(maker.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// Cylinder along +Z with its base circle centered at (x, y, z).
int swx_occt_make_cylinder(double x, double y, double z, double radius, double height,
                           SwxShape** out) noexcept {
    if (out == nullptr) {
        return -1;
    }
    try {
        gp_Ax2 axis(gp_Pnt(x, y, z), gp_Dir(0.0, 0.0, 1.0));
        BRepPrimAPI_MakeCylinder maker(axis, radius, height);
        return emit(maker.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// Sphere centered at (x, y, z).
int swx_occt_make_sphere(double x, double y, double z, double radius, SwxShape** out) noexcept {
    if (out == nullptr) {
        return -1;
    }
    try {
        BRepPrimAPI_MakeSphere maker(gp_Pnt(x, y, z), radius);
        return emit(maker.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// Boolean operation: 0 = union (fuse), 1 = cut (a minus b), 2 = intersect (common).
int swx_occt_boolean(int op, const SwxShape* a, const SwxShape* b, SwxShape** out) noexcept {
    if (a == nullptr || b == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopoDS_Shape result;
        bool ok = false;
        switch (op) {
            case 0: {
                BRepAlgoAPI_Fuse algo(a->shape, b->shape);
                ok = algo.IsDone() && !algo.HasErrors();
                if (ok) result = algo.Shape();
                break;
            }
            case 1: {
                BRepAlgoAPI_Cut algo(a->shape, b->shape);
                ok = algo.IsDone() && !algo.HasErrors();
                if (ok) result = algo.Shape();
                break;
            }
            case 2: {
                BRepAlgoAPI_Common algo(a->shape, b->shape);
                ok = algo.IsDone() && !algo.HasErrors();
                if (ok) result = algo.Shape();
                break;
            }
            default:
                return -1;
        }
        if (!ok) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Number of distinct solids in `s` (TopExp::MapShapes with TopAbs_SOLID;
// OCCT reference documentation: TopExp, TopTools_IndexedMapOfShape). Writes
// it to `out`. Returns -1 on any failure.
int swx_occt_solid_count(const SwxShape* s, size_t* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape solids;
        TopExp::MapShapes(s->shape, TopAbs_SOLID, solids);
        *out = static_cast<size_t>(solids.Extent());
        return 0;
    } catch (...) {
        return -1;
    }
}

// Solid `index` (0-based, in the TopExp::MapShapes solid order) of `s` as a
// new, independently owned shape. Returns -1 on any failure (including an
// index out of range).
int swx_occt_solid(const SwxShape* s, size_t index, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape solids;
        TopExp::MapShapes(s->shape, TopAbs_SOLID, solids);
        if (index >= static_cast<size_t>(solids.Extent())) {
            return -1;
        }
        return emit(solids(static_cast<int>(index) + 1), out);
    } catch (...) {
        return -1;
    }
}

// As swx_occt_boolean, plus the face history (OCCT reference documentation:
// BRepAlgoAPI_BooleanOperation, BRepBuilderAPI_MakeShape::Modified and
// IsDeleted; TopExp::MapShapes).
//
// The input faces are the faces of `a` in its TopExp::MapShapes order, then
// those of `b`; `n_in` must equal their total. For each, `counts[i]` receives
// the number of its images in the result and `images` receives the images'
// 0-based face indices in the result, input after input, each run sorted and
// without duplicates. A deleted face has no image; a face OCCT neither
// modifies nor deletes is its own image when the result contains it.
// `images` holds `cap` entries. When more are needed, `*needed` receives the
// count, nothing else is written and the call returns 2; on success
// `*needed` is the count written.
int swx_occt_boolean_tracked(int op, const SwxShape* a, const SwxShape* b, size_t n_in,
                             size_t* counts, size_t* images, size_t cap, size_t* needed,
                             SwxShape** out) noexcept {
    if (a == nullptr || b == nullptr || counts == nullptr || needed == nullptr ||
        out == nullptr || (images == nullptr && cap > 0)) {
        return -1;
    }
    try {
        std::unique_ptr<BRepAlgoAPI_BooleanOperation> algo;
        switch (op) {
            case 0: algo.reset(new BRepAlgoAPI_Fuse(a->shape, b->shape)); break;
            case 1: algo.reset(new BRepAlgoAPI_Cut(a->shape, b->shape)); break;
            case 2: algo.reset(new BRepAlgoAPI_Common(a->shape, b->shape)); break;
            default: return -1;
        }
        if (!algo->IsDone() || algo->HasErrors()) {
            return -1;
        }
        const TopoDS_Shape result = algo->Shape();
        if (result.IsNull()) {
            return -1;
        }
        TopTools_IndexedMapOfShape result_faces;
        TopExp::MapShapes(result, TopAbs_FACE, result_faces);
        TopTools_IndexedMapOfShape faces_a, faces_b;
        TopExp::MapShapes(a->shape, TopAbs_FACE, faces_a);
        TopExp::MapShapes(b->shape, TopAbs_FACE, faces_b);
        if (static_cast<size_t>(faces_a.Extent() + faces_b.Extent()) != n_in) {
            return -1;
        }

        std::vector<std::vector<size_t>> found(n_in);
        size_t total = 0;
        for (size_t i = 0; i < n_in; ++i) {
            const int na = faces_a.Extent();
            const TopoDS_Shape& face = static_cast<int>(i) < na
                                           ? faces_a(static_cast<int>(i) + 1)
                                           : faces_b(static_cast<int>(i) - na + 1);
            std::vector<size_t>& out_i = found[i];
            if (!algo->IsDeleted(face)) {
                const TopTools_ListOfShape& modified = algo->Modified(face);
                if (modified.IsEmpty()) {
                    const int k = result_faces.FindIndex(face);
                    if (k > 0) out_i.push_back(static_cast<size_t>(k - 1));
                } else {
                    for (TopTools_ListIteratorOfListOfShape it(modified); it.More(); it.Next()) {
                        const int k = result_faces.FindIndex(it.Value());
                        if (k > 0) out_i.push_back(static_cast<size_t>(k - 1));
                    }
                }
            }
            std::sort(out_i.begin(), out_i.end());
            out_i.erase(std::unique(out_i.begin(), out_i.end()), out_i.end());
            total += out_i.size();
        }
        *needed = total;
        if (total > cap) {
            return 2;
        }
        size_t at = 0;
        for (size_t i = 0; i < n_in; ++i) {
            counts[i] = found[i].size();
            for (size_t k : found[i]) images[at++] = k;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Planar face from oriented loops (OCCT reference documentation:
// BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeWire, BRepBuilderAPI_MakeFace,
// BRepCheck_Analyzer).
//
// `plane` holds origin, x direction and normal (9 doubles, unit axes). The 2D
// point (u, v) maps to origin + u * x + v * (normal x x). `loop_sizes[l]` edges
// belong to loop l; loop 0 is the outer loop (counterclockwise about the
// normal), the rest are holes (clockwise). Each edge is 8 doubles: kind (0 line,
// 1/2 arc counter/clockwise, 3/4 circle counter/clockwise), from u v, to u v,
// center u v, radius. Edge i ends exactly where edge i + 1 starts, so the
// edges of a loop share one vertex at each junction. Fails if OCCT finds the
// face invalid, e.g. a self-intersecting loop or a hole outside the outer loop.
// When `built` is not null it receives the face's edge for each input edge, in
// input order (BRepBuilderAPI_MakeWire::Edge, the edge as the wire holds it).
// Throws on OCCT failures; the extern "C" callers catch.
static int build_face(const double* plane, size_t n_loops, const size_t* loop_sizes,
                      const double* edges, TopoDS_Face* result_out,
                      std::vector<TopoDS_Edge>* built) {
    {
        const gp_Pnt origin(plane[0], plane[1], plane[2]);
        const gp_Dir x_dir(plane[3], plane[4], plane[5]);
        const gp_Dir normal(plane[6], plane[7], plane[8]);
        const gp_Ax3 axes(origin, normal, x_dir);
        const gp_Vec u_vec(axes.XDirection());
        const gp_Vec v_vec(axes.YDirection());
        auto to_3d = [&](double u, double v) { return origin.Translated(u_vec * u + v_vec * v); };

        std::vector<TopoDS_Wire> wires;
        const double* e = edges;
        for (size_t l = 0; l < n_loops; ++l) {
            const size_t n = loop_sizes[l];
            if (n == 0) {
                return -1;
            }
            std::vector<TopoDS_Vertex> vertices;
            for (size_t i = 0; i < n; ++i) {
                vertices.push_back(BRepBuilderAPI_MakeVertex(to_3d(e[8 * i + 1], e[8 * i + 2])));
            }
            BRepBuilderAPI_MakeWire wire;
            for (size_t i = 0; i < n; ++i, e += 8) {
                const int kind = static_cast<int>(e[0]);
                if (kind < 0 || kind > 4) {
                    return -1;
                }
                const TopoDS_Vertex& from = vertices[i];
                const TopoDS_Vertex& to = vertices[(i + 1) % n];
                const gp_Dir axis = (kind == 1 || kind == 3) ? normal : normal.Reversed();
                const gp_Circ circ(gp_Ax2(to_3d(e[5], e[6]), axis, x_dir), e[7]);
                BRepBuilderAPI_MakeEdge edge = [&]() {
                    switch (kind) {
                        case 0:
                            return BRepBuilderAPI_MakeEdge(from, to);
                        case 1:
                        case 2:
                            return BRepBuilderAPI_MakeEdge(circ, from, to);
                        default:
                            return BRepBuilderAPI_MakeEdge(circ);
                    }
                }();
                if (!edge.IsDone()) {
                    return -1;
                }
                wire.Add(edge.Edge());
                if (!wire.IsDone()) {
                    return -1;
                }
                if (built != nullptr) {
                    built->push_back(wire.Edge());
                }
            }
            wires.push_back(wire.Wire());
        }

        BRepBuilderAPI_MakeFace face(gp_Pln(axes), wires[0], Standard_True);
        for (size_t l = 1; l < wires.size(); ++l) {
            face.Add(wires[l]);
        }
        if (!face.IsDone()) {
            return -1;
        }
        const TopoDS_Face result = face.Face();
        if (!BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        *result_out = result;
        return 0;
    }
}

int swx_occt_make_face(const double* plane, size_t n_loops, const size_t* loop_sizes,
                       const double* edges, SwxShape** out) noexcept {
    if (plane == nullptr || loop_sizes == nullptr || edges == nullptr || out == nullptr ||
        n_loops == 0) {
        return -1;
    }
    try {
        TopoDS_Face face;
        if (build_face(plane, n_loops, loop_sizes, edges, &face, nullptr) != 0) {
            return -1;
        }
        return emit(face, out);
    } catch (...) {
        return -1;
    }
}

// As swx_occt_make_face, and writes to `edge_indices[i]` (n_edges entries, the
// sum of `loop_sizes`) the 0-based TopExp::MapShapes edge index, in the new
// face, of the edge built from input edge i.
int swx_occt_make_face_tracked(const double* plane, size_t n_loops, const size_t* loop_sizes,
                               const double* edges, size_t n_edges, size_t* edge_indices,
                               SwxShape** out) noexcept {
    if (plane == nullptr || loop_sizes == nullptr || edges == nullptr || out == nullptr ||
        edge_indices == nullptr || n_loops == 0) {
        return -1;
    }
    try {
        TopoDS_Face face;
        std::vector<TopoDS_Edge> built;
        if (build_face(plane, n_loops, loop_sizes, edges, &face, &built) != 0 ||
            built.size() != n_edges) {
            return -1;
        }
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(face, TopAbs_EDGE, map);
        for (size_t i = 0; i < n_edges; ++i) {
            const int k = map.FindIndex(built[i]);
            if (k <= 0) {
                return -1;
            }
            edge_indices[i] = static_cast<size_t>(k - 1);
        }
        return emit(face, out);
    } catch (...) {
        return -1;
    }
}

// Solid swept from a planar face along its outward plane normal (OCCT
// reference documentation: BRepPrimAPI_MakePrism). The face is first moved
// `offset` along the normal, then swept `length` (> 0) along it, so the sweep
// always follows the face normal and the solid is never inside out.
// Moves planar face `s` `offset` along its outward normal into `moved` and
// writes that normal to `normal`. Returns false if `s` is not a planar face.
static bool moved_face(const SwxShape* s, double offset, TopoDS_Face* moved, gp_Dir* normal) {
    if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
        return false;
    }
    const TopoDS_Face& face = TopoDS::Face(s->shape);
    Handle(Geom_Plane) plane = Handle(Geom_Plane)::DownCast(BRep_Tool::Surface(face));
    if (plane.IsNull()) {
        return false;
    }
    *normal = plane->Axis().Direction();
    if (face.Orientation() == TopAbs_REVERSED) {
        normal->Reverse();
    }
    gp_Trsf shift;
    shift.SetTranslation(gp_Vec(*normal) * offset);
    *moved = TopoDS::Face(face.Moved(TopLoc_Location(shift)));
    return true;
}

int swx_occt_extrude(const SwxShape* s, double offset, double length, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr || !(length > 0.0)) {
        return -1;
    }
    try {
        TopoDS_Face face;
        gp_Dir normal;
        if (!moved_face(s, offset, &face, &normal)) {
            return -1;
        }
        BRepPrimAPI_MakePrism prism(face, gp_Vec(normal) * length);
        if (!prism.IsDone()) {
            return -1;
        }
        return emit(prism.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// As swx_occt_extrude, plus its history as 0-based TopExp::MapShapes indices
// in the result: `caps[0]`/`caps[1]` are the start and end cap faces
// (BRepPrimAPI_MakePrism::FirstShape/LastShape), and `sides[i]` is the face
// swept from edge i of the input face (Generated). `n_sides` must equal the
// input face's edge count. Moving a face keeps its sub-shape order, so edge i
// of the moved face is edge i of the input face.
int swx_occt_extrude_tracked(const SwxShape* s, double offset, double length, size_t* caps,
                             size_t* sides, size_t n_sides, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr || caps == nullptr || (sides == nullptr && n_sides > 0) ||
        !(length > 0.0)) {
        return -1;
    }
    try {
        TopoDS_Face face;
        gp_Dir normal;
        if (!moved_face(s, offset, &face, &normal)) {
            return -1;
        }
        BRepPrimAPI_MakePrism prism(face, gp_Vec(normal) * length);
        if (!prism.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = prism.Shape();
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(result, TopAbs_FACE, faces);
        auto face_index = [&](const TopoDS_Shape& f, size_t* at) {
            if (f.IsNull() || f.ShapeType() != TopAbs_FACE) {
                return false;
            }
            const int k = faces.FindIndex(f);
            if (k <= 0) {
                return false;
            }
            *at = static_cast<size_t>(k - 1);
            return true;
        };
        if (!face_index(prism.FirstShape(), &caps[0]) ||
            !face_index(prism.LastShape(), &caps[1])) {
            return -1;
        }
        TopTools_IndexedMapOfShape edges;
        TopExp::MapShapes(face, TopAbs_EDGE, edges);
        if (static_cast<size_t>(edges.Extent()) != n_sides) {
            return -1;
        }
        for (size_t i = 0; i < n_sides; ++i) {
            const TopTools_ListOfShape& gen = prism.Generated(edges.FindKey(static_cast<int>(i) + 1));
            if (gen.Extent() != 1 || !face_index(gen.First(), &sides[i])) {
                return -1;
            }
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Solid swept by turning a planar face `angle` radians about the axis through
// (ox, oy, oz) with direction (dx, dy, dz) (OCCT reference documentation:
// BRepPrimAPI_MakeRevol). A positive angle turns counterclockwise looking
// down the axis direction (right-hand rule). The caller validates the inputs.
int swx_occt_revolve(const SwxShape* s, double ox, double oy, double oz, double dx, double dy,
                     double dz, double angle, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr || !(angle > 0.0)) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        gp_Ax1 axis(gp_Pnt(ox, oy, oz), gp_Dir(dx, dy, dz));
        BRepPrimAPI_MakeRevol revol(s->shape, axis, angle);
        if (!revol.IsDone()) {
            return -1;
        }
        return emit(revol.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// A transformed copy of `s` (BRepBuilderAPI_Transform with copy = true, so
// `s` is unchanged). `kind` 0: mirror across the plane through p[0..3] with
// normal p[3..6] (gp_Trsf::SetMirror(gp_Ax2)). 1: translate by p[0..3]
// (SetTranslation). 2: rotate by p[6] radians about the axis through
// p[0..3] along p[3..6] (SetRotation). Rust validates the inputs first
// (pattern.rs); a zero direction still fails safely here (gp_Dir throws).
int swx_occt_transform(const SwxShape* s, int kind, const double* p, SwxShape** out) noexcept {
    if (s == nullptr || p == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull()) {
            return -1;
        }
        gp_Trsf trsf;
        switch (kind) {
        case 0:
            trsf.SetMirror(gp_Ax2(gp_Pnt(p[0], p[1], p[2]), gp_Dir(p[3], p[4], p[5])));
            break;
        case 1:
            trsf.SetTranslation(gp_Vec(p[0], p[1], p[2]));
            break;
        case 2:
            trsf.SetRotation(gp_Ax1(gp_Pnt(p[0], p[1], p[2]), gp_Dir(p[3], p[4], p[5])), p[6]);
            break;
        default:
            return -1;
        }
        BRepBuilderAPI_Transform maker(s->shape, trsf, Standard_True);
        if (!maker.IsDone()) {
            return -1;
        }
        return emit(maker.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// The part of `s` on one side of the infinite plane through (ox, oy, oz)
// with normal (nx, ny, nz): the Boolean common of `s` with the half-space
// (BRepPrimAPI_MakeHalfSpace on an unbounded planar face, with the
// reference point one unit along +normal when `side` > 0 and along -normal
// otherwise). The result may hold several solids, or none when `s` lies
// wholly on the other side; Rust lists them (`Kernel::bodies`). `s` is
// unchanged. Rust validates the plane first (pattern.rs); a zero normal
// still fails safely here (gp_Dir throws).
int swx_occt_split_half(const SwxShape* s, double ox, double oy, double oz, double nx, double ny,
                        double nz, int side, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull()) {
            return -1;
        }
        gp_Pnt origin(ox, oy, oz);
        gp_Dir normal(nx, ny, nz);
        BRepBuilderAPI_MakeFace face(gp_Pln(origin, normal));
        if (!face.IsDone()) {
            return -1;
        }
        double sign = side > 0 ? 1.0 : -1.0;
        gp_Pnt ref(ox + sign * normal.X(), oy + sign * normal.Y(), oz + sign * normal.Z());
        BRepPrimAPI_MakeHalfSpace half(face.Face(), ref);
        BRepAlgoAPI_Common common(s->shape, half.Solid());
        if (!common.IsDone() || common.HasErrors()) {
            return -1;
        }
        return emit(common.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// The solids of `shape` with their faces divided where the faces in `tools`
// cross them; the geometry is unchanged. Each shell of each solid is split on
// its own by the General Fuse splitter (BRepAlgoAPI_Splitter; OCCT "Boolean
// Operations" user guide, Splitter algorithm), with the shell as the argument,
// so only the shell's pieces are kept: a shell bounds no volume, so its faces
// are divided without separating the solid. The split shells are made into a
// solid again (BRepBuilderAPI_MakeSolid, then BRepLib::OrientClosedSolid). One
// solid in gives one solid out; several give a compound. Returns -1 when
// `shape` has no solid. Throws on OCCT failures; the extern "C" callers catch.
static int split_shells(const TopoDS_Shape& shape, const TopTools_ListOfShape& tools,
                        SwxShape** out) {
    std::vector<TopoDS_Shape> solids;
    for (TopExp_Explorer sx(shape, TopAbs_SOLID); sx.More(); sx.Next()) {
        BRepBuilderAPI_MakeSolid make;
        for (TopExp_Explorer hx(sx.Current(), TopAbs_SHELL); hx.More(); hx.Next()) {
            TopTools_ListOfShape args;
            args.Append(hx.Current());
            BRepAlgoAPI_Splitter splitter;
            splitter.SetArguments(args);
            splitter.SetTools(tools);
            splitter.Build();
            if (!splitter.IsDone() || splitter.HasErrors()) {
                return -1;
            }
            int shells = 0;
            for (TopExp_Explorer rx(splitter.Shape(), TopAbs_SHELL); rx.More(); rx.Next()) {
                make.Add(TopoDS::Shell(rx.Current()));
                ++shells;
            }
            if (shells != 1) {
                return -1;
            }
        }
        if (!make.IsDone()) {
            return -1;
        }
        TopoDS_Solid solid = make.Solid();
        if (!BRepLib::OrientClosedSolid(solid)) {
            return -1;
        }
        solids.push_back(solid);
    }
    if (solids.empty()) {
        return -1;
    }
    if (solids.size() == 1) {
        return emit(solids[0], out);
    }
    BRep_Builder builder;
    TopoDS_Compound compound;
    builder.MakeCompound(compound);
    for (const TopoDS_Shape& solid : solids) {
        builder.Add(compound, solid);
    }
    return emit(compound, out);
}

// The solids of `s` with every face that face `index` (0-based,
// TopExp::MapShapes order) of `tool` crosses divided along the intersection,
// by split_shells. The tool face is used as it is, not extended. Returns -1
// when `index` is out of range or `s` has no solid. `s` and `tool` are
// unchanged. Rust checks the index first (occt.rs).
int swx_occt_split_faces_by_face(const SwxShape* s, const SwxShape* tool, size_t index,
                                 SwxShape** out) noexcept {
    if (s == nullptr || tool == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || tool->shape.IsNull()) {
            return -1;
        }
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(tool->shape, TopAbs_FACE, faces);
        if (index >= static_cast<size_t>(faces.Extent())) {
            return -1;
        }
        TopTools_ListOfShape tools;
        tools.Append(faces.FindKey(static_cast<int>(index) + 1));
        return split_shells(s->shape, tools, out);
    } catch (...) {
        return -1;
    }
}

// The solids of `s` with every face that the infinite plane through
// (ox, oy, oz) with normal (nx, ny, nz) crosses divided along the
// intersection; the geometry is unchanged. Each shell of each solid is split
// on its own by the General Fuse splitter (BRepAlgoAPI_Splitter; OCCT
// "Boolean Operations" user guide, Splitter algorithm), with the shell as the
// argument and a planar face larger than `s`'s bounding box as the tool, so
// only the shell's pieces are kept. A shell bounds no volume, so its faces
// are divided without separating the solid. The split shells are made into
// a solid again (BRepBuilderAPI_MakeSolid, then BRepLib::OrientClosedSolid).
// One solid in gives one solid out; several give a compound. Returns -1 when
// `s` has no solid. `s` is unchanged. Rust validates the plane first
// (split.rs); a zero normal still fails safely here (gp_Dir throws).
int swx_occt_split_faces(const SwxShape* s, double ox, double oy, double oz, double nx,
                         double ny, double nz, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull()) {
            return -1;
        }
        gp_Pln plane(gp_Pnt(ox, oy, oz), gp_Dir(nx, ny, nz));
        Bnd_Box box;
        BRepBndLib::Add(s->shape, box);
        if (box.IsVoid()) {
            return -1;
        }
        double x0, y0, z0, x1, y1, z1;
        box.Get(x0, y0, z0, x1, y1, z1);
        gp_Pnt center((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
        // A square on the plane, centered on the box center's projection,
        // whose half side exceeds the box diagonal: it crosses all of `s`.
        double half = std::sqrt(box.SquareExtent()) + 1.0;
        double u = 0.0, v = 0.0;
        ElSLib::Parameters(plane, center, u, v);
        BRepBuilderAPI_MakeFace tool(plane, u - half, u + half, v - half, v + half);
        if (!tool.IsDone()) {
            return -1;
        }
        TopTools_ListOfShape tools;
        tools.Append(tool.Face());

        std::vector<TopoDS_Shape> solids;
        for (TopExp_Explorer sx(s->shape, TopAbs_SOLID); sx.More(); sx.Next()) {
            BRepBuilderAPI_MakeSolid make;
            for (TopExp_Explorer hx(sx.Current(), TopAbs_SHELL); hx.More(); hx.Next()) {
                TopTools_ListOfShape args;
                args.Append(hx.Current());
                BRepAlgoAPI_Splitter splitter;
                splitter.SetArguments(args);
                splitter.SetTools(tools);
                splitter.Build();
                if (!splitter.IsDone() || splitter.HasErrors()) {
                    return -1;
                }
                int shells = 0;
                for (TopExp_Explorer rx(splitter.Shape(), TopAbs_SHELL); rx.More(); rx.Next()) {
                    make.Add(TopoDS::Shell(rx.Current()));
                    ++shells;
                }
                if (shells != 1) {
                    return -1;
                }
            }
            if (!make.IsDone()) {
                return -1;
            }
            TopoDS_Solid solid = make.Solid();
            if (!BRepLib::OrientClosedSolid(solid)) {
                return -1;
            }
            solids.push_back(solid);
        }
        if (solids.empty()) {
            return -1;
        }
        if (solids.size() == 1) {
            return emit(solids[0], out);
        }
        BRep_Builder builder;
        TopoDS_Compound compound;
        builder.MakeCompound(compound);
        for (const TopoDS_Shape& solid : solids) {
            builder.Add(compound, solid);
        }
        return emit(compound, out);
    } catch (...) {
        return -1;
    }
}

// `s` cut by face `face` (0-based, TopExp::MapShapes order) of `tool`, used
// as it is (not extended): the General Fuse splitter (BRepAlgoAPI_Splitter;
// OCCT "Boolean Operations" user guide, Splitter algorithm) with `s` as the
// argument and the face as the tool, so only `s`'s pieces are kept. A solid
// is divided only where the face crosses it from boundary to boundary. The
// result is a compound of the pieces; Rust lists its solids
// (`Kernel::bodies`). `s` and `tool` are unchanged. Rust checks the face
// index first (occt.rs); an out-of-range index still fails here.
int swx_occt_split_by_face(const SwxShape* s, const SwxShape* tool, size_t face,
                           SwxShape** out) noexcept {
    if (s == nullptr || tool == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || tool->shape.IsNull()) {
            return -1;
        }
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(tool->shape, TopAbs_FACE, faces);
        if (face >= static_cast<size_t>(faces.Extent())) {
            return -1;
        }
        TopTools_ListOfShape args;
        args.Append(s->shape);
        TopTools_ListOfShape tools;
        tools.Append(faces.FindKey(static_cast<int>(face) + 1));
        BRepAlgoAPI_Splitter splitter;
        splitter.SetArguments(args);
        splitter.SetTools(tools);
        splitter.Build();
        if (!splitter.IsDone() || splitter.HasErrors()) {
            return -1;
        }
        return emit(splitter.Shape(), out);
    } catch (...) {
        return -1;
    }
}

// Data for the revolve input checks, which Rust makes (profile.rs,
// `check_revolve_profile`). For a planar face `s` and an axis through
// (ox, oy, oz) with unit direction (dx, dy, dz), writes 8 doubles to `out`:
// a point on the face's plane (3), the plane's unit normal n (3), and the
// minimum and maximum over the face of the signed distance (P - O) . w, with
// w = d x n. When the axis lies in the plane, w is the in-plane unit vector
// perpendicular to the axis, so that distance tells which side of the axis P
// is on.
//
// The distance is linear in P, so its extremes over the face lie on the
// boundary edges. On a line they are at the end points. On a circle
// P(t) = C + r (cos t X + sin t Y) it is (C - O) . w + r (a cos t + b sin t)
// with a = X . w, b = Y . w, and a cos t + b sin t = R cos(t - atan2(b, a)),
// R = sqrt(a^2 + b^2) (harmonic addition), so the extremes are at
// t = atan2(b, a) and that plus pi, where they fall inside the edge's
// parameter range, and at the end points. Any other curve type is sampled at
// 256 points. Returns -1 when `s` is not a planar face.
int swx_occt_revolve_profile(const SwxShape* s, double ox, double oy, double oz, double dx,
                             double dy, double dz, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        BRepAdaptor_Surface surface(TopoDS::Face(s->shape));
        if (surface.GetType() != GeomAbs_Plane) {
            return -1;
        }
        const gp_Pln plane = surface.Plane();
        const gp_Pnt p0 = plane.Location();
        const gp_Dir n = plane.Axis().Direction();
        const gp_Pnt origin(ox, oy, oz);
        const gp_Vec w = gp_Vec(dx, dy, dz).Crossed(gp_Vec(n));
        double lo = std::numeric_limits<double>::infinity();
        double hi = -lo;
        auto add = [&](const gp_Pnt& p) {
            const double v = gp_Vec(origin, p).Dot(w);
            lo = std::min(lo, v);
            hi = std::max(hi, v);
        };
        constexpr double kPi = 3.14159265358979323846;
        constexpr double kTwoPi = 2.0 * kPi;
        for (TopExp_Explorer ex(s->shape, TopAbs_EDGE); ex.More(); ex.Next()) {
            BRepAdaptor_Curve curve(TopoDS::Edge(ex.Current()));
            const double first = curve.FirstParameter();
            const double last = curve.LastParameter();
            add(curve.Value(first));
            add(curve.Value(last));
            if (curve.GetType() == GeomAbs_Line) {
                continue;
            }
            if (curve.GetType() == GeomAbs_Circle) {
                const gp_Ax2 pos = curve.Circle().Position();
                const double a = gp_Vec(pos.XDirection()).Dot(w);
                const double b = gp_Vec(pos.YDirection()).Dot(w);
                const double t0 = std::atan2(b, a);
                for (double t : {t0, t0 + kPi}) {
                    // Shift t into [first, first + 2 pi) before the range test.
                    t = first + std::fmod(std::fmod(t - first, kTwoPi) + kTwoPi, kTwoPi);
                    if (t <= last) {
                        add(curve.Value(t));
                    }
                }
                continue;
            }
            constexpr int kSamples = 256;
            for (int i = 1; i < kSamples; ++i) {
                add(curve.Value(first + (last - first) * i / kSamples));
            }
        }
        if (!(lo <= hi)) {
            return -1;
        }
        const double values[8] = {p0.X(), p0.Y(), p0.Z(), n.X(), n.Y(), n.Z(), lo, hi};
        std::copy(values, values + 8, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Sweep-profile check: when `s` is a single planar face, writes a point on its
// plane (3 doubles), the plane's unit normal (3) and its number of wires (1 =
// outer loop only, more = holes) to `out` (7 doubles) and returns 0; returns
// -1 for anything else (a solid, a non-planar face) or on any exception.
int swx_occt_sweep_profile(const SwxShape* s, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        BRepAdaptor_Surface surface(TopoDS::Face(s->shape));
        if (surface.GetType() != GeomAbs_Plane) {
            return -1;
        }
        const gp_Pln plane = surface.Plane();
        const gp_Pnt p0 = plane.Location();
        const gp_Dir n = plane.Axis().Direction();
        size_t wires = 0;
        for (TopExp_Explorer ex(s->shape, TopAbs_WIRE); ex.More(); ex.Next()) {
            ++wires;
        }
        const double values[7] = {p0.X(), p0.Y(), p0.Z(), n.X(), n.Y(), n.Z(),
                                  static_cast<double>(wires)};
        std::copy(values, values + 7, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Solid swept by the planar face `s` along an open path (OCCT reference
// documentation: BRepOffsetAPI_MakePipe(spine, profile)). `plane` is as for
// build_face; the `n` path edges use build_face's 8-double encoding (kind 0
// line, 1/2 arc counter/clockwise; circles are rejected), in path order, each
// starting exactly where the previous one ends. Returns -1 on any failure,
// including a result BRepCheck_Analyzer rejects.
int swx_occt_sweep(const SwxShape* s, const double* plane, size_t n, const double* edges,
                   SwxShape** out) noexcept {
    if (s == nullptr || plane == nullptr || edges == nullptr || out == nullptr || n == 0) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        const gp_Pnt origin(plane[0], plane[1], plane[2]);
        const gp_Dir x_dir(plane[3], plane[4], plane[5]);
        const gp_Dir normal(plane[6], plane[7], plane[8]);
        const gp_Ax3 axes(origin, normal, x_dir);
        const gp_Vec u_vec(axes.XDirection());
        const gp_Vec v_vec(axes.YDirection());
        auto to_3d = [&](double u, double v) { return origin.Translated(u_vec * u + v_vec * v); };

        // One vertex per junction, so neighboring edges share it.
        std::vector<TopoDS_Vertex> vertices;
        for (size_t i = 0; i < n; ++i) {
            vertices.push_back(BRepBuilderAPI_MakeVertex(to_3d(edges[8 * i + 1], edges[8 * i + 2])));
        }
        const double* last = edges + 8 * (n - 1);
        vertices.push_back(BRepBuilderAPI_MakeVertex(to_3d(last[3], last[4])));

        BRepBuilderAPI_MakeWire wire;
        for (size_t i = 0; i < n; ++i) {
            const double* e = edges + 8 * i;
            const int kind = static_cast<int>(e[0]);
            if (kind < 0 || kind > 2) {
                return -1;
            }
            const TopoDS_Vertex& from = vertices[i];
            const TopoDS_Vertex& to = vertices[i + 1];
            BRepBuilderAPI_MakeEdge edge = [&]() {
                if (kind == 0) {
                    return BRepBuilderAPI_MakeEdge(from, to);
                }
                const gp_Dir axis = kind == 1 ? normal : normal.Reversed();
                const gp_Circ circ(gp_Ax2(to_3d(e[5], e[6]), axis, x_dir), e[7]);
                return BRepBuilderAPI_MakeEdge(circ, from, to);
            }();
            if (!edge.IsDone()) {
                return -1;
            }
            wire.Add(edge.Edge());
            if (!wire.IsDone()) {
                return -1;
            }
        }

        BRepOffsetAPI_MakePipe maker(wire.Wire(), s->shape);
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Solid swept by the planar face `s` along a constant-pitch, right-handed
// helix. `p` holds 13 doubles: the axis origin (3), its unit direction d (3),
// the unit radial direction X from the axis towards the profile (3), the
// helix radius, its start height along d, the pitch and the number of turns.
// The caller validates them and has checked that the profile lies in the
// plane through the axis spanned by d and X.
//
// The helix is a straight line on the parameter plane of the cylinder
// P(u, v) = O + r (cos u X + sin u Y) + v d, Y = d x X (OCCT reference
// documentation: Geom_CylindricalSurface, Geom2d_Line,
// BRepBuilderAPI_MakeEdge(curve on surface), BRepLib::BuildCurves3d): from
// (0, h) along (2 pi, pitch), for `turns` turns. It is swept with
// BRepOffsetAPI_MakePipeShell in fixed-binormal mode (SetMode(gp_Dir), the
// binormal = d), so the profile keeps its angle to the axis and moves by
// rotation about the axis plus translation along it. The profile's outer
// wire is used where it is (no contact, no correction), then MakeSolid.
// Returns -1 on any failure, including a result that BRepCheck_Analyzer
// rejects or that is not exactly one solid.
int swx_occt_helical_sweep(const SwxShape* s, const double* p, SwxShape** out) noexcept {
    if (s == nullptr || p == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        constexpr double kTwoPi = 2.0 * 3.14159265358979323846;
        const gp_Pnt origin(p[0], p[1], p[2]);
        const gp_Dir d(p[3], p[4], p[5]);
        const gp_Dir x(p[6], p[7], p[8]);
        const double radius = p[9];
        const double height = p[10];
        const double pitch = p[11];
        const double turns = p[12];
        if (!(radius > 0.0) || !(pitch > 0.0) || !(turns > 0.0)) {
            return -1;
        }

        Handle(Geom_CylindricalSurface) cylinder =
            new Geom_CylindricalSurface(gp_Ax3(origin, d, x), radius);
        const gp_Lin2d line(gp_Pnt2d(0.0, height), gp_Dir2d(kTwoPi, pitch));
        Handle(Geom2d_Line) line2d = new Geom2d_Line(line);
        // The line's parameter is arc length in (u, v): one turn is
        // sqrt((2 pi)^2 + pitch^2) long.
        const double length = turns * std::hypot(kTwoPi, pitch);
        BRepBuilderAPI_MakeEdge edge(line2d, cylinder, 0.0, length);
        if (!edge.IsDone()) {
            return -1;
        }
        TopoDS_Edge helix = edge.Edge();
        if (!BRepLib::BuildCurves3d(helix, 1.0e-7, GeomAbs_C1, 14, 1000)) {
            return -1;
        }
        BRepBuilderAPI_MakeWire spine(helix);
        if (!spine.IsDone()) {
            return -1;
        }

        BRepOffsetAPI_MakePipeShell pipe(spine.Wire());
        pipe.SetMode(d);
        pipe.Add(BRepTools::OuterWire(TopoDS::Face(s->shape)), false, false);
        pipe.Build();
        if (!pipe.IsDone() || !pipe.MakeSolid()) {
            return -1;
        }
        const TopoDS_Shape result = pipe.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        int solids = 0;
        for (TopExp_Explorer ex(result, TopAbs_SOLID); ex.More(); ex.Next()) {
            ++solids;
        }
        if (solids != 1) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Rounds (op 0, BRepFilletAPI_MakeFillet, constant radius) or bevels (op 1,
// BRepFilletAPI_MakeChamfer, equal distance on both faces) the `n` edges of
// `s` given by 0-based TopExp::MapShapes indices in `edges`, by `value`.
// Fails if an index is out of range, if OCCT can't build the result, or if
// the result is not a valid shape. `s` itself is never modified.
int swx_occt_fillet_chamfer(int op, const SwxShape* s, const size_t* edges, size_t n,
                            double value, SwxShape** out) noexcept {
    if (s == nullptr || edges == nullptr || out == nullptr || n == 0 || !(value > 0.0) ||
        (op != 0 && op != 1)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, TopAbs_EDGE, map);
        auto edge_at = [&](size_t i, TopoDS_Edge* e) {
            if (edges[i] >= static_cast<size_t>(map.Extent())) {
                return false;
            }
            *e = TopoDS::Edge(map.FindKey(static_cast<int>(edges[i]) + 1));
            return true;
        };
        TopoDS_Shape result;
        if (op == 0) {
            BRepFilletAPI_MakeFillet maker(s->shape);
            for (size_t i = 0; i < n; ++i) {
                TopoDS_Edge e;
                if (!edge_at(i, &e)) {
                    return -1;
                }
                maker.Add(value, e);
            }
            maker.Build();
            if (!maker.IsDone()) {
                return -1;
            }
            result = maker.Shape();
        } else {
            BRepFilletAPI_MakeChamfer maker(s->shape);
            for (size_t i = 0; i < n; ++i) {
                TopoDS_Edge e;
                if (!edge_at(i, &e)) {
                    return -1;
                }
                maker.Add(value, e);
            }
            maker.Build();
            if (!maker.IsDone()) {
                return -1;
            }
            result = maker.Shape();
        }
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Rounds edge `edge` of `s` (0-based TopExp::MapShapes edge index) with a
// variable-radius fillet (OCCT reference documentation,
// BRepFilletAPI_MakeFillet::Add(E) and SetRadius(R1, R2, IC, IinC)): the
// radius evolves linearly from R1 at the contour's FirstVertex to R2 at its
// LastVertex. `start` (a 0-based vertex index) is matched against those two
// vertices, so `r_start` lands on it whatever the edge's orientation. Fails
// if an index is out of range, if `start` is not an end of the contour, if
// the contour has more than this one edge (a tangent chain), if OCCT can't
// build the result, or if the result is not a valid shape. `s` is never
// modified.
int swx_occt_fillet_variable(const SwxShape* s, size_t edge, size_t start, double r_start,
                             double r_end, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr || !(r_start > 0.0) || !(r_end > 0.0)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape edge_map;
        TopTools_IndexedMapOfShape vertex_map;
        TopExp::MapShapes(s->shape, TopAbs_EDGE, edge_map);
        TopExp::MapShapes(s->shape, TopAbs_VERTEX, vertex_map);
        if (edge >= static_cast<size_t>(edge_map.Extent()) ||
            start >= static_cast<size_t>(vertex_map.Extent())) {
            return -1;
        }
        const TopoDS_Edge e = TopoDS::Edge(edge_map.FindKey(static_cast<int>(edge) + 1));
        const TopoDS_Shape v = vertex_map.FindKey(static_cast<int>(start) + 1);
        BRepFilletAPI_MakeFillet maker(s->shape);
        maker.Add(e);
        const int ic = maker.Contour(e);
        if (ic == 0 || maker.NbEdges(ic) != 1) {
            return -1;
        }
        if (maker.FirstVertex(ic).IsSame(v)) {
            maker.SetRadius(r_start, r_end, ic, 1);
        } else if (maker.LastVertex(ic).IsSame(v)) {
            maker.SetRadius(r_end, r_start, ic, 1);
        } else {
            return -1;
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// The thick solid of `s` with the `n` faces given by 0-based
// TopExp::MapShapes indices in `faces` removed and the remaining faces offset
// by `offset` (negative: inward), joined by `join` (OCCT reference
// documentation, BRepOffsetAPI_MakeThickSolid::MakeThickSolidByJoin), written
// to `result`. Returns false if an index is out of range, if OCCT can't build
// the result, or if the result is not a valid shape. Throws on OCCT failures;
// the extern "C" callers catch.
static bool thick_solid_shape(const SwxShape* s, const size_t* faces, size_t n, double offset,
                              GeomAbs_JoinType join, TopoDS_Shape& result) {
    TopTools_IndexedMapOfShape map;
    TopExp::MapShapes(s->shape, TopAbs_FACE, map);
    TopTools_ListOfShape closing;
    for (size_t i = 0; i < n; ++i) {
        if (faces[i] >= static_cast<size_t>(map.Extent())) {
            return false;
        }
        closing.Append(map.FindKey(static_cast<int>(faces[i]) + 1));
    }
    constexpr double kTolerance = 1.0e-6;
    BRepOffsetAPI_MakeThickSolid maker;
    maker.MakeThickSolidByJoin(s->shape, closing, offset, kTolerance, BRepOffset_Skin,
                               Standard_False, Standard_False, join);
    maker.Build();
    if (!maker.IsDone()) {
        return false;
    }
    result = maker.Shape();
    return !result.IsNull() && BRepCheck_Analyzer(result).IsValid();
}

// thick_solid_shape, emitted to `out`; -1 on the same failures.
static int thick_solid(const SwxShape* s, const size_t* faces, size_t n, double offset,
                       GeomAbs_JoinType join, SwxShape** out) {
    TopoDS_Shape result;
    if (!thick_solid_shape(s, faces, n, offset, join, result)) {
        return -1;
    }
    return emit(result, out);
}

// Hollows `s` into a thick solid (OCCT reference documentation,
// BRepOffsetAPI_MakeThickSolid::MakeThickSolidByJoin): the `n` faces given by
// 0-based TopExp::MapShapes indices in `faces` are removed, and the remaining
// faces are offset by -`thickness` (inward, so the outer size is kept), with
// arc joins (GeomAbs_Arc) between the offset faces. Fails if an index is out
// of range, if OCCT can't build the result, or if the result is not a valid
// shape. `s` itself is never modified.
int swx_occt_shell(const SwxShape* s, const size_t* faces, size_t n, double thickness,
                   SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0 || !(thickness > 0.0)) {
        return -1;
    }
    try {
        return thick_solid(s, faces, n, -thickness, GeomAbs_Arc, out);
    } catch (...) {
        return -1;
    }
}

// Like swx_occt_shell, but the remaining faces are offset by +`thickness`
// (outward), so the original faces become the inner faces of the wall, with
// sharp joins (GeomAbs_Intersection: adjacent offset faces are extended to
// their intersection) between the offset faces. Same OCCT call
// (BRepOffsetAPI_MakeThickSolid::MakeThickSolidByJoin), same failures. `s`
// itself is never modified.
int swx_occt_shell_outward(const SwxShape* s, const size_t* faces, size_t n, double thickness,
                           SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0 || !(thickness > 0.0)) {
        return -1;
    }
    try {
        return thick_solid(s, faces, n, thickness, GeomAbs_Intersection, out);
    } catch (...) {
        return -1;
    }
}

// Like swx_occt_shell, but the wall is centered on the original faces: the
// union (BRepAlgoAPI_Fuse) of the inward shell (arc joins) and the outward
// shell (sharp joins), each `thickness` / 2 thick, which meet along the
// original faces. Coplanar and co-cylindrical pieces left by the union (e.g.
// the two halves of the open rim) are merged with
// ShapeUpgrade_UnifySameDomain (OCCT reference documentation). Same failures
// as swx_occt_shell, plus a failed union or an invalid merged result. `s`
// itself is never modified.
int swx_occt_shell_both(const SwxShape* s, const size_t* faces, size_t n, double thickness,
                        SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0 || !(thickness > 0.0)) {
        return -1;
    }
    try {
        const double half = thickness / 2.0;
        TopoDS_Shape inner;
        TopoDS_Shape outer;
        if (!thick_solid_shape(s, faces, n, -half, GeomAbs_Arc, inner) ||
            !thick_solid_shape(s, faces, n, half, GeomAbs_Intersection, outer)) {
            return -1;
        }
        BRepAlgoAPI_Fuse fuse(inner, outer);
        if (!fuse.IsDone() || fuse.HasErrors()) {
            return -1;
        }
        ShapeUpgrade_UnifySameDomain unify(fuse.Shape(), Standard_True, Standard_True,
                                           Standard_True);
        unify.Build();
        const TopoDS_Shape result = unify.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Cuts `b` from `a` (BRepAlgoAPI_Cut), joins `c` to the rest
// (BRepAlgoAPI_Fuse), then merges faces and edges that lie on the same
// surface or curve with ShapeUpgrade_UnifySameDomain (OCCT reference
// documentation), e.g. two coplanar end faces left by the join. Fails if OCCT
// can't build the cut or the join, or the result is not a valid shape. `a`,
// `b` and `c` are never modified.
int swx_occt_cut_fuse_unify(const SwxShape* a, const SwxShape* b, const SwxShape* c,
                            SwxShape** out) noexcept {
    if (a == nullptr || b == nullptr || c == nullptr || out == nullptr) {
        return -1;
    }
    try {
        BRepAlgoAPI_Cut cut(a->shape, b->shape);
        if (!cut.IsDone() || cut.HasErrors()) {
            return -1;
        }
        BRepAlgoAPI_Fuse fuse(cut.Shape(), c->shape);
        if (!fuse.IsDone() || fuse.HasErrors()) {
            return -1;
        }
        ShapeUpgrade_UnifySameDomain unify(fuse.Shape(), Standard_True, Standard_True,
                                           Standard_True);
        unify.Build();
        const TopoDS_Shape result = unify.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Like swx_occt_shell, but the `n_faces` faces at the 0-based
// TopExp::MapShapes indices in `faces` are offset inward by their own
// `thicknesses[i]` instead of `thickness` (OCCT reference documentation,
// BRepOffset_MakeOffset: Initialize, AddFace for each removed face,
// SetOffsetOnFace for each face with its own offset, then MakeThickSolid),
// with arc joins as in swx_occt_shell. Fails if an index is out of range, a
// thickness is not > 0, OCCT can't build the result, or the result is not a
// valid shape. `s` itself is never modified.
int swx_occt_shell_varying(const SwxShape* s, const size_t* open, size_t n_open,
                           double thickness, const size_t* faces, const double* thicknesses,
                           size_t n_faces, SwxShape** out) noexcept {
    if (s == nullptr || open == nullptr || out == nullptr || n_open == 0 ||
        !(thickness > 0.0) || (n_faces > 0 && (faces == nullptr || thicknesses == nullptr))) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, TopAbs_FACE, map);
        const size_t count = static_cast<size_t>(map.Extent());
        constexpr double kTolerance = 1.0e-6;
        BRepOffset_MakeOffset maker;
        maker.Initialize(s->shape, -thickness, kTolerance, BRepOffset_Skin, Standard_False,
                         Standard_False, GeomAbs_Arc);
        for (size_t i = 0; i < n_open; ++i) {
            if (open[i] >= count) {
                return -1;
            }
            maker.AddFace(TopoDS::Face(map.FindKey(static_cast<int>(open[i]) + 1)));
        }
        for (size_t i = 0; i < n_faces; ++i) {
            if (faces[i] >= count || !(thicknesses[i] > 0.0)) {
                return -1;
            }
            maker.SetOffsetOnFace(TopoDS::Face(map.FindKey(static_cast<int>(faces[i]) + 1)),
                                  -thicknesses[i]);
        }
        maker.MakeThickSolid();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Volume of `shape` (BRepGProp::VolumeProperties). Throws on OCCT failures;
// the extern "C" callers catch.
static double shape_volume(const TopoDS_Shape& shape) {
    GProp_GProps props;
    BRepGProp::VolumeProperties(shape, props);
    return props.Mass();
}

// Hollows `s` with no face removed, leaving a closed inner cavity: the solid
// is offset inward by `thickness` (OCCT reference documentation,
// BRepOffsetAPI_MakeOffsetShape::PerformByJoin, arc joins as in
// swx_occt_shell), and that offset solid is cut from `s` (BRepAlgoAPI_Cut),
// which leaves one solid bounded by the original outer shell and the offset
// faces as an inner shell. Fails if `thickness` is not > 0, if OCCT can't
// build the offset or the cut, if the offset has no solid or no volume, if
// the cut didn't remove exactly the offset's volume (the cavity must lie
// inside `s`; a too-thick wall makes the offset collapse or turn inside out),
// or if the result is not a valid shape. `s` itself is never modified.
int swx_occt_shell_closed(const SwxShape* s, double thickness, SwxShape** out) noexcept {
    if (s == nullptr || out == nullptr || !(thickness > 0.0)) {
        return -1;
    }
    try {
        constexpr double kTolerance = 1.0e-6;
        BRepOffsetAPI_MakeOffsetShape offset;
        offset.PerformByJoin(s->shape, -thickness, kTolerance, BRepOffset_Skin, Standard_False,
                             Standard_False, GeomAbs_Arc);
        if (!offset.IsDone()) {
            return -1;
        }
        const TopoDS_Shape inner = offset.Shape();
        if (inner.IsNull() || !BRepCheck_Analyzer(inner).IsValid()) {
            return -1;
        }
        TopTools_IndexedMapOfShape solids;
        TopExp::MapShapes(inner, TopAbs_SOLID, solids);
        const double outer_volume = shape_volume(s->shape);
        const double cavity = shape_volume(inner);
        if (solids.Extent() == 0 || !(cavity > 0.0) || !(cavity < outer_volume)) {
            return -1;
        }
        BRepAlgoAPI_Cut cut(s->shape, inner);
        if (!cut.IsDone() || cut.HasErrors()) {
            return -1;
        }
        const TopoDS_Shape result = cut.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        const double expected = outer_volume - cavity;
        if (std::abs(shape_volume(result) - expected) > 1.0e-6 * outer_volume) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Tilts the `n` faces of `s` given by 0-based TopExp::MapShapes indices in
// `faces` by `angle` radians (OCCT reference documentation,
// BRepOffsetAPI_DraftAngle::Add(F, Direction, Angle, NeutralPlane)): each
// face turns about its intersection with the neutral plane through
// (ox, oy, oz) normal to the pull direction (dx, dy, dz). A positive angle
// makes the solid smaller moving along the pull direction (checked by the
// box tests in occt.rs), which is the convention Kernel::draft documents. Fails
// if an index is out of range, if the direction is zero, if OCCT can't build
// the result (e.g. a face parallel to the neutral plane), or if the result is
// not a valid shape. `s` is never modified.
int swx_occt_draft(const SwxShape* s, const size_t* faces, size_t n, double ox, double oy,
                   double oz, double dx, double dy, double dz, double angle,
                   SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0) {
        return -1;
    }
    try {
        const gp_Vec v(dx, dy, dz);
        if (!(v.Magnitude() > 0.0)) {
            return -1;
        }
        const gp_Dir pull(v);
        const gp_Pln neutral(gp_Pnt(ox, oy, oz), pull);
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, TopAbs_FACE, map);
        BRepOffsetAPI_DraftAngle maker(s->shape);
        for (size_t i = 0; i < n; ++i) {
            if (faces[i] >= static_cast<size_t>(map.Extent())) {
                return -1;
            }
            const TopoDS_Face f = TopoDS::Face(map.FindKey(static_cast<int>(faces[i]) + 1));
            maker.Add(f, pull, angle, neutral);
            if (!maker.AddDone()) {
                return -1;
            }
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Drafts the `n` faces of `s` given by 0-based TopExp::MapShapes indices in
// `faces` about the parting plane through (ox, oy, oz) normal to
// (nx, ny, nz) (Kernel::draft_parting). Each chosen face that the plane
// crosses is first divided along its section with the plane: the section
// edges (BRepAlgoAPI_Section) are the tools of a General Fuse splitter whose
// argument is `s` (OCCT "Boolean Operations" user guide, Splitter
// algorithm), so only the chosen faces get new edges. Then every piece of a
// chosen face (the splitter's Modified history, or the face itself when it
// isn't crossed) is drafted by `angle` with the parting plane as its neutral
// plane and the pull pointing away from the plane on the piece's side,
// judged by the piece's center of mass (BRepOffsetAPI_DraftAngle::Add, OCCT
// reference documentation). Pieces on the side the normal points to take
// `angle_front`, the others `angle_back`. Fails if an index is out of range,
// if the normal is zero, if OCCT can't build the result, or if the result is
// not a valid shape. `s` is never modified. Throws on OCCT failures; the
// extern "C" callers catch.
static int draft_parting_sides(const SwxShape* s, const size_t* faces, size_t n, double ox,
                               double oy, double oz, double nx, double ny, double nz,
                               double angle_front, double angle_back, SwxShape** out) {
    {
        const gp_Vec v(nx, ny, nz);
        if (!(v.Magnitude() > 0.0)) {
            return -1;
        }
        const gp_Dir normal(v);
        const gp_Pln plane(gp_Pnt(ox, oy, oz), normal);
        const gp_XYZ o(ox, oy, oz);
        const auto side = [&](const gp_Pnt& p) { return (p.XYZ() - o).Dot(normal.XYZ()); };
        const double tol = 1e-7;

        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, TopAbs_FACE, map);
        TopTools_IndexedMapOfShape chosen;
        for (size_t i = 0; i < n; ++i) {
            if (faces[i] >= static_cast<size_t>(map.Extent())) {
                return -1;
            }
            chosen.Add(map.FindKey(static_cast<int>(faces[i]) + 1));
        }

        // Section edges of the chosen faces the plane crosses.
        TopTools_ListOfShape tools;
        for (int i = 1; i <= chosen.Extent(); ++i) {
            const TopoDS_Shape& f = chosen.FindKey(i);
            Bnd_Box box;
            BRepBndLib::Add(f, box);
            double x0, y0, z0, x1, y1, z1;
            box.Get(x0, y0, z0, x1, y1, z1);
            double lo = std::numeric_limits<double>::infinity();
            double hi = -lo;
            for (int c = 0; c < 8; ++c) {
                const double d = side(gp_Pnt((c & 1) ? x1 : x0, (c & 2) ? y1 : y0,
                                             (c & 4) ? z1 : z0));
                lo = std::min(lo, d);
                hi = std::max(hi, d);
            }
            if (!(lo < -tol && hi > tol)) {
                continue;
            }
            BRepAlgoAPI_Section section(f, plane, Standard_False);
            section.Build();
            if (!section.IsDone()) {
                return -1;
            }
            for (TopExp_Explorer ex(section.Shape(), TopAbs_EDGE); ex.More(); ex.Next()) {
                tools.Append(ex.Current());
            }
        }

        TopoDS_Shape work = s->shape;
        std::unique_ptr<BRepAlgoAPI_Splitter> splitter;
        if (!tools.IsEmpty()) {
            TopTools_ListOfShape args;
            args.Append(s->shape);
            splitter = std::make_unique<BRepAlgoAPI_Splitter>();
            splitter->SetArguments(args);
            splitter->SetTools(tools);
            splitter->Build();
            if (!splitter->IsDone() || splitter->HasErrors()) {
                return -1;
            }
            work.Nullify();
            for (TopExp_Explorer sx(splitter->Shape(), TopAbs_SOLID); sx.More(); sx.Next()) {
                if (!work.IsNull()) {
                    return -1;  // one solid in, one solid out
                }
                work = sx.Current();
            }
            if (work.IsNull()) {
                return -1;
            }
        }

        BRepOffsetAPI_DraftAngle maker(work);
        for (int i = 1; i <= chosen.Extent(); ++i) {
            const TopoDS_Shape& f = chosen.FindKey(i);
            TopTools_ListOfShape pieces;
            if (splitter && !splitter->Modified(f).IsEmpty()) {
                pieces = splitter->Modified(f);
            } else {
                pieces.Append(f);
            }
            for (TopTools_ListIteratorOfListOfShape it(pieces); it.More(); it.Next()) {
                if (it.Value().ShapeType() != TopAbs_FACE) {
                    continue;
                }
                GProp_GProps props;
                BRepGProp::SurfaceProperties(it.Value(), props);
                const bool front = side(props.CentreOfMass()) >= 0.0;
                const gp_Dir pull = front ? normal : normal.Reversed();
                maker.Add(TopoDS::Face(it.Value()), pull, front ? angle_front : angle_back,
                          plane);
                if (!maker.AddDone()) {
                    return -1;
                }
            }
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    }
}

// draft_parting_sides with the same `angle` on both sides
// (Kernel::draft_parting).
int swx_occt_draft_parting(const SwxShape* s, const size_t* faces, size_t n, double ox,
                           double oy, double oz, double nx, double ny, double nz, double angle,
                           SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0) {
        return -1;
    }
    try {
        return draft_parting_sides(s, faces, n, ox, oy, oz, nx, ny, nz, angle, angle, out);
    } catch (...) {
        return -1;
    }
}

// draft_parting_sides with `angle_front` on the side (nx, ny, nz) points to
// and `angle_back` on the other (Kernel::draft_parting_asymmetric).
int swx_occt_draft_parting_asymmetric(const SwxShape* s, const size_t* faces, size_t n,
                                      double ox, double oy, double oz, double nx, double ny,
                                      double nz, double angle_front, double angle_back,
                                      SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || out == nullptr || n == 0) {
        return -1;
    }
    try {
        return draft_parting_sides(s, faces, n, ox, oy, oz, nx, ny, nz, angle_front, angle_back,
                                   out);
    } catch (...) {
        return -1;
    }
}

// Like swx_occt_draft, but face i gets its own neutral plane: the plane
// through (origins[3i], origins[3i+1], origins[3i+2]) normal to the pull
// direction (dx, dy, dz) (OCCT reference documentation,
// BRepOffsetAPI_DraftAngle::Add(F, Direction, Angle, NeutralPlane), called
// once per face). With the origin on a straight edge of the face that is
// perpendicular to the pull direction, that edge is the face's line on its
// neutral plane, so the face turns about it (Kernel::draft_fixed_edges).
// Fails if an index is out of range, if the direction is zero, if OCCT can't
// build the result, or if the result is not a valid shape. `s` is never
// modified.
int swx_occt_draft_planes(const SwxShape* s, const size_t* faces, const double* origins,
                          size_t n, double dx, double dy, double dz, double angle,
                          SwxShape** out) noexcept {
    if (s == nullptr || faces == nullptr || origins == nullptr || out == nullptr || n == 0) {
        return -1;
    }
    try {
        const gp_Vec v(dx, dy, dz);
        if (!(v.Magnitude() > 0.0)) {
            return -1;
        }
        const gp_Dir pull(v);
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, TopAbs_FACE, map);
        BRepOffsetAPI_DraftAngle maker(s->shape);
        for (size_t i = 0; i < n; ++i) {
            if (faces[i] >= static_cast<size_t>(map.Extent())) {
                return -1;
            }
            const TopoDS_Face f = TopoDS::Face(map.FindKey(static_cast<int>(faces[i]) + 1));
            const gp_Pln neutral(gp_Pnt(origins[3 * i], origins[3 * i + 1], origins[3 * i + 2]),
                                 pull);
            maker.Add(f, pull, angle, neutral);
            if (!maker.AddDone()) {
                return -1;
            }
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Loft-section check: when `s` is a single planar face, writes its number of
// wires (1 = outer loop only, more = holes) to `out` and returns 0; returns
// -1 for anything else (a solid, a non-planar face) or on any exception.
int swx_occt_planar_face_wires(const SwxShape* s, size_t* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        if (s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
            return -1;
        }
        BRepAdaptor_Surface surface(TopoDS::Face(s->shape));
        if (surface.GetType() != GeomAbs_Plane) {
            return -1;
        }
        size_t wires = 0;
        for (TopExp_Explorer ex(s->shape, TopAbs_WIRE); ex.More(); ex.Next()) {
            ++wires;
        }
        *out = wires;
        return 0;
    } catch (...) {
        return -1;
    }
}

// Closed solid through the outer wires of the `n` planar faces in `sections`,
// in order (OCCT reference documentation: BRepOffsetAPI_ThruSections, with
// isSolid = true, CheckCompatibility(true) and one AddWire per section using
// BRepTools::OuterWire). `ruled` != 0 joins neighbors with ruled surfaces.
// Returns -1 on any failure, including a result BRepCheck_Analyzer rejects.
int swx_occt_loft(const SwxShape* const* sections, size_t n, int ruled,
                  SwxShape** out) noexcept {
    if (sections == nullptr || out == nullptr || n < 2) {
        return -1;
    }
    try {
        BRepOffsetAPI_ThruSections maker(Standard_True, ruled != 0 ? Standard_True : Standard_False);
        maker.CheckCompatibility(Standard_True);
        for (size_t i = 0; i < n; ++i) {
            const SwxShape* s = sections[i];
            if (s == nullptr || s->shape.IsNull() || s->shape.ShapeType() != TopAbs_FACE) {
                return -1;
            }
            const TopoDS_Wire wire = BRepTools::OuterWire(TopoDS::Face(s->shape));
            if (wire.IsNull()) {
                return -1;
            }
            maker.AddWire(wire);
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Bevels the `n` edges of `s` given by 0-based TopExp::MapShapes indices in
// `edges`, each with its reference face `faces[i]` (a face index), using
// BRepFilletAPI_MakeChamfer. Mode 0: two distances, `v1` on the reference
// face and `v2` on the other (Add(Dis1, Dis2, E, F); OCCT measures Dis1 on
// F). Mode 1: distance `v1` on the reference face and angle `v2` radians
// between the chamfer face and the reference face (AddDA). Fails if an index
// is out of range, if a face does not bound its edge, if OCCT can't build the
// result, or if the result is not a valid shape. `s` is never modified.
int swx_occt_chamfer_asymmetric(int mode, const SwxShape* s, const size_t* edges,
                                const size_t* faces, size_t n, double v1, double v2,
                                SwxShape** out) noexcept {
    if (s == nullptr || edges == nullptr || faces == nullptr || out == nullptr || n == 0 ||
        !(v1 > 0.0) || !(v2 > 0.0) || (mode != 0 && mode != 1)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape edge_map;
        TopTools_IndexedMapOfShape face_map;
        TopExp::MapShapes(s->shape, TopAbs_EDGE, edge_map);
        TopExp::MapShapes(s->shape, TopAbs_FACE, face_map);
        TopTools_IndexedDataMapOfShapeListOfShape edge_faces;
        TopExp::MapShapesAndAncestors(s->shape, TopAbs_EDGE, TopAbs_FACE, edge_faces);
        BRepFilletAPI_MakeChamfer maker(s->shape);
        for (size_t i = 0; i < n; ++i) {
            if (edges[i] >= static_cast<size_t>(edge_map.Extent()) ||
                faces[i] >= static_cast<size_t>(face_map.Extent())) {
                return -1;
            }
            const TopoDS_Edge e = TopoDS::Edge(edge_map.FindKey(static_cast<int>(edges[i]) + 1));
            const TopoDS_Face f = TopoDS::Face(face_map.FindKey(static_cast<int>(faces[i]) + 1));
            bool bounds = false;
            for (TopTools_ListIteratorOfListOfShape it(edge_faces.FindFromKey(e)); it.More();
                 it.Next()) {
                if (it.Value().IsSame(f)) {
                    bounds = true;
                }
            }
            if (!bounds) {
                return -1;
            }
            if (mode == 0) {
                maker.Add(v1, v2, e, f);
            } else {
                maker.AddDA(v1, v2, e, f);
            }
        }
        maker.Build();
        if (!maker.IsDone()) {
            return -1;
        }
        const TopoDS_Shape result = maker.Shape();
        if (result.IsNull() || !BRepCheck_Analyzer(result).IsValid()) {
            return -1;
        }
        return emit(result, out);
    } catch (...) {
        return -1;
    }
}

// Volume by OCCT mass-properties integration.
int swx_occt_volume(const SwxShape* s, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        GProp_GProps props;
        BRepGProp::VolumeProperties(s->shape, props);
        *out = props.Mass();
        return 0;
    } catch (...) {
        return -1;
    }
}

// Volume properties at unit density (OCCT reference documentation, GProp
// package: BRepGProp::VolumeProperties, GProp_GProps::Mass, CentreOfMass and
// MatrixOfInertia). MatrixOfInertia is about the center of mass, in axes
// parallel to the global ones. Writes the volume, the center (3) and the
// tensor (9, row-major) to out[0..13]. Returns 0 on success, -1 on a null
// input or any exception.
int swx_occt_mass_properties(const SwxShape* s, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        GProp_GProps props;
        BRepGProp::VolumeProperties(s->shape, props);
        const gp_Pnt c = props.CentreOfMass();
        const gp_Mat m = props.MatrixOfInertia();
        out[0] = props.Mass();
        out[1] = c.X();
        out[2] = c.Y();
        out[3] = c.Z();
        for (int i = 0; i < 3; ++i) {
            for (int j = 0; j < 3; ++j) {
                out[4 + 3 * i + j] = m.Value(i + 1, j + 1);
            }
        }
        return 0;
    } catch (...) {
        return -1;
    }
}

// Shape validity (OCCT reference documentation: BRepCheck_Analyzer::IsValid).
// Returns 1 when valid, 0 when invalid, -1 on a null input or any exception.
int swx_occt_is_valid(const SwxShape* s) noexcept {
    if (s == nullptr) {
        return -1;
    }
    try {
        return BRepCheck_Analyzer(s->shape).IsValid() ? 1 : 0;
    } catch (...) {
        return -1;
    }
}

// Total face area by OCCT mass-properties integration.
int swx_occt_surface_area(const SwxShape* s, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        GProp_GProps props;
        BRepGProp::SurfaceProperties(s->shape, props);
        *out = props.Mass();
        return 0;
    } catch (...) {
        return -1;
    }
}

// Tight axis-aligned bounding box (no tolerance gap, exact geometry rather
// than triangulation). Writes xmin, ymin, zmin, xmax, ymax, zmax to out[0..6].
int swx_occt_bounding_box(const SwxShape* s, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        Bnd_Box box;
        BRepBndLib::AddOptimal(s->shape, box, Standard_False, Standard_False);
        if (box.IsVoid()) {
            return -1;
        }
        box.Get(out[0], out[1], out[2], out[3], out[4], out[5]);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Tight bounding box, as swx_occt_bounding_box, of sub-shape `index` (0-based,
// TopExp::MapShapes order) of kind code `kind` (0 face, 1 edge, 2 vertex).
int swx_occt_sub_shape_bounding_box(const SwxShape* s, int kind, size_t index,
                                    double* out) noexcept {
    TopAbs_ShapeEnum type;
    if (s == nullptr || out == nullptr || !topo_kind(kind, &type)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, type, map);
        if (index >= static_cast<size_t>(map.Extent())) {
            return -1;
        }
        Bnd_Box box;
        BRepBndLib::AddOptimal(map.FindKey(static_cast<int>(index) + 1), box, Standard_False,
                               Standard_False);
        if (box.IsVoid()) {
            return -1;
        }
        box.Get(out[0], out[1], out[2], out[3], out[4], out[5]);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Area of face `index` (kind code 0) or length of edge `index` (kind code 1),
// 0-based in TopExp::MapShapes order, by OCCT mass-properties integration
// (BRepGProp::SurfaceProperties / LinearProperties). Other kinds fail.
int swx_occt_sub_shape_measure(const SwxShape* s, int kind, size_t index,
                               double* out) noexcept {
    TopAbs_ShapeEnum type;
    if (s == nullptr || out == nullptr || (kind != 0 && kind != 1) || !topo_kind(kind, &type)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, type, map);
        if (index >= static_cast<size_t>(map.Extent())) {
            return -1;
        }
        const TopoDS_Shape& sub = map.FindKey(static_cast<int>(index) + 1);
        GProp_GProps props;
        if (kind == 0) {
            BRepGProp::SurfaceProperties(sub, props);
        } else {
            BRepGProp::LinearProperties(sub, props);
        }
        *out = props.Mass();
        return 0;
    } catch (...) {
        return -1;
    }
}

namespace {

// `s` itself when `kind` is -1, else its sub-shape `index` (0-based,
// TopExp::MapShapes order) of kind code `kind`. False when out of range.
bool pick_shape(const SwxShape* s, int kind, size_t index, TopoDS_Shape* out) {
    if (kind == -1) {
        *out = s->shape;
        return true;
    }
    TopAbs_ShapeEnum type;
    if (!topo_kind(kind, &type)) {
        return false;
    }
    TopTools_IndexedMapOfShape map;
    TopExp::MapShapes(s->shape, type, map);
    if (index >= static_cast<size_t>(map.Extent())) {
        return false;
    }
    *out = map.FindKey(static_cast<int>(index) + 1);
    return true;
}

}  // namespace

// Minimum distance between `a` (or its sub-shape `a_index` of kind code
// `a_kind`; -1 means the whole shape) and `b` (likewise), with
// BRepExtrema_DistShapeShape (OCCT reference documentation, BRepExtrema
// package). Writes [value, a.x, a.y, a.z, b.x, b.y, b.z] from the first
// solution. Touching or intersecting inputs give 0.
int swx_occt_min_distance(const SwxShape* a, int a_kind, size_t a_index, const SwxShape* b,
                          int b_kind, size_t b_index, double* out) noexcept {
    if (a == nullptr || b == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopoDS_Shape sa;
        TopoDS_Shape sb;
        if (!pick_shape(a, a_kind, a_index, &sa) || !pick_shape(b, b_kind, b_index, &sb)) {
            return -1;
        }
        BRepExtrema_DistShapeShape dist(sa, sb);
        if (!dist.IsDone() || dist.NbSolution() < 1) {
            return -1;
        }
        const gp_Pnt pa = dist.PointOnShape1(1);
        const gp_Pnt pb = dist.PointOnShape2(1);
        out[0] = dist.Value();
        out[1] = pa.X();
        out[2] = pa.Y();
        out[3] = pa.Z();
        out[4] = pb.X();
        out[5] = pb.Y();
        out[6] = pb.Z();
        return 0;
    } catch (...) {
        return -1;
    }
}

// Triangulates every face with BRepMesh_IncrementalMesh at the given linear
// deflection (absolute, model units) and an angular deflection of 0.5 rad.
// Existing triangulations are cleared first so the result always reflects
// `deflection`. Nodes are not shared between faces. Normals come from the
// exact surface at each node's UV parameters, falling back to the
// triangle-averaged normal where the surface normal is undefined (e.g. at a
// sphere pole). Reversed faces get flipped winding and normals so that every
// triangle is counter-clockwise seen from outside.
int swx_occt_tessellate(const SwxShape* s, double deflection, SwxMesh** out) noexcept {
    if (s == nullptr || out == nullptr || !(deflection > 0.0)) {
        return -1;
    }
    try {
        BRepTools::Clean(s->shape);
        BRepMesh_IncrementalMesh mesher(s->shape, deflection, Standard_False, 0.5, Standard_False);
        if (!mesher.IsDone()) {
            return -1;
        }
        SwxMesh mesh;
        for (TopExp_Explorer ex(s->shape, TopAbs_FACE); ex.More(); ex.Next()) {
            const TopoDS_Face& face = TopoDS::Face(ex.Current());
            TopLoc_Location loc;
            Handle(Poly_Triangulation) tri = BRep_Tool::Triangulation(face, loc);
            if (tri.IsNull()) {
                return -1;
            }
            const bool reversed = face.Orientation() == TopAbs_REVERSED;
            const gp_Trsf trsf = loc.Transformation();
            tri->ComputeNormals();
            BRepAdaptor_Surface surface(face, Standard_False);
            BRepLProp_SLProps props(surface, 1, 1e-9);

            const size_t base = mesh.positions.size() / 3;
            if (base + tri->NbNodes() > std::numeric_limits<uint32_t>::max()) {
                return -1;
            }
            for (Standard_Integer i = 1; i <= tri->NbNodes(); ++i) {
                const gp_Pnt p = tri->Node(i).Transformed(trsf);
                gp_Dir n = tri->Normal(i).Transformed(trsf);
                if (tri->HasUVNodes()) {
                    const gp_Pnt2d uv = tri->UVNode(i);
                    props.SetParameters(uv.X(), uv.Y());
                    if (props.IsNormalDefined()) {
                        // BRepAdaptor_Surface already includes the face location.
                        n = props.Normal();
                    } else if (reversed) {
                        // Fallback normal is in triangle order; undo the flip below.
                        n.Reverse();
                    }
                }
                if (reversed) {
                    n.Reverse();
                }
                mesh.positions.insert(mesh.positions.end(),
                                      {static_cast<float>(p.X()), static_cast<float>(p.Y()),
                                       static_cast<float>(p.Z())});
                mesh.normals.insert(mesh.normals.end(),
                                    {static_cast<float>(n.X()), static_cast<float>(n.Y()),
                                     static_cast<float>(n.Z())});
            }
            for (Standard_Integer t = 1; t <= tri->NbTriangles(); ++t) {
                Standard_Integer a, b, c;
                tri->Triangle(t).Get(a, b, c);
                if (reversed) {
                    std::swap(b, c);
                }
                for (Standard_Integer k : {a, b, c}) {
                    mesh.indices.push_back(static_cast<uint32_t>(base + k - 1));
                }
            }
        }
        *out = new SwxMesh(std::move(mesh));
        return 0;
    } catch (...) {
        return -1;
    }
}

// Writes the vertex count and index count of a mesh.
int swx_occt_mesh_sizes(const SwxMesh* m, size_t* vertices, size_t* indices) noexcept {
    if (m == nullptr || vertices == nullptr || indices == nullptr) {
        return -1;
    }
    *vertices = m->positions.size() / 3;
    *indices = m->indices.size();
    return 0;
}

// Copies a mesh into caller buffers sized by swx_occt_mesh_sizes: positions and
// normals hold 3 * vertices floats each, indices holds `indices` values.
int swx_occt_mesh_copy(const SwxMesh* m, float* positions, float* normals,
                       uint32_t* indices) noexcept {
    if (m == nullptr || positions == nullptr || normals == nullptr || indices == nullptr) {
        return -1;
    }
    std::copy(m->positions.begin(), m->positions.end(), positions);
    std::copy(m->normals.begin(), m->normals.end(), normals);
    std::copy(m->indices.begin(), m->indices.end(), indices);
    return 0;
}

// Number of distinct faces (shared faces counted once).
int swx_occt_face_count(const SwxShape* s, size_t* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(s->shape, TopAbs_FACE, faces);
        *out = static_cast<size_t>(faces.Extent());
        return 0;
    } catch (...) {
        return -1;
    }
}

// Number of distinct sub-shapes of `kind` (shared ones counted once).
int swx_occt_sub_shape_count(const SwxShape* s, int kind, size_t* out) noexcept {
    TopAbs_ShapeEnum type;
    if (s == nullptr || out == nullptr || !topo_kind(kind, &type)) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, type, map);
        *out = static_cast<size_t>(map.Extent());
        return 0;
    } catch (...) {
        return -1;
    }
}

// Plane of face `index` (0-based, in the TopExp::MapShapes face order) of
// `s`: writes a point on the plane (3) and the unit outward normal (3) to
// `out`. The plane's own normal is reversed when the face is REVERSED in `s`,
// so the normal points out of the solid (OCCT reference documentation:
// TopoDS_Shape::Orientation, BRepAdaptor_Surface). Returns 1 when the face is
// not planar, -1 on any other failure (including an index out of range).
int swx_occt_face_plane(const SwxShape* s, size_t index, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(s->shape, TopAbs_FACE, faces);
        if (index >= static_cast<size_t>(faces.Extent())) {
            return -1;
        }
        const TopoDS_Face& face = TopoDS::Face(faces(static_cast<int>(index) + 1));
        BRepAdaptor_Surface surface(face);
        if (surface.GetType() != GeomAbs_Plane) {
            return 1;
        }
        const gp_Pln plane = surface.Plane();
        const gp_Pnt p = plane.Location();
        gp_Dir n = plane.Axis().Direction();
        // The surface normal is XDir x YDir, which is opposite to the main
        // direction when the plane's frame is left-handed (OCCT reference
        // documentation: gp_Ax3::Direct). Chamfer faces can have such frames.
        if (!plane.Position().Direct()) {
            n.Reverse();
        }
        if (face.Orientation() == TopAbs_REVERSED) {
            n.Reverse();
        }
        const double values[6] = {p.X(), p.Y(), p.Z(), n.X(), n.Y(), n.Z()};
        std::copy(values, values + 6, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Line of sub-shape `index` (0-based, in the TopExp::MapShapes order of
// `kind`, which must be 0 face or 1 edge) of `s`: for a straight edge, the
// edge's line; for a cylindrical face, the cylinder's axis. Both adaptors
// apply the sub-shape's location (OCCT reference documentation:
// BRepAdaptor_Curve::Line, BRepAdaptor_Surface::Cylinder). Writes a point on
// the line (3) and its unit direction (3) to `out`. Returns 1 when the edge
// is not straight or the face is not cylindrical, -1 on any other failure
// (including an index out of range).
int swx_occt_sub_shape_axis(const SwxShape* s, int kind, size_t index, double* out) noexcept {
    TopAbs_ShapeEnum type;
    if (s == nullptr || out == nullptr || !topo_kind(kind, &type) || type == TopAbs_VERTEX) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape map;
        TopExp::MapShapes(s->shape, type, map);
        if (index >= static_cast<size_t>(map.Extent())) {
            return -1;
        }
        const TopoDS_Shape& sub = map(static_cast<int>(index) + 1);
        gp_Ax1 axis;
        if (type == TopAbs_EDGE) {
            BRepAdaptor_Curve curve(TopoDS::Edge(sub));
            if (curve.GetType() != GeomAbs_Line) {
                return 1;
            }
            axis = curve.Line().Position();
        } else {
            BRepAdaptor_Surface surface(TopoDS::Face(sub));
            if (surface.GetType() != GeomAbs_Cylinder) {
                return 1;
            }
            axis = surface.Cylinder().Axis();
        }
        const gp_Pnt p = axis.Location();
        const gp_Dir d = axis.Direction();
        const double values[6] = {p.X(), p.Y(), p.Z(), d.X(), d.Y(), d.Z()};
        std::copy(values, values + 6, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Position of vertex `index` (0-based, in the TopExp::MapShapes vertex order)
// of `s`, with its location applied (OCCT reference documentation:
// BRep_Tool::Pnt). Writes 3 doubles to `out`. Returns -1 on any failure
// (including an index out of range).
int swx_occt_vertex_point(const SwxShape* s, size_t index, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape vertices;
        TopExp::MapShapes(s->shape, TopAbs_VERTEX, vertices);
        if (index >= static_cast<size_t>(vertices.Extent())) {
            return -1;
        }
        const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(vertices(static_cast<int>(index) + 1)));
        const double values[3] = {p.X(), p.Y(), p.Z()};
        std::copy(values, values + 3, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Cylinder of face `index` (0-based, in the TopExp::MapShapes face order) of
// `s`, with the face's location applied (OCCT reference documentation:
// BRepAdaptor_Surface::Cylinder, gp_Cylinder). Writes a point on the axis
// (3), the axis's unit direction (3) and the radius (1) to `out`. Returns 1
// when the face is not cylindrical, -1 on any other failure (including an
// index out of range).
int swx_occt_face_cylinder(const SwxShape* s, size_t index, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape faces;
        TopExp::MapShapes(s->shape, TopAbs_FACE, faces);
        if (index >= static_cast<size_t>(faces.Extent())) {
            return -1;
        }
        BRepAdaptor_Surface surface(TopoDS::Face(faces(static_cast<int>(index) + 1)));
        if (surface.GetType() != GeomAbs_Cylinder) {
            return 1;
        }
        const gp_Cylinder cylinder = surface.Cylinder();
        const gp_Pnt p = cylinder.Axis().Location();
        const gp_Dir d = cylinder.Axis().Direction();
        const double values[7] = {p.X(), p.Y(), p.Z(), d.X(), d.Y(), d.Z(), cylinder.Radius()};
        std::copy(values, values + 7, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Circle of edge `index` (0-based, in the TopExp::MapShapes edge order) of
// `s`, with the edge's location applied (OCCT reference documentation:
// BRepAdaptor_Curve::Circle, gp_Circ). A full circle and an arc both have a
// circle as their curve. Writes the center (3), the unit normal of the
// circle's plane (3) and the radius (1) to `out`. Returns 1 when the edge's
// curve is not a circle, -1 on any other failure (including an index out of
// range).
int swx_occt_edge_circle(const SwxShape* s, size_t index, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape edges;
        TopExp::MapShapes(s->shape, TopAbs_EDGE, edges);
        if (index >= static_cast<size_t>(edges.Extent())) {
            return -1;
        }
        BRepAdaptor_Curve curve(TopoDS::Edge(edges(static_cast<int>(index) + 1)));
        if (curve.GetType() != GeomAbs_Circle) {
            return 1;
        }
        const gp_Circ circle = curve.Circle();
        const gp_Pnt c = circle.Location();
        const gp_Dir n = circle.Axis().Direction();
        const double values[7] = {c.X(), c.Y(), c.Z(), n.X(), n.Y(), n.Z(), circle.Radius()};
        std::copy(values, values + 7, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Point at half the arc length of edge `index` (0-based, in the
// TopExp::MapShapes edge order) of `s`, with the edge's location applied.
// The length comes from GCPnts_AbscissaPoint::Length and the parameter at
// half of it from the GCPnts_AbscissaPoint constructor, measured from the
// curve's first parameter (OCCT reference documentation:
// GCPnts_AbscissaPoint, BRepAdaptor_Curve). Writes 3 doubles to `out`.
// Returns -1 on any failure (including an index out of range).
int swx_occt_edge_midpoint(const SwxShape* s, size_t index, double* out) noexcept {
    if (s == nullptr || out == nullptr) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape edges;
        TopExp::MapShapes(s->shape, TopAbs_EDGE, edges);
        if (index >= static_cast<size_t>(edges.Extent())) {
            return -1;
        }
        BRepAdaptor_Curve curve(TopoDS::Edge(edges(static_cast<int>(index) + 1)));
        const double length = GCPnts_AbscissaPoint::Length(curve);
        if (!std::isfinite(length) || length <= 0.0) {
            return -1;
        }
        GCPnts_AbscissaPoint half(curve, 0.5 * length, curve.FirstParameter());
        if (!half.IsDone()) {
            return -1;
        }
        const gp_Pnt p = curve.Value(half.Parameter());
        const double values[3] = {p.X(), p.Y(), p.Z()};
        std::copy(values, values + 3, out);
        return 0;
    } catch (...) {
        return -1;
    }
}

// Indices (0-based, in the TopExp::MapShapes order of `kind`) of the
// sub-shapes of `kind` adjacent to sub-shape `of_index` of `of_kind`.
// Going up (e.g. faces of an edge) uses TopExp::MapShapesAndAncestors; going
// down (e.g. edges of a face) uses TopExp::MapShapes on the sub-shape. Writes
// at most `cap` indices to `out` and the number found to `len`; returns -1 if
// that number exceeds `cap`. May contain duplicates (e.g. a seam edge lists its
// face twice); the caller sorts and deduplicates.
int swx_occt_adjacent(const SwxShape* s, int of_kind, size_t of_index, int kind,
                      size_t* out, size_t cap, size_t* len) noexcept {
    TopAbs_ShapeEnum of_type;
    TopAbs_ShapeEnum type;
    if (s == nullptr || len == nullptr || (out == nullptr && cap > 0) ||
        !topo_kind(of_kind, &of_type) || !topo_kind(kind, &type) || of_kind == kind) {
        return -1;
    }
    try {
        TopTools_IndexedMapOfShape of_map;
        TopExp::MapShapes(s->shape, of_type, of_map);
        if (of_index >= static_cast<size_t>(of_map.Extent())) {
            return -1;
        }
        const TopoDS_Shape& of = of_map.FindKey(static_cast<int>(of_index) + 1);
        TopTools_IndexedMapOfShape kind_map;
        TopExp::MapShapes(s->shape, type, kind_map);

        size_t n = 0;
        auto push = [&](const TopoDS_Shape& sub) {
            const int i = kind_map.FindIndex(sub);
            if (i > 0) {
                if (n < cap) {
                    out[n] = static_cast<size_t>(i - 1);
                }
                ++n;
            }
        };
        if (kind < of_kind) {
            // Up: `kind` is the higher-dimensional one (face < edge < vertex).
            TopTools_IndexedDataMapOfShapeListOfShape ancestors;
            TopExp::MapShapesAndAncestors(s->shape, of_type, type, ancestors);
            const int key = ancestors.FindIndex(of);
            if (key > 0) {
                for (TopTools_ListIteratorOfListOfShape it(ancestors.FindFromIndex(key));
                     it.More(); it.Next()) {
                    push(it.Value());
                }
            }
        } else {
            TopTools_IndexedMapOfShape subs;
            TopExp::MapShapes(of, type, subs);
            for (int i = 1; i <= subs.Extent(); ++i) {
                push(subs.FindKey(i));
            }
        }
        *len = n;
        return n <= cap ? 0 : -1;
    } catch (...) {
        return -1;
    }
}

// Writes a shape to a STEP (ISO 10303-21) file at `path` (UTF-8, NUL-terminated)
// using OCCT's default application protocol and length unit (mm).
int swx_occt_export_step(const SwxShape* s, const char* path) noexcept {
    if (s == nullptr || path == nullptr) {
        return -1;
    }
    try {
        std::lock_guard<std::mutex> lock(step_mutex);
        STEPControl_Writer writer;
        if (writer.Transfer(s->shape, STEPControl_AsIs) != IFSelect_RetDone) {
            return -1;
        }
        return writer.Write(path) == IFSelect_RetDone ? 0 : -1;
    } catch (...) {
        return -1;
    }
}

// Reads a STEP file and returns all its root shapes as one shape (a compound
// when there are several). Fails if the file is unreadable or yields nothing.
int swx_occt_import_step(const char* path, SwxShape** out) noexcept {
    if (path == nullptr || out == nullptr) {
        return -1;
    }
    try {
        std::lock_guard<std::mutex> lock(step_mutex);
        STEPControl_Reader reader;
        if (reader.ReadFile(path) != IFSelect_RetDone) {
            return -1;
        }
        if (reader.TransferRoots() <= 0 || reader.NbShapes() <= 0) {
            return -1;
        }
        return emit(reader.OneShape(), out);
    } catch (...) {
        return -1;
    }
}

// Writes a shape as OCCT BRep text (OCCT documentation, "BRep Format") into
// `buf`, without triangulation or normals, in the pinned format version 1
// (version 2 adds derived curve-on-surface UV points, which pick up rounding
// noise on a write/read/write cycle).
// `*len` receives the text length in bytes (no NUL). Returns 0 when it fit in
// `cap` bytes, -1 otherwise (then `*len` says how much room is needed, or is
// 0 on a real failure).
int swx_occt_write_brep(const SwxShape* s, char* buf, size_t cap, size_t* len) noexcept {
    if (s == nullptr || len == nullptr) {
        return -1;
    }
    *len = 0;
    try {
        if (s->shape.IsNull()) {
            return -1;
        }
        // Write a topology copy (geometry shared, no mesh) whose "checked"
        // flags are all cleared: meshing and analysis toggle that flag on
        // the original, and it is written into the text.
        TopoDS_Shape copy = BRepBuilderAPI_Copy(s->shape, Standard_False, Standard_False).Shape();
        TopTools_IndexedMapOfShape all;
        TopExp::MapShapes(copy, all);
        copy.Checked(Standard_False);
        for (int i = 1; i <= all.Extent(); ++i) {
            TopoDS_Shape sub = all(i);
            sub.Checked(Standard_False);
        }
        std::ostringstream stream;
        BRepTools::Write(copy, stream, Standard_False, Standard_False,
                         TopTools_FormatVersion_VERSION_1);
        if (!stream) {
            return -1;
        }
        const std::string text = stream.str();
        *len = text.size();
        if (text.size() > cap || buf == nullptr) {
            return -1;
        }
        std::memcpy(buf, text.data(), text.size());
        return 0;
    } catch (...) {
        *len = 0;
        return -1;
    }
}

// Reads OCCT BRep text (`len` bytes at `text`, not NUL-terminated) back into
// a shape. Fails when the text is not BRep or yields no shape.
int swx_occt_read_brep(const char* text, size_t len, SwxShape** out) noexcept {
    if (text == nullptr || out == nullptr) {
        return -1;
    }
    try {
        std::istringstream stream(std::string(text, len));
        // A read past the end of cut-off text throws (caught below) instead
        // of leaving OCCT's reader looping on a failed stream.
        stream.exceptions(std::ios::failbit | std::ios::badbit);
        TopoDS_Shape shape;
        BRep_Builder builder;
        BRepTools::Read(shape, stream, builder);
        if (shape.IsNull()) {
            return -1;
        }
        return emit(shape, out);
    } catch (...) {
        return -1;
    }
}

// Frees a mesh returned by swx_occt_tessellate. Null is a no-op.
void swx_occt_mesh_free(SwxMesh* m) noexcept {
    delete m;
}

// Frees a handle returned by any constructor above. Null is a no-op.
void swx_occt_shape_free(SwxShape* s) noexcept {
    delete s;
}

}  // extern "C"
