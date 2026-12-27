// language: metal3.2
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint size3;
};

struct Frame {
    metal::float2 size;
    float encode;
    uint transforms;
    metal::float4 window;
    metal::float4 window_radii;
};
typedef metal::uint4 type_7[1];
struct VertexOutput {
    metal::float4 position;
    metal::float2 point;
    metal::float2 uv;
    uint index;
    char _pad4[12];
};
struct type_8 {
    metal::float2 inner[6];
};
constant uint QUAD = 0u;
constant uint SHAPE = 1u;
constant uint RADII = 2u;
constant uint COLOR = 3u;
constant uint BORDER = 4u;
constant uint UV = 5u;
constant uint CLIP = 6u;
constant uint WIDTHS = 7u;
constant uint KIND = 8u;
constant uint ITEM_WORDS = 9u;
constant uint BOX = 0u;
constant uint SHADOW = 1u;
constant uint COVERAGE = 2u;
constant uint IMAGE = 3u;
constant uint GRADIENT = 4u;
constant uint MASKED = 1u;

metal::uint4 word(
    uint at,
    device type_7 const& store,
    constant _mslBufferSizes& _buffer_sizes
) {
    metal::uint4 _e3 = store[at];
    return _e3;
}

metal::float4 field(
    uint index,
    uint field_1,
    device type_7 const& store,
    constant _mslBufferSizes& _buffer_sizes
) {
    metal::uint4 _e5 = word((index * ITEM_WORDS) + field_1, store, _buffer_sizes);
    return as_type<metal::float4>(_e5);
}

float of_corner(
    metal::float4 values,
    metal::float2 q
) {
    float top = (q.x > 0.0) ? values.y : values.x;
    float bottom = (q.x > 0.0) ? values.z : values.w;
    return (q.y < 0.0) ? top : bottom;
}

float rounded_box(
    metal::float2 p,
    metal::float4 edges,
    metal::float4 radii
) {
    metal::float2 center = (edges.xy + edges.zw) * 0.5;
    metal::float2 half_size = (edges.zw - edges.xy) * 0.5;
    metal::float2 q_1 = p - center;
    float _e14 = of_corner(radii, q_1);
    metal::float2 d = (metal::abs(q_1) - half_size) + metal::float2(_e14);
    return (metal::length(metal::max(d, metal::float2(0.0))) + metal::min(metal::max(d.x, d.y), 0.0)) - _e14;
}

float coverage(
    float distance
) {
    return metal::clamp(0.5 - distance, 0.0, 1.0);
}

float erf(
    float x
) {
    float y = metal::clamp(x, -10.0, 10.0) * 1.1283792;
    float yy = y * y;
    float z = y + ((0.24295 + ((0.03395 + (0.0104 * yy)) * yy)) * (y * yy));
    return z * metal::rsqrt(1.0 + (z * z));
}

metal::float3 linear_to_srgb(
    metal::float3 linear
) {
    metal::float3 curve = (1.055 * metal::pow(linear, metal::float3(0.41666666))) - metal::float3(0.055);
    return metal::select(curve, linear * 12.92, linear <= metal::float3(0.0031308));
}

struct vs_mainInput {
};
struct vs_mainOutput {
    metal::float4 position [[position]];
    metal::float2 point [[user(loc0), center_perspective]];
    metal::float2 uv [[user(loc1), center_perspective]];
    uint index [[user(loc2), flat]];
};
vertex vs_mainOutput vs_main(
  uint vertex_ [[vertex_id]]
, constant Frame& frame [[buffer(0)]]
, device type_7 const& store [[buffer(1)]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(2)]]
) {
    VertexOutput out = {};
    bool local = {};
    uint index_1 = vertex_ / 6u;
    metal::float4 _e4 = field(index_1, QUAD, store, _buffer_sizes);
    metal::uint4 _e9 = word((index_1 * ITEM_WORDS) + KIND, store, _buffer_sizes);
    type_8 corners = type_8 {{metal::float2(0.0, 0.0), metal::float2(1.0, 0.0), metal::float2(0.0, 1.0), metal::float2(0.0, 1.0), metal::float2(1.0, 0.0), metal::float2(1.0, 1.0)}};
    metal::float2 corner_1 = corners.inner[vertex_ % 6u];
    metal::float2 point = metal::mix(_e4.xy, _e4.zw, corner_1);
    uint _e37 = frame.transforms;
    uint at_1 = _e37 + (_e9.y * 2u);
    metal::uint4 _e42 = word(at_1, store, _buffer_sizes);
    metal::float4 transform_x = as_type<metal::float4>(_e42);
    metal::uint4 _e46 = word(at_1 + 1u, store, _buffer_sizes);
    metal::float4 transform_y = as_type<metal::float4>(_e46);
    metal::float2 placed = metal::float2(metal::dot(transform_x.xyz, metal::float3(point, 1.0)), metal::dot(transform_y.xyz, metal::float3(point, 1.0)));
    metal::float2 _e60 = frame.size;
    metal::float2 ndc = ((placed / _e60) * 2.0) - metal::float2(1.0);
    out.position = metal::float4(ndc.x, -(ndc.y), 0.0, 1.0);
    out.point = point;
    out.uv = metal::float2(0.0);
    if (!((_e9.x == COVERAGE))) {
        local = _e9.x == IMAGE;
    } else {
        local = true;
    }
    bool _e88 = local;
    if (_e88) {
        metal::float4 _e90 = field(index_1, UV, store, _buffer_sizes);
        out.uv = metal::mix(_e90.xy, _e90.zw, corner_1);
    }
    out.index = index_1;
    VertexOutput _e96 = out;
    const auto _tmp = _e96;
    return vs_mainOutput { _tmp.position, _tmp.point, _tmp.uv, _tmp.index };
}


