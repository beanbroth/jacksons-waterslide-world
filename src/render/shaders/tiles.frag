// The materials of ../stuff.rs in shades of grey, one a layer, all tiling. Half grey leaves a paint as it is
precision highp float;
uniform int uTile;
out vec4 color;

const float TAU = 6.2831853;
// Where the painted light comes from
const vec2 LIGHT = vec2(-0.6, 0.8);

vec2 hash(ivec2 cell, ivec2 period) {
    cell = (cell % period + period) % period;
    uint n = uint(cell.x + period.x * 7) * 1597334677u ^ uint(cell.y + period.y * 13) * 3812015801u;
    n = (n ^ (n >> 15)) * 2246822519u;
    n = (n ^ (n >> 13)) * 3266489917u;
    n ^= n >> 16;
    return vec2(n & 0xffffu, n >> 16) / 65535.0;
}

// Soft lumps, -1 to 1
float lumps(vec2 uv, ivec2 period) {
    vec2 p = uv * vec2(period), f = fract(p);
    ivec2 c = ivec2(floor(p));
    vec2 t = f * f * (3.0 - 2.0 * f);
    float low = mix(hash(c, period).x, hash(c + ivec2(1, 0), period).x, t.x);
    float high = mix(hash(c + ivec2(0, 1), period).x, hash(c + ivec2(1, 1), period).x, t.x);
    return mix(low, high, t.y) * 2.0 - 1.0;
}

// Metres are cells here. x: how far to the gap between this stone and the next, y: a number of its own, zw: from its middle
vec4 stones(vec2 uv, int period) {
    vec2 p = uv * float(period);
    ivec2 c = ivec2(floor(p));
    vec2 first = vec2(8.0), second = vec2(8.0);
    float own = 0.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        ivec2 at = c + ivec2(x, y);
        vec2 pick = hash(at, ivec2(period));
        vec2 off = p - vec2(at) - 0.12 - 0.76 * pick;
        if (dot(off, off) < dot(first, first)) { second = first; first = off; own = pick.x; }
        else if (dot(off, off) < dot(second, second)) second = off;
    }
    float gap = (dot(second, second) - dot(first, first)) / (2.0 * max(length(second - first), 0.01));
    return vec4(gap, own, first);
}

// The lit and the shaded side of a raised edge, for something whose edge is `off` pixels away in direction `out_to`
float bevel(float off, vec2 out_to, float wide) {
    return dot(out_to, LIGHT) * (1.0 - smoothstep(0.0, wide, abs(off)));
}

float grain(vec2 uv) {
    return 0.5 + 0.1 * lumps(uv, ivec2(110)) + 0.07 * lumps(uv, ivec2(53)) + 0.035 * lumps(uv, ivec2(9));
}

// Two by two, raised over a plate
float studs(vec2 uv) {
    vec2 p = fract(uv * 2.0) - 0.5;
    float r = length(p);
    float top = 1.0 - smoothstep(0.29, 0.31, r);
    float shade = 1.0 - smoothstep(0.24, 0.4, length(p + LIGHT * 0.1));
    float tone = mix(0.49 - 0.2 * shade, 0.545, top) + 0.26 * bevel(r - 0.29, p / max(r, 0.001), 0.035);
    vec2 edge = 0.5 - abs(p);
    return tone - 0.05 * (1.0 - smoothstep(0.0, 0.02, min(edge.x, edge.y))) + 0.025 * lumps(uv, ivec2(90));
}

// Four across and eight high
float bricks(vec2 uv) {
    vec2 p = uv * vec2(4.0, 8.0);
    p.x += 0.5 * mod(floor(p.y), 2.0);
    ivec2 cell = ivec2(floor(p));
    vec2 f = fract(p), size = vec2(2.0, 1.0);
    vec2 low = f * size, high = (1.0 - f) * size;
    float rough = 0.02 * lumps(uv, ivec2(48));
    float inside = min(min(low.x, high.x), min(low.y, high.y)) + rough - 0.065;
    float pick = hash(cell, ivec2(4, 8)).x;
    float tone = 0.47 + 0.15 * pick + 0.05 * lumps(uv, ivec2(37)) + 0.05 * lumps(uv, ivec2(96));
    vec2 side = low.y < min(low.x, high.x) ? vec2(0.0, -1.0) : high.y < min(low.x, high.x) ? vec2(0.0, 1.0) : low.x < high.x ? vec2(-1.0, 0.0) : vec2(1.0, 0.0);
    tone += 0.12 * bevel(inside, side, 0.09);
    return mix(0.27 + 0.05 * lumps(uv, ivec2(80)), tone, smoothstep(0.0, 0.03, inside));
}

// A cast slab with a groove round it, blotches and pits
float concrete(vec2 uv) {
    float tone = 0.51 + 0.07 * lumps(uv, ivec2(5)) + 0.05 * lumps(uv, ivec2(13)) + 0.045 * lumps(uv, ivec2(100));
    vec4 pit = stones(uv, 15);
    tone -= 0.2 * step(0.72, pit.y) * (1.0 - smoothstep(0.05, 0.1, length(pit.zw)));
    vec2 edge = min(uv, 1.0 - uv);
    float off = min(edge.x, edge.y);
    tone += 0.12 * (smoothstep(0.012, 0.018, off) - smoothstep(0.018, 0.03, off));
    return tone - 0.2 * (1.0 - smoothstep(0.006, 0.013, off));
}

