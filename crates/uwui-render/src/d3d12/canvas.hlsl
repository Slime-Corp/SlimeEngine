// Written by naga from canvas.wgsl, never by hand: tests/shaders_d3d12.rs says how.
struct NagaConstants {
    int first_vertex;
    int first_instance;
    uint other;
};
ConstantBuffer<NagaConstants> _NagaConstants: register(b0);

struct Frame {
    float2 size;
    float encode;
    uint transforms;
    float4 window;
    float4 window_radii;
};

struct VertexOutput {
    float4 position : SV_Position;
    float2 point_ : LOC0;
    float2 uv : LOC1;
    nointerpolation uint index : LOC2;
};

static const uint QUAD = 0u;
static const uint SHAPE = 1u;
static const uint RADII = 2u;
static const uint COLOR = 3u;
static const uint BORDER = 4u;
static const uint UV = 5u;
static const uint CLIP = 6u;
static const uint WIDTHS = 7u;
static const uint KIND = 8u;
static const uint ITEM_WORDS = 9u;
static const uint BOX = 0u;
static const uint SHADOW = 1u;
static const uint COVERAGE = 2u;
static const uint IMAGE = 3u;
static const uint GRADIENT = 4u;
static const uint MASKED = 1u;

cbuffer frame : register(b1) { Frame frame; }
Texture2D<float4> image : register(t1);
SamplerState image_sampler : register(s0);
ByteAddressBuffer store : register(t0);

struct VertexOutput_vs_main {
    float2 point_ : LOC0;
    float2 uv : LOC1;
    nointerpolation uint index_1 : LOC2;
    float4 position : SV_Position;
};

struct FragmentInput_fs_main {
    float2 point_1 : LOC0;
    float2 uv_1 : LOC1;
    nointerpolation uint index_2 : LOC2;
    float4 position_1 : SV_Position;
};

uint4 word(uint at)
{
    uint4 _e3 = asuint(store.Load4(at*16));
    return _e3;
}

float4 field(uint index, uint field_1)
{
    const uint4 _e5 = word(((index * ITEM_WORDS) + field_1));
    return asfloat(_e5);
}

float of_corner(float4 values, float2 q)
{
    float top = ((q.x > 0.0) ? values.y : values.x);
    float bottom = ((q.x > 0.0) ? values.z : values.w);
    return ((q.y < 0.0) ? top : bottom);
}

float rounded_box(float2 p, float4 edges, float4 radii)
{
    float2 center_ = ((edges.xy + edges.zw) * 0.5);
    float2 half_size = ((edges.zw - edges.xy) * 0.5);
    float2 q_1 = (p - center_);
    const float _e14 = of_corner(radii, q_1);
    float2 d = ((abs(q_1) - half_size) + (_e14).xx);
    return ((length(max(d, (0.0).xx)) + min(max(d.x, d.y), 0.0)) - _e14);
}

float coverage(float distance_)
{
    return clamp((0.5 - distance_), 0.0, 1.0);
}

float erf(float x)
{
    float y = (clamp(x, -10.0, 10.0) * 1.1283792);
    float yy = (y * y);
    float z = (y + ((0.24295 + ((0.03395 + (0.0104 * yy)) * yy)) * (y * yy)));
    return (z * rsqrt((1.0 + (z * z))));
}

float3 linear_to_srgb(float3 linear_)
{
    float3 curve = ((1.055 * pow(linear_, (0.41666666).xxx)) - (0.055).xxx);
    return ((linear_ <= (0.0031308).xxx) ? (linear_ * 12.92) : curve);
}