struct fs_mainInput {
    metal::float2 point [[user(loc0), center_perspective]];
    metal::float2 uv [[user(loc1), center_perspective]];
    uint index_1 [[user(loc2), flat]];
};
struct fs_mainOutput {
    metal::float4 member_1 [[color(0)]];
};
fragment fs_mainOutput fs_main(
  fs_mainInput varyings_1 [[stage_in]]
, metal::float4 position [[position]]
, constant Frame& frame [[buffer(0)]]
, metal::texture2d<float, metal::access::sample> image [[texture(0)]]
, metal::sampler image_sampler [[sampler(0)]]
, device type_7 const& store [[buffer(1)]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(2)]]
) {
    const VertexOutput in = { position, varyings_1.point, varyings_1.uv, varyings_1.index_1 };
    float clipped = {};
    bool local_1 = {};
    bool local_2 = {};
    bool local_3 = {};
    metal::float4 color = metal::float4(0.0);
    float filled = {};
    float corner = {};
    bool local_4 = {};
    float shade = {};
    metal::float3 rgb = {};
    uint index_2 = in.index;
    metal::float4 _e3 = field(index_2, CLIP, store, _buffer_sizes);
    metal::float2 p_1 = in.point;
    metal::float2 clip = metal::clamp(metal::min(_e3.zw, p_1 + metal::float2(0.5)) - metal::max(_e3.xy, p_1 - metal::float2(0.5)), metal::float2(0.0), metal::float2(1.0));
    clipped = clip.x * clip.y;
    metal::uint4 _e29 = word((index_2 * ITEM_WORDS) + KIND, store, _buffer_sizes);
    if (_e29.w == MASKED) {
        metal::float4 w = frame.window;
        metal::float4 r = frame.window_radii;
        float reach = metal::max(metal::max(r.x, r.y), metal::max(r.z, r.w));
        if (!((in.point.x < (w.x + reach)))) {
            local_1 = in.point.x > (w.z - reach);
        } else {
            local_1 = true;
        }
        bool _e58 = local_1;
        if (_e58) {
            if (!((in.point.y < (w.y + reach)))) {
                local_3 = in.point.y > (w.w - reach);
            } else {
                local_3 = true;
            }
            bool _e73 = local_3;
            local_2 = _e73;
        } else {
            local_2 = false;
        }
        bool _e75 = local_2;
        if (_e75) {
            float _e76 = clipped;
            float _e77 = rounded_box(p_1, w, r);
            float _e78 = coverage(_e77);
            clipped = _e76 * _e78;
        }
    }
    switch(_e29.x) {
        case 0u: {
            metal::float4 _e85 = field(index_2, SHAPE, store, _buffer_sizes);
            metal::float4 _e87 = field(index_2, RADII, store, _buffer_sizes);
            float _e88 = rounded_box(p_1, _e85, _e87);
            float _e89 = coverage(_e88);
            metal::float4 _e91 = field(index_2, WIDTHS, store, _buffer_sizes);
            float width = _e91.x;
            filled = _e89;
            if (width > 0.0) {
                metal::float4 inner_edges = _e85 + metal::float4(width, width, -(width), -(width));
                metal::float4 inner_radii = metal::max(_e87 - metal::float4(width), metal::float4(0.0));
                float _e105 = rounded_box(p_1, inner_edges, inner_radii);
                float _e106 = coverage(_e105);
                filled = metal::min(_e106, _e89);
            }
            metal::float4 _e109 = field(index_2, COLOR, store, _buffer_sizes);
            float _e110 = filled;
            metal::float4 _e113 = field(index_2, BORDER, store, _buffer_sizes);
            float _e114 = filled;
            color = (_e109 * _e110) + (_e113 * (_e89 - _e114));
            break;
        }
        case 1u: {
            metal::float4 _e119 = field(index_2, SHAPE, store, _buffer_sizes);
            metal::float2 center_1 = (_e119.xy + _e119.zw) * 0.5;
            metal::float2 half_size_1 = (_e119.zw - _e119.xy) * 0.5;
            metal::float2 q_2 = p_1 - center_1;
            metal::float4 _e132 = field(index_2, RADII, store, _buffer_sizes);
            float _e133 = of_corner(_e132, q_2);
            metal::float2 d_1 = (metal::abs(q_2) - half_size_1) + metal::float2(_e133);
            metal::float2 beyond = metal::max(d_1, metal::float2(0.0));
            corner = beyond.x + beyond.y;
            if (beyond.x > 0.0) {
                local_4 = beyond.y > 0.0;
            } else {
                local_4 = false;
            }
            bool _e154 = local_4;
            if (_e154) {
                metal::float4 _e156 = field(index_2, BORDER, store, _buffer_sizes);
                float _e157 = of_corner(_e156, q_2);
                metal::float4 _e164 = field(index_2, UV, store, _buffer_sizes);
                float _e165 = of_corner(_e164, q_2);
                corner = metal::pow(metal::pow(beyond.x, _e157) + metal::pow(beyond.y, _e157), _e165);
            }
            float _e167 = corner;
            float distance_1 = (_e167 + metal::min(metal::max(d_1.x, d_1.y), 0.0)) - _e133;
            metal::float4 _e176 = field(index_2, WIDTHS, store, _buffer_sizes);
            float inverse = _e176.z;
            float _e178 = coverage(distance_1);
            shade = _e178;
            if (inverse > 0.0) {
                float _e186 = erf((_e176.x + distance_1) * inverse);
                float _e188 = erf(distance_1 * inverse);
                shade = _e176.y * (_e186 - _e188);
            }
            metal::float4 _e192 = field(index_2, COLOR, store, _buffer_sizes);
            float _e193 = shade;
            color = _e192 * _e193;
            break;
        }
        case 4u: {
            metal::float4 _e196 = field(index_2, SHAPE, store, _buffer_sizes);
            metal::float4 _e198 = field(index_2, RADII, store, _buffer_sizes);
            float _e199 = rounded_box(p_1, _e196, _e198);
            float _e200 = coverage(_e199);
            metal::float2 size = metal::max(_e196.zw - _e196.xy, metal::float2(0.000001));
            metal::float2 t = metal::clamp((p_1 - _e196.xy) / size, metal::float2(0.0), metal::float2(1.0));
            metal::float4 _e216 = field(index_2, COLOR, store, _buffer_sizes);
            metal::float4 _e218 = field(index_2, BORDER, store, _buffer_sizes);
            metal::float4 top_1 = metal::mix(_e216, _e218, t.x);
            metal::float4 _e222 = field(index_2, WIDTHS, store, _buffer_sizes);
            metal::float4 _e224 = field(index_2, UV, store, _buffer_sizes);
            metal::float4 bottom_1 = metal::mix(_e222, _e224, t.x);
            color = metal::mix(top_1, bottom_1, t.y) * _e200;
            break;
        }
        case 2u: {
            metal::float4 texel = image.sample(image_sampler, in.uv, metal::level(0.0));
            metal::float4 _e236 = field(index_2, COLOR, store, _buffer_sizes);
            color = _e236 * texel.x;
            break;
        }
        default: {
            metal::float4 texel_1 = image.sample(image_sampler, in.uv, metal::level(0.0));
            rgb = texel_1.xyz;
            float _e248 = frame.encode;
            if (_e248 > 0.0) {
                metal::float3 _e251 = rgb;
                metal::float3 _e255 = linear_to_srgb(metal::min(_e251, metal::float3(1.0)));
                rgb = _e255;
            }
            metal::float3 _e256 = rgb;
            metal::float4 _e262 = field(index_2, COLOR, store, _buffer_sizes);
            color = metal::float4(_e256 * texel_1.w, texel_1.w) * _e262.w;
            break;
        }
    }
    metal::float4 _e265 = color;
    float _e266 = clipped;
    return fs_mainOutput { _e265 * _e266 };
}