// Four boards that run across, each with a joint somewhere along it
float planks(vec2 uv) {
    float row = uv.y * 4.0;
    int board = int(floor(row));
    float pick = hash(ivec2(board, 3), ivec2(4, 8)).x, high = fract(row);
    float along = fract(uv.x + pick);
    vec2 drawn = vec2(uv.x, uv.y + 0.012 * lumps(uv + pick, ivec2(3, 4)));
    float tone = 0.45 + 0.13 * pick + 0.11 * lumps(drawn, ivec2(5, 60)) + 0.06 * lumps(drawn, ivec2(9, 120));
    float knot = length(vec2(fract(uv.x + pick * 3.1) - 0.5, (high - 0.5) * 0.13)) * 60.0;
    tone += 0.07 * sin(knot * 3.0) * exp(-knot * 0.55);
    float off = min(min(high, 1.0 - high) * 0.25, min(along, 1.0 - along));
    tone += 0.1 * (smoothstep(0.75, 0.93, high) - smoothstep(0.25, 0.05, high) * 0.8);
    vec2 nail = vec2(min(along, 1.0 - along) - 0.035, (abs(high - 0.5) - 0.24) * 0.25);
    tone -= 0.22 * (1.0 - smoothstep(0.006, 0.01, length(nail)));
    return mix(0.2, tone, smoothstep(0.003, 0.012, off));
}

float cobbles(vec2 uv) {
    vec4 stone = stones(uv, 6);
    float gap = stone.x + 0.03 * lumps(uv, ivec2(30));
    float tone = 0.44 + 0.16 * stone.y + 0.16 * dot(stone.zw, LIGHT) + 0.05 * lumps(uv, ivec2(23)) + 0.05 * lumps(uv, ivec2(80));
    return mix(0.26, tone, smoothstep(0.02, 0.1, gap));
}

// Tufts: each a little lighter at its tip
float leaves(vec2 uv) {
    vec4 big = stones(uv + 0.02 * vec2(lumps(uv, ivec2(12)), lumps(uv + 0.5, ivec2(12))), 9);
    vec4 small = stones(uv + 0.37, 21);
    float tone = 0.5 + 0.2 * dot(big.zw, LIGHT) + 0.14 * dot(small.zw, LIGHT) + 0.08 * (big.y - 0.5) + 0.1 * (small.y - 0.5);
    return tone - 0.13 * (1.0 - smoothstep(0.0, 0.12, big.x));
}

// Raised lozenges, turned this way and that
float tread(vec2 uv) {
    vec2 p = uv * 6.0;
    ivec2 cell = ivec2(floor(p));
    vec2 f = fract(p) - 0.5;
    f = vec2(f.x + f.y, f.y - f.x) * 0.7071;
    if ((cell.x + cell.y) % 2 == 0) f = f.yx;
    float off = length(vec2(f.x * 0.36, f.y)) - 0.12;
    float tone = 0.48 + 0.035 * lumps(uv, ivec2(4, 90)) + 0.02 * lumps(uv, ivec2(7));
    tone -= 0.12 * (1.0 - smoothstep(0.0, 0.09, off));
    return mix(tone, 0.6 + 0.2 * f.y / 0.12 * (LIGHT.x + LIGHT.y), 1.0 - smoothstep(-0.02, 0.01, off));
}

// Asphalt, sand, snow and crumb
float grit(vec2 uv) {
    vec4 grit = stones(uv, 40);
    float tone = 0.5 + 0.09 * lumps(uv, ivec2(6)) + 0.06 * lumps(uv, ivec2(19)) + 0.05 * lumps(uv, ivec2(120));
    float dot_here = 1.0 - smoothstep(0.12, 0.3, length(grit.zw));
    return tone + dot_here * (step(0.8, grit.y) * 0.16 - step(grit.y, 0.24) * 0.17);
}

// Moulded plastic that people slide on: rows of low dots for grip, a few scuffs that run down it and a seam along both
// edges
float moulded(vec2 uv) {
    vec2 p = uv * vec2(8.0);
    p.y += 0.5 * mod(floor(p.x), 2.0);
    p = fract(p) - 0.5;
    float r = length(p), off = min(uv.x, 1.0 - uv.x);
    float tone = 0.5 + 0.016 * lumps(uv, ivec2(128)) + 0.022 * lumps(uv, ivec2(5, 3));
    tone += 0.075 * bevel(r - 0.17, p / max(r, 0.001), 0.07) * step(0.04, off);
    float scratch = smoothstep(0.8, 0.97, lumps(uv + vec2(0.01 * lumps(uv, ivec2(4)), 0.0), ivec2(46, 3)));
    tone += 0.045 * scratch * (0.5 + 0.5 * lumps(uv + 0.3, ivec2(7)));
    return tone - 0.09 * (1.0 - smoothstep(0.004, 0.012, off)) + 0.05 * (smoothstep(0.006, 0.012, off) - smoothstep(0.012, 0.024, off));
}

void main() {
    vec2 uv = gl_FragCoord.xy / 256.0;
    float tone = uTile == 0 ? grain(uv)
        : uTile == 1 ? studs(uv)
        : uTile == 2 ? bricks(uv)
        : uTile == 3 ? concrete(uv)
        : uTile == 4 ? planks(uv)
        : uTile == 5 ? cobbles(uv)
        : uTile == 6 ? leaves(uv)
        : uTile == 7 ? tread(uv)
        : uTile == 8 ? grit(uv)
        : moulded(uv);
    color = vec4(tone, 0.0, 0.0, 1.0);
}
