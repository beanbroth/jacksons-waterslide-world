// Four clouds, each a heap of balls on a flat base. rg: which way the surface faces, b: height up the cloud, a: cover
precision highp float;
out vec4 color;

float hash(float n) {
    return fract(sin(n * 12.9898) * 43758.5453);
}

void main() {
    vec2 at = gl_FragCoord.xy / vec2(512.0, 256.0);
    vec2 tile = floor(at);
    vec2 p = (fract(at) * 2.0 - 1.0) * vec2(2.0, 1.0);
    float seed = tile.x + tile.y * 2.0 + 1.0;
    const float BASE = -0.55;
    vec3 sum = vec3(0.0);
    float weight = 0.0, cover = 0.0;
    for (int i = 0; i < 15; i++) {
        float k = float(i), t = (k + 0.5) / 15.0 * 2.0 - 1.0;
        float x = t * 1.35 + (hash(seed * 31.0 + k) - 0.5) * 0.2;
        float hump = 1.0 - t * t;
        float r = mix(0.16, 0.46, hump) * (0.75 + 0.45 * hash(seed * 57.0 + k));
        float y = BASE + r * 0.55 + hump * 0.5 * hash(seed * 83.0 + k);
        vec2 d = p - vec2(x, y);
        float inside = 1.0 - dot(d, d) / (r * r);
        cover = max(cover, smoothstep(0.0, 0.09, inside));
        if (inside > 0.0) {
            float z = sqrt(inside) * r + hash(seed * 11.0 + k) * 0.12;
            float w = exp(z * 26.0);
            sum += vec3(d / r, z) * w;
            weight += w;
        }
    }
    cover *= smoothstep(BASE - 0.02, BASE + 0.16, p.y);
    vec2 face = weight > 0.0 ? sum.xy / weight : vec2(0.0, 0.3);
    color = vec4(face * 0.5 + 0.5, clamp((p.y - BASE) / 1.3, 0.0, 1.0), cover);
}
