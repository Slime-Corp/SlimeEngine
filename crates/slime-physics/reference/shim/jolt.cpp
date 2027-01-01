// A thin C layer over Jolt: shapes that fall among shapes that never move, stepped, copied and put back. From the trial of 2026-12-25.
#include <Jolt/Jolt.h>
#include <Jolt/Core/Factory.h>
#include <Jolt/Core/JobSystemSingleThreaded.h>
#include <Jolt/Core/JobSystemThreadPool.h>
#include <Jolt/Core/TempAllocator.h>
#include <Jolt/Physics/Body/BodyCreationSettings.h>
#include <Jolt/Physics/Body/BodyLock.h>
#include <Jolt/Physics/Collision/CastResult.h>
#include <Jolt/Physics/Collision/CollisionCollectorImpl.h>
#include <Jolt/Physics/Collision/RayCast.h>
#include <Jolt/Physics/Collision/Shape/BoxShape.h>
#include <Jolt/Physics/Collision/Shape/CapsuleShape.h>
#include <Jolt/Physics/Collision/Shape/ConvexHullShape.h>
#include <Jolt/Physics/Collision/Shape/HeightFieldShape.h>
#include <Jolt/Physics/Collision/Shape/MeshShape.h>
#include <Jolt/Physics/Collision/Shape/SphereShape.h>
#include <Jolt/Physics/Collision/Shape/StaticCompoundShape.h>
#include <Jolt/Physics/PhysicsSettings.h>
#include <Jolt/Physics/PhysicsSystem.h>
#include <Jolt/Physics/StateRecorder.h>
#include <Jolt/RegisterTypes.h>
#include <cstdlib>
#include <cstring>
#include <mutex>

using namespace JPH;

namespace {

constexpr ObjectLayer STILL = 0, MOVING = 1;

struct Broad final : BroadPhaseLayerInterface {
    uint GetNumBroadPhaseLayers() const override { return 2; }
    BroadPhaseLayer GetBroadPhaseLayer(ObjectLayer l) const override { return BroadPhaseLayer(BroadPhaseLayer::Type(l)); }
};
struct VsBroad final : ObjectVsBroadPhaseLayerFilter {
    bool ShouldCollide(ObjectLayer a, BroadPhaseLayer b) const override { return a == MOVING || b == BroadPhaseLayer(1); }
};
struct Pairs final : ObjectLayerPairFilter {
    bool ShouldCollide(ObjectLayer a, ObjectLayer b) const override { return a == MOVING || b == MOVING; }
};

Broad g_broad;
VsBroad g_vs_broad;
Pairs g_pairs;

struct GivenBody {
    double position[3];
    float rotation[4], linear[3], angular[3];
    int moves;
};
struct GivenPart {
    // The half-size of a box, whose radius is 0; the half-length of a capsule along y, 0 for a ball.
    float position[3], rotation[4], half_size[3], radius;
    // Of a hull, three numbers each; none for what is no hull.
    const float *corners;
    uint32_t corner_count;
    float mass, friction, restitution;
};

struct Reader final : StateRecorder {
    const uint8_t *at = nullptr, *end = nullptr;
    void WriteBytes(const void *, size_t) override { std::abort(); }
    void ReadBytes(void *to, size_t n) override {
        if (size_t(end - at) < n) std::abort();
        std::memcpy(to, at, n);
        at += n;
    }
    bool IsEOF() const override { return at == end; }
    bool IsFailed() const override { return false; }
};

// Writes straight into the copy's memory, and only counts once it is full.
struct Writer final : StateRecorder {
    uint8_t *to = nullptr, *end = nullptr;
    size_t size = 0;
    void WriteBytes(const void *from, size_t n) override {
        if (size_t(end - to) >= n) { std::memcpy(to, from, n); to += n; } else end = to;
        size += n;
    }
    void ReadBytes(void *, size_t) override { std::abort(); }
    bool IsEOF() const override { return true; }
    bool IsFailed() const override { return false; }
};

// Leaves out of a copy what never moves, as slime-physics does.
struct MovingOnly final : StateRecorderFilter {
    bool ShouldSaveBody(const Body &b) const override { return !b.IsStatic(); }
};

struct World {
    TempAllocatorImplWithMallocFallback temp{64 * 1024 * 1024};
    JobSystem *jobs = nullptr;
    PhysicsSystem system;
    ~World() { delete jobs; }
};

} // namespace

