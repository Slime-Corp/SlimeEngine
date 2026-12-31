// A thin C layer over Jolt: shapes that fall among shapes that never move, stepped, copied and put back. From the trial of 2026-12-25.
#include <Jolt/Jolt.h>
#include <Jolt/Core/Factory.h>
#include <Jolt/Core/JobSystemSingleThreaded.h>
#include <Jolt/Core/JobSystemThreadPool.h>
#include <Jolt/Core/TempAllocator.h>
#include <Jolt/Physics/Body/BodyCreationSettings.h>
#include <Jolt/Physics/Body/BodyLock.h>
#include <Jolt/Physics/Collision/Shape/BoxShape.h>
#include <Jolt/Physics/Collision/Shape/CapsuleShape.h>
#include <Jolt/Physics/Collision/Shape/SphereShape.h>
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

struct Given {
    double position[3];
    // The half-size of a box, whose radius is 0; the half-length of a capsule along y, 0 for a ball.
    float rotation[4], linear[3], angular[3], half_size[3], radius;
    float mass, friction, restitution; // A mass of 0 for what never moves.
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

World *jolt_new(uint32_t bodies, uint32_t threads, const float *pull) {
    static std::once_flag once;
    std::call_once(once, [] {
        RegisterDefaultAllocator();
        Factory::sInstance = new Factory();
        RegisterTypes();
    });
    World *w = new World();
    if (threads <= 1) w->jobs = new JobSystemSingleThreaded(cMaxPhysicsJobs);
    else w->jobs = new JobSystemThreadPool(cMaxPhysicsJobs, cMaxPhysicsBarriers, int(threads) - 1);
    w->system.Init(bodies, 0, 262144, 131072, g_broad, g_vs_broad, g_pairs);
    w->system.SetGravity(Vec3(pull[0], pull[1], pull[2]));
    return w;
}

void jolt_free(World *w) { delete w; }

static Ref<Shape> shape_of(const Given *b) {
    if (b->radius > 0) {
        if (b->half_size[1] > 0) return new CapsuleShape(b->half_size[1], b->radius);
        return new SphereShape(b->radius);
    }
    float least = std::min(b->half_size[0], std::min(b->half_size[1], b->half_size[2]));
    // Jolt rounds a box's edges, by 5 cm unless told otherwise, which these are too small for.
    return new BoxShape(Vec3(b->half_size[0], b->half_size[1], b->half_size[2]), std::min(cDefaultConvexRadius, 0.2f * least));
}

void jolt_add(World *w, uint32_t id, const Given *b) {
    Ref<Shape> shape = shape_of(b);
    bool moves = b->mass > 0;
    BodyCreationSettings s(shape, RVec3(Real(b->position[0]), Real(b->position[1]), Real(b->position[2])),
                           Quat(b->rotation[0], b->rotation[1], b->rotation[2], b->rotation[3]),
                           moves ? EMotionType::Dynamic : EMotionType::Static, moves ? MOVING : STILL);
    s.mLinearVelocity = Vec3(b->linear[0], b->linear[1], b->linear[2]);
    s.mAngularVelocity = Vec3(b->angular[0], b->angular[1], b->angular[2]);
    s.mFriction = b->friction;
    s.mRestitution = b->restitution;
    s.mLinearDamping = s.mAngularDamping = 0;
    // As slime-physics, which has it always and lets no body sleep yet.
    s.mApplyGyroscopicForce = true;
    s.mAllowSleeping = false;
    if (moves) {
        s.mOverrideMassProperties = EOverrideMassProperties::CalculateInertia;
        s.mMassPropertiesOverride.mMass = b->mass;
    }
    BodyInterface &bodies = w->system.GetBodyInterfaceNoLock();
    if (!bodies.CreateBodyWithID(BodyID(id, 0), s)) std::abort();
    bodies.AddBody(BodyID(id, 0), moves ? EActivation::Activate : EActivation::DontActivate);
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

}
