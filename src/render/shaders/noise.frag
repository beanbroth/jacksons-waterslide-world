// Tiles. r: smooth hills, gb: their slope, a: a web of bright lines like light through ripples
precision highp float;
out vec4 color;

vec2 hash(ivec2 cell, int period) {
    cell = (cell % period + period) % period;
    uint n = uint(cell.x + period * 7) * 1597334677u ^ uint(cell.y + period * 13) * 3812015801u;
    n = (n ^ (n >> 15)) * 2246822519u;
    n = (n ^ (n >> 13)) * 3266489917u;
    n ^= n >> 16;
    return vec2(n & 0xffffu, n >> 16) / 65535.0;
}

float knob(ivec2 cell, vec2 off, int period) {
    vec2 turn = hash(cell, period) * 6.2831853;
    return dot(vec2(cos(turn.x), sin(turn.x)), off);
}

float waves(vec2 uv, int period) {
    vec2 p = uv * float(period), f = fract(p);
    ivec2 c = ivec2(floor(p));
    vec2 t = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float low = mix(knob(c, f, period), knob(c + ivec2(1, 0), f - vec2(1.0, 0.0), period), t.x);
    float high = mix(knob(c + ivec2(0, 1), f - vec2(0.0, 1.0), period), knob(c + ivec2(1, 1), f - vec2(1.0, 1.0), period), t.x);
    return mix(low, high, t.y);
}

float hills(vec2 uv) {
    return waves(uv, 4) * 0.55 + waves(uv, 8) * 0.3 + waves(uv, 16) * 0.15;
}

float web(vec2 uv) {
    vec2 p = uv * 7.0 + vec2(waves(uv, 5), waves(uv + 0.5, 5)) * 0.9;
    ivec2 c = ivec2(floor(p));
    float first = 8.0, second = 8.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        ivec2 at = c + ivec2(x, y);
        float d = length(vec2(at) + 0.15 + 0.7 * hash(at, 7) - p);
        if (d < first) { second = first; first = d; } else second = min(second, d);
    }
    return 1.0 - smoothstep(0.0, 0.55, second - first);
}

void main() {
    vec2 uv = gl_FragCoord.xy / 256.0;
    float h = hills(uv), e = 0.5 / 256.0;
    vec2 slope = vec2(hills(uv + vec2(e, 0.0)) - h, hills(uv + vec2(0.0, e)) - h) / e;
    color = vec4(h * 1.1 + 0.5, slope * 0.11 + 0.5, web(uv));
}