extern "C" {

static void begin() {
    static std::once_flag once;
    std::call_once(once, [] {
        RegisterDefaultAllocator();
        Factory::sInstance = new Factory();
        RegisterTypes();
    });
}

World *jolt_new(uint32_t bodies, uint32_t threads, const float *pull) {
    begin();
    World *w = new World();
    if (threads <= 1) w->jobs = new JobSystemSingleThreaded(cMaxPhysicsJobs);
    else w->jobs = new JobSystemThreadPool(cMaxPhysicsJobs, cMaxPhysicsBarriers, int(threads) - 1);
    w->system.Init(bodies, 0, 262144, 131072, g_broad, g_vs_broad, g_pairs);
    w->system.SetGravity(Vec3(pull[0], pull[1], pull[2]));
    return w;
}

void jolt_free(World *w) { delete w; }

static Ref<ConvexShape> shape_of_part(const GivenPart *p) {
    if (p->corner_count > 0) {
        Array<Vec3> places;
        for (uint32_t i = 0; i < p->corner_count; ++i) places.push_back(Vec3(p->corners[3 * i], p->corners[3 * i + 1], p->corners[3 * i + 2]));
        // Its edges are rounded by 5 cm at most, by less where a narrow corner would go out of it: as Jolt does unless told otherwise.
        Shape::ShapeResult made = ConvexHullShapeSettings(places).Create();
        if (made.HasError()) std::abort();
        return static_cast<ConvexShape *>(made.Get().GetPtr());
    }
    if (p->radius > 0) {
        if (p->half_size[1] > 0) return new CapsuleShape(p->half_size[1], p->radius);
        return new SphereShape(p->radius);
    }
    float least = std::min(p->half_size[0], std::min(p->half_size[1], p->half_size[2]));
    // Jolt rounds a box's edges, by 5 cm unless told otherwise, which these are too small for.
    return new BoxShape(Vec3(p->half_size[0], p->half_size[1], p->half_size[2]), std::min(cDefaultConvexRadius, 0.2f * least));
}

// Several parts as one shape, each as dense as its mass says.
static RefConst<Shape> shape_of(const GivenPart *parts, uint32_t count) {
    if (count == 1) return shape_of_part(parts).GetPtr();
    StaticCompoundShapeSettings settings;
    for (const GivenPart *p = parts; p != parts + count; ++p) {
        Ref<ConvexShape> shape = shape_of_part(p);
        shape->SetDensity(p->mass / shape->GetVolume());
        settings.AddShape(Vec3(p->position[0], p->position[1], p->position[2]),
                          Quat(p->rotation[0], p->rotation[1], p->rotation[2], p->rotation[3]), shape);
    }
    Shape::ShapeResult made = settings.Create();
    if (made.HasError()) std::abort();
    return made.Get();
}

// The surface is that of the first part: a body of Jolt's has one.
void jolt_add(World *w, uint32_t id, const GivenBody *b, const GivenPart *parts, uint32_t count) {
    bool moves = b->moves != 0;
    BodyCreationSettings s(shape_of(parts, count), RVec3(Real(b->position[0]), Real(b->position[1]), Real(b->position[2])),
                           Quat(b->rotation[0], b->rotation[1], b->rotation[2], b->rotation[3]),
                           moves ? EMotionType::Dynamic : EMotionType::Static, moves ? MOVING : STILL);
    s.mLinearVelocity = Vec3(b->linear[0], b->linear[1], b->linear[2]);
    s.mAngularVelocity = Vec3(b->angular[0], b->angular[1], b->angular[2]);
    s.mFriction = parts->friction;
    s.mRestitution = parts->restitution;
    s.mLinearDamping = s.mAngularDamping = 0;
    // As slime-physics, which has it always and lets no body sleep yet.
    s.mApplyGyroscopicForce = true;
    s.mAllowSleeping = false;
    if (moves) {
        s.mOverrideMassProperties = EOverrideMassProperties::CalculateInertia;
        s.mMassPropertiesOverride.mMass = 0;
        for (const GivenPart *p = parts; p != parts + count; ++p) s.mMassPropertiesOverride.mMass += p->mass;
    }
    BodyInterface &bodies = w->system.GetBodyInterfaceNoLock();
    if (!bodies.CreateBodyWithID(BodyID(id, 0), s)) std::abort();
    bodies.AddBody(BodyID(id, 0), moves ? EActivation::Activate : EActivation::DontActivate);
}

static const Shape *kept(const Shape::ShapeResult &made) {
    if (made.HasError()) std::abort();
    made.Get()->AddRef();
    return made.Get().GetPtr();
}

// Grounds as Jolt makes them unless told otherwise: heights kept in 8 bits, relative to those around.
const Shape *jolt_heights(uint32_t columns, float spacing, const float *heights) {
    begin();
    return kept(HeightFieldShapeSettings(heights, Vec3::sZero(), Vec3(spacing, 1, spacing), columns).Create());
}

const Shape *jolt_mesh(const float *corners, uint32_t corner_count, const uint32_t *triangles, uint32_t triangle_count) {
    begin();
    VertexList places;
    places.reserve(corner_count);
    for (uint32_t i = 0; i < corner_count; ++i) places.push_back(Float3(corners[3 * i], corners[3 * i + 1], corners[3 * i + 2]));
    IndexedTriangleList ranks;
    ranks.reserve(triangle_count);
    for (uint32_t i = 0; i < triangle_count; ++i) ranks.push_back(IndexedTriangle(triangles[3 * i], triangles[3 * i + 1], triangles[3 * i + 2], 0));
    return kept(MeshShapeSettings(std::move(places), std::move(ranks)).Create());
}

uint64_t jolt_ground_size(const Shape *ground) { return ground->GetStats().mSizeBytes; }

void jolt_ground_free(const Shape *ground) { ground->Release(); }

void jolt_lay(World *w, uint32_t id, const Shape *ground, const double *position, float friction) {
    BodyCreationSettings s(ground, RVec3(Real(position[0]), Real(position[1]), Real(position[2])), Quat::sIdentity(), EMotionType::Static, STILL);
    s.mFriction = friction;
    s.mRestitution = 0;
    BodyInterface &bodies = w->system.GetBodyInterfaceNoLock();
    if (!bodies.CreateBodyWithID(BodyID(id, 0), s)) std::abort();
    bodies.AddBody(BodyID(id, 0), EActivation::DontActivate);
}

// To be called once all is added.
void jolt_settle(World *w) { w->system.OptimizeBroadPhase(); }

void jolt_step(World *w, float seconds) {
    // An error says that contacts were dropped for want of room: another world would be measured.
    if (w->system.Update(seconds, 1, &w->temp, w->jobs) != EPhysicsUpdateError::None) std::abort();
}

void jolt_position(const World *w, uint32_t id, double *position) {
    RVec3 at = w->system.GetBodyLockInterfaceNoLock().TryGetBody(BodyID(id, 0))->GetPosition();
    position[0] = at.GetX(); position[1] = at.GetY(); position[2] = at.GetZ();
}

// The size of the whole copy, of which only what has room is written.
uint64_t jolt_save(World *w, uint8_t *to, uint64_t room) {
    Writer writer;
    writer.to = to;
    writer.end = to + room;
    MovingOnly filter;
    w->system.SaveState(writer, EStateRecorderState::All, &filter);
    return writer.size;
}

int jolt_restore(World *w, const uint8_t *from, uint64_t size) {
    Reader reader;
    reader.at = from;
    reader.end = from + size;
    return w->system.RestoreState(reader);
}

struct GivenRay {
    double from[3], way[3];
};
struct FoundHit {
    // Of the ray's way; past 1 for nothing.
    double share;
    float normal[3];
    uint32_t id;
};

static FoundHit found(const World *w, const RRayCast &ray, const RayCastResult &hit) {
    // As slime-physics, which gives the direction of the surface with each answer.
    const Body *body = w->system.GetBodyLockInterfaceNoLock().TryGetBody(hit.mBodyID);
    Vec3 normal = body->GetWorldSpaceSurfaceNormal(hit.mSubShapeID2, ray.GetPointOnRay(hit.mFraction));
    return {hit.mFraction, {normal.GetX(), normal.GetY(), normal.GetZ()}, hit.mBodyID.GetIndex()};
}

// Casts these rays, one after the other: the nearest thing that each meets, or whether there is one, or all in their order. Gives how many were
// met in all, and writes in `hits` the first of each ray unless it only asks whether there is one.
uint64_t jolt_rays(const World *w, const GivenRay *rays, uint32_t count, int question, FoundHit *hits) {
    const NarrowPhaseQuery &query = w->system.GetNarrowPhaseQueryNoLock();
    uint64_t met = 0;
    AllHitCollisionCollector<CastRayCollector> all;
    for (uint32_t i = 0; i < count; ++i) {
        const GivenRay &r = rays[i];
        RRayCast ray(RVec3(Real(r.from[0]), Real(r.from[1]), Real(r.from[2])), Vec3(float(r.way[0]), float(r.way[1]), float(r.way[2])));
        hits[i].share = 2;
        if (question == 0) {
            RayCastResult hit;
            if (query.CastRay(ray, hit)) { hits[i] = found(w, ray, hit); ++met; }
        } else if (question == 1) {
            AnyHitCollisionCollector<CastRayCollector> any;
            query.CastRay(ray, RayCastSettings(), any);
            met += any.HadHit();
        } else {
            all.Reset();
            query.CastRay(ray, RayCastSettings(), all);
            all.Sort();
            bool first = true;
            for (const RayCastResult &hit : all.mHits) {
                FoundHit one = found(w, ray, hit);
                if (first) hits[i] = one;
                first = false;
                ++met;
            }
        }
    }
    return met;
}

}
