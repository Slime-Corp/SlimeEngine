/* Runs MikkTSpace's own code on the meshes that `tangents.rs` writes to its input, and writes what it computes: the judge of the engine's tangents.
 *
 * A mesh is its count of corners, then eight numbers for each: position, normal, texture coordinates. The answer is four numbers for each: the tangent, then
 * the side of the bitangent. The numbers are the machine's own, of 32 bits. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "mikktspace.h"

typedef struct {
    uint32_t corners;
    float (*given)[8];
    float (*tangents)[4];
} Mesh;

static const float *given(const SMikkTSpaceContext *context, int face, int corner) {
    return ((const Mesh *)context->m_pUserData)->given[face * 3 + corner];
}

static int faces(const SMikkTSpaceContext *context) {
    return (int)(((const Mesh *)context->m_pUserData)->corners / 3);
}

static int corners_of_face(const SMikkTSpaceContext *context, int face) {
    (void)context;
    (void)face;
    return 3;
}

static void position(const SMikkTSpaceContext *context, float out[], int face, int corner) {
    memcpy(out, given(context, face, corner), 3 * sizeof(float));
}

static void normal(const SMikkTSpaceContext *context, float out[], int face, int corner) {
    memcpy(out, given(context, face, corner) + 3, 3 * sizeof(float));
}

static void texture(const SMikkTSpaceContext *context, float out[], int face, int corner) {
    memcpy(out, given(context, face, corner) + 6, 2 * sizeof(float));
}

static void tangent(const SMikkTSpaceContext *context, const float found[], float side, int face, int corner) {
    float *out = ((Mesh *)context->m_pUserData)->tangents[face * 3 + corner];
    memcpy(out, found, 3 * sizeof(float));
    out[3] = side;
}

int main(void) {
    SMikkTSpaceInterface calls = {
        .m_getNumFaces = faces,
        .m_getNumVerticesOfFace = corners_of_face,
        .m_getPosition = position,
        .m_getNormal = normal,
        .m_getTexCoord = texture,
        .m_setTSpaceBasic = tangent,
    };
    Mesh mesh;
    while (fread(&mesh.corners, sizeof mesh.corners, 1, stdin) == 1) {
        mesh.given = malloc(mesh.corners * sizeof *mesh.given);
        mesh.tangents = malloc(mesh.corners * sizeof *mesh.tangents);
        if (!mesh.given || !mesh.tangents
            || fread(mesh.given, sizeof *mesh.given, mesh.corners, stdin) != mesh.corners) {
            return 1;
        }
        SMikkTSpaceContext context = {.m_pInterface = &calls, .m_pUserData = &mesh};
        if (!genTangSpaceDefault(&context)
            || fwrite(mesh.tangents, sizeof *mesh.tangents, mesh.corners, stdout) != mesh.corners) {
            return 1;
        }
        free(mesh.given);
        free(mesh.tangents);
    }
    return 0;
}
