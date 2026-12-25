in highp vec2 vUv;
in vec4 vColor;
in vec4 vFog;
flat in int vShape;
flat in highp float vLong;
flat in highp float vSpin;
out vec4 color;

float disc(vec2 p, float radius, float soft) {
    return 1.0 - smoothstep(radius - soft, radius, length(p));
}

float star(vec2 p) {
    const vec2 A = vec2(0.809017, -0.587785), B = vec2(-0.809017, -0.587785);
    p.x = abs(p.x);
    p -= 2.0 * max(dot(A, p), 0.0) * A;
    p -= 2.0 * max(dot(B, p), 0.0) * B;
    p.x = abs(p.x);
    p.y -= 0.88;
    vec2 side = 0.56 * vec2(-B.y, B.x) - vec2(0.0, 1.0);
    float h = clamp(dot(p, side) / dot(side, side), 0.0, 0.88);
    return length(p - side * h) * sign(p.y * side.x - p.x * side.y) - 0.07;
}

float heart(vec2 p) {
    p = vec2(abs(p.x), p.y * 1.05 + 0.15 - sqrt(abs(p.x)) * 0.55);
    return length(p) - 0.78;
}

float flake(vec2 p) {
    float turn = mod(atan(p.y, p.x) + 0.5236, 1.0472) - 0.5236;
    vec2 arm = length(p) * vec2(cos(turn), abs(sin(turn)));
    float twig = abs(arm.x - arm.y * 0.6 - 0.55) + step(0.25, arm.y);
    return min(max(arm.y - 0.09, arm.x - 0.95), twig - 0.08);
}

float flame(vec2 p) {
    p.y = p.y * 0.95 + 0.2;
    return length(vec2(p.x * mix(1.2, 3.6, smoothstep(-0.1, 1.1, p.y)), p.y)) / 0.8;
}

// Mirrors SpriteShape in ../queue.rs. Stretched shapes keep round ends: `d` is the distance from a line, not a point
void main() {
    highp vec2 at = vec2(vUv.x, sign(vUv.y) * max(abs(vUv.y) - vLong, 0.0));
    float d = length(at), t = vUv.y / (1.0 + vLong);
    float soft = min(fwidth(vUv.x) * 1.5, 0.5);
    vec3 c = vColor.rgb;
    float a = 0.0, solid = 1.0;
    if (vShape == 0) {
        // A fat bright head and a thin clear tail
        float narrow = 1.0 - 0.45 * smoothstep(0.6, -1.0, t) * step(0.2, vLong);
        d = length(vec2(at.x / narrow, at.y));
        a = 1.0 - smoothstep(1.0 - soft * 1.5, 1.0, d);
        float rim = smoothstep(0.2, 1.0, d);
        c = mix(c + 0.25, c * 0.8, rim) + (1.0 - smoothstep(0.5, 1.0, length(at - vec2(0.15, -0.35)))) * 0.25;
        c += disc(vec2(vUv.x, vUv.y - vLong) - vec2(-0.3, 0.35), 0.34, 0.16) * 1.2;
        a *= 0.72 + 0.28 * rim;
    } else if (vShape == 1) {
        float lumps = texture(uNoise, at * 0.16 + vSpin * 0.13 + vColor.b).x;
        a = 1.0 - smoothstep(0.35, 0.95, d + (lumps - 0.5) * 0.8);
        c *= 0.9 + 0.25 * (lumps - 0.3) + 0.12 * at.y;
    } else if (vShape == 2) {
        a = max(1.0 - smoothstep(0.03, 0.17, abs(d - 0.8)), 0.4 * (1.0 - smoothstep(0.02, 0.1, abs(d - 0.5))));
    } else if (vShape == 3) {
        float edge = star(vUv);
        a = 1.0 - smoothstep(-soft, 0.0, edge);
        c = c * (0.86 + 0.22 * vUv.y) + smoothstep(-0.06, -0.3, edge) * 0.2;
    } else if (vShape == 4) {
        float fall = max(1.0 - d, 0.0);
        a = fall * fall * (1.0 - 0.7 * abs(t) * step(0.2, vLong));
        c += a * a * 0.6;
        solid = 0.0;
    } else if (vShape == 5) {
        vec2 box = abs(vec2(vUv.x, t)) - 0.85;
        a = 1.0 - smoothstep(-soft, 0.0, max(box.x, box.y));
        c *= 0.75 + 0.4 * abs(cos(vSpin));
    } else if (vShape == 6) {
        a = (1.0 - smoothstep(0.0, 1.0, d)) * (1.0 - abs(t));
    } else if (vShape == 7) {
        float edge = heart(vUv);
        a = 1.0 - smoothstep(-soft, 0.0, edge);
        c += disc(vUv - vec2(-0.38, 0.32), 0.2, 0.12) * 0.6;
    } else if (vShape == 8) {
        a = (1.0 - smoothstep(0.96 - soft, 0.96, d)) * (0.16 + 0.7 * smoothstep(0.6, 0.95, d));
        a = max(a, disc(vUv - vec2(-0.38, 0.42), 0.24, 0.12));
    } else if (vShape == 9) {
        a = 1.0 - smoothstep(-0.05, 0.02, flake(vUv));
    } else if (vShape == 11) {
        float edge = flame(vUv);
        a = 1.0 - smoothstep(0.8, 1.0, edge);
        c = mix(vec3(1.1, 0.95, 0.5), c * 1.1, smoothstep(0.1, 0.75, edge));
    } else {
        a = smoothstep(0.0, 0.5, 1.0 - sqrt(abs(vUv.x)) - sqrt(abs(vUv.y)));
        solid = 0.0;
    }
    a *= vColor.a;
    if (solid == 0.0) a *= 1.0 - vFog.a;
    color = vec4(finish(c, solid == 0.0 ? vec4(0.0) : vFog).rgb * a, a * solid);
}