uint naga_div(uint lhs, uint rhs) {
    return lhs / (rhs == 0u ? 1u : rhs);
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

typedef float2 ret_Constructarray6_float2_[6];
ret_Constructarray6_float2_ Constructarray6_float2_(float2 arg0, float2 arg1, float2 arg2, float2 arg3, float2 arg4, float2 arg5) {
    float2 ret[6] = { arg0, arg1, arg2, arg3, arg4, arg5 };
    return ret;
}

VertexOutput_vs_main vs_main(uint vertex : SV_VertexID)
{
    VertexOutput out_ = (VertexOutput)0;
    bool local = (bool)0;

    uint index_3 = naga_div((_NagaConstants.first_vertex + vertex), 6u);
    const float4 _e4 = field(index_3, QUAD);
    const uint4 _e9 = word(((index_3 * ITEM_WORDS) + KIND));
    float2 corners[6] = Constructarray6_float2_(float2(0.0, 0.0), float2(1.0, 0.0), float2(0.0, 1.0), float2(0.0, 1.0), float2(1.0, 0.0), float2(1.0, 1.0));
    float2 corner_1 = corners[naga_mod((_NagaConstants.first_vertex + vertex), 6u)];
    float2 point_2 = lerp(_e4.xy, _e4.zw, corner_1);
    uint _e37 = frame.transforms;
    uint at_1 = (_e37 + (_e9.y * 2u));
    const uint4 _e42 = word(at_1);
    float4 transform_x = asfloat(_e42);
    const uint4 _e46 = word((at_1 + 1u));
    float4 transform_y = asfloat(_e46);
    float2 placed = float2(dot(transform_x.xyz, float3(point_2, 1.0)), dot(transform_y.xyz, float3(point_2, 1.0)));
    float2 _e60 = frame.size;
    float2 ndc = (((placed / _e60) * 2.0) - (1.0).xx);
    out_.position = float4(ndc.x, -(ndc.y), 0.0, 1.0);
    out_.point_ = point_2;
    out_.uv = (0.0).xx;
    if (!((_e9.x == COVERAGE))) {
        local = (_e9.x == IMAGE);
    } else {
        local = true;
    }
    bool _e88 = local;
    if (_e88) {
        const float4 _e90 = field(index_3, UV);
        out_.uv = lerp(_e90.xy, _e90.zw, corner_1);
    }
    out_.index = index_3;
    VertexOutput _e96 = out_;
    const VertexOutput vertexoutput = _e96;
    const VertexOutput_vs_main vertexoutput_1 = { vertexoutput.point_, vertexoutput.uv, vertexoutput.index, vertexoutput.position };
    return vertexoutput_1;
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    VertexOutput in_ = { fragmentinput_fs_main.position_1, fragmentinput_fs_main.point_1, fragmentinput_fs_main.uv_1, fragmentinput_fs_main.index_2 };
    float clipped = (float)0;
    bool local_1 = (bool)0;
    bool local_2 = (bool)0;
    bool local_3 = (bool)0;
    float4 color = (0.0).xxxx;
    float filled = (float)0;
    float corner = (float)0;
    bool local_4 = (bool)0;
    float shade = (float)0;
    float3 rgb = (float3)0;

    uint index_4 = in_.index;
    const float4 _e3 = field(index_4, CLIP);
    float2 p_1 = in_.point_;
    float2 clip_ = clamp((min(_e3.zw, (p_1 + (0.5).xx)) - max(_e3.xy, (p_1 - (0.5).xx))), (0.0).xx, (1.0).xx);
    clipped = (clip_.x * clip_.y);
    const uint4 _e29 = word(((index_4 * ITEM_WORDS) + KIND));
    if ((_e29.w == MASKED)) {
        float4 w = frame.window;
        float4 r = frame.window_radii;
        float reach = max(max(r.x, r.y), max(r.z, r.w));
        if (!((p_1.x < (w.x + reach)))) {
            local_1 = (p_1.x > (w.z - reach));
        } else {
            local_1 = true;
        }
        bool _e58 = local_1;
        if (_e58) {
            if (!((p_1.y < (w.y + reach)))) {
                local_3 = (p_1.y > (w.w - reach));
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
            const float _e77 = rounded_box(p_1, w, r);
            const float _e78 = coverage(_e77);
            clipped = (_e76 * _e78);
        }
    }
    switch(_e29.x) {
        case 0u: {
            const float4 _e85 = field(index_4, SHAPE);
            const float4 _e87 = field(index_4, RADII);
            const float _e88 = rounded_box(p_1, _e85, _e87);
            const float _e89 = coverage(_e88);
            const float4 _e91 = field(index_4, WIDTHS);
            float width = _e91.x;
            filled = _e89;
            if ((width > 0.0)) {
                float4 inner_edges = (_e85 + float4(width, width, -(width), -(width)));
                float4 inner_radii = max((_e87 - (width).xxxx), (0.0).xxxx);
                const float _e105 = rounded_box(p_1, inner_edges, inner_radii);
                const float _e106 = coverage(_e105);
                filled = min(_e106, _e89);
            }
            const float4 _e109 = field(index_4, COLOR);
            float _e110 = filled;
            const float4 _e113 = field(index_4, BORDER);
            float _e114 = filled;
            color = ((_e109 * _e110) + (_e113 * (_e89 - _e114)));
            break;
        }
        case 1u: {
            const float4 _e119 = field(index_4, SHAPE);
            float2 center_1 = ((_e119.xy + _e119.zw) * 0.5);
            float2 half_size_1 = ((_e119.zw - _e119.xy) * 0.5);
            float2 q_2 = (p_1 - center_1);
            const float4 _e132 = field(index_4, RADII);
            const float _e133 = of_corner(_e132, q_2);
            float2 d_1 = ((abs(q_2) - half_size_1) + (_e133).xx);
            float2 beyond = max(d_1, (0.0).xx);
            corner = (beyond.x + beyond.y);
            if ((beyond.x > 0.0)) {
                local_4 = (beyond.y > 0.0);
            } else {
                local_4 = false;
            }
            bool _e154 = local_4;
            if (_e154) {
                const float4 _e156 = field(index_4, BORDER);
                const float _e157 = of_corner(_e156, q_2);
                const float4 _e164 = field(index_4, UV);
                const float _e165 = of_corner(_e164, q_2);
                corner = pow((pow(beyond.x, _e157) + pow(beyond.y, _e157)), _e165);
            }
            float _e167 = corner;
            float distance_1 = ((_e167 + min(max(d_1.x, d_1.y), 0.0)) - _e133);
            const float4 _e176 = field(index_4, WIDTHS);
            float inverse = _e176.z;
            const float _e178 = coverage(distance_1);
            shade = _e178;
            if ((inverse > 0.0)) {
                const float _e186 = erf(((_e176.x + distance_1) * inverse));
                const float _e188 = erf((distance_1 * inverse));
                shade = (_e176.y * (_e186 - _e188));
            }
            const float4 _e192 = field(index_4, COLOR);
            float _e193 = shade;
            color = (_e192 * _e193);
            break;
        }
        case 4u: {
            const float4 _e196 = field(index_4, SHAPE);
            const float4 _e198 = field(index_4, RADII);
            const float _e199 = rounded_box(p_1, _e196, _e198);
            const float _e200 = coverage(_e199);
            float2 size = max((_e196.zw - _e196.xy), (1e-6).xx);
            float2 t = clamp(((p_1 - _e196.xy) / size), (0.0).xx, (1.0).xx);
            const float4 _e216 = field(index_4, COLOR);
            const float4 _e218 = field(index_4, BORDER);
            float4 top_1 = lerp(_e216, _e218, t.x);
            const float4 _e222 = field(index_4, WIDTHS);
            const float4 _e224 = field(index_4, UV);
            float4 bottom_1 = lerp(_e222, _e224, t.x);
            color = (lerp(top_1, bottom_1, t.y) * _e200);
            break;
        }
        case 2u: {
            float4 texel = image.SampleLevel(image_sampler, in_.uv, 0.0);
            const float4 _e236 = field(index_4, COLOR);
            color = (_e236 * texel.x);
            break;
        }
        default: {
            float4 texel_1 = image.SampleLevel(image_sampler, in_.uv, 0.0);
            rgb = texel_1.xyz;
            float _e248 = frame.encode;
            if ((_e248 > 0.0)) {
                float3 _e251 = rgb;
                const float3 _e255 = linear_to_srgb(min(_e251, (1.0).xxx));
                rgb = _e255;
            }
            float3 _e256 = rgb;
            const float4 _e262 = field(index_4, COLOR);
            color = (float4((_e256 * texel_1.w), texel_1.w) * _e262.w);
            break;
        }
    }
    float4 _e265 = color;
    float _e266 = clipped;
    return (_e265 * _e266);
}
