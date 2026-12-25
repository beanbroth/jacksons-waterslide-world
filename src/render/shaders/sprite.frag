in vec2 vUv;
in vec4 vColor;
in vec4 vFog;
flat in int vShape;
flat in float vLong;
flat in float vSpin;
out vec4 color;

// Mirrors SpriteShape in ../queue.rs. Stretched shapes keep round ends: `d` is the distance from a line, not a point
void main() {
    vec2 at = vec2(vUv.x, sign(vUv.y) * max(abs(vUv.y) - vLong, 0.0));
    float d = length(at), t = vUv.y / (1.0 + vLong);
    float soft = fwidth(d) + 0.02;
    vec3 c = vColor.rgb;
    float a = 0.0, solid = 1.0;
    if (vShape == 0) {
        float thin = 1.0 - 0.45 * smoothstep(-0.2, 1.0, -t) * step(0.2, vLong);
        d /= thin;
        a = 1.0 - smoothstep(1.0 - soft, 1.0, d);
        float rim = smoothstep(0.35, 1.0, d);
        c = mix(c * 0.8 + 0.12, c * 0.55 + 0.45, rim);
        c += smoothstep(0.36, 0.2, length(vec2(vUv.x, vUv.y - vLong) - vec2(-0.32, 0.36))) * 0.9;
        a *= 0.55 + 0.45 * rim;
    } else if (vShape == 1) {
        float lumps = texture(uNoise, vUv * 0.22 + vSpin * 0.05).x;
        float edge = d + (lumps - 0.5) * 0.9;
        a = 1.0 - smoothstep(0.45, 0.85, edge);
        c *= 0.86 + 0.2 * lumps + 0.1 * at.y;
    } else if (vShape == 2) {
        float ring = abs(d - 0.78);
        a = 1.0 - smoothstep(0.06, 0.2, ring);
        a = max(a, 0.35 * (1.0 - smoothstep(0.03, 0.1, abs(d - 0.48))));
    } else if (vShape == 3) {
        float turn = atan(vUv.x, vUv.y);
        float fifth = 1.2566371;
        turn = abs(mod(turn + fifth * 0.5, fifth) - fifth * 0.5);
        vec2 p = d * vec2(sin(turn), cos(turn));
        float point = dot(p - vec2(0.0, 0.9), vec2(0.809, 0.588)) ;
        a = 1.0 - smoothstep(-soft, 0.0, point);
        c = mix(c * 1.12 + 0.06, c * 0.8, smoothstep(-0.35, -0.05, point));
    } else if (vShape == 4) {
        float fall = max(1.0 - d, 0.0);
        a = fall * fall * (0.6 + 0.8 * fall * fall);
        c += pow(fall, 6.0) * 0.5;
        solid = 0.0;
    } else if (vShape == 5) {
        float flip = cos(vSpin * 1.7);
        vec2 box = abs(vec2(vUv.x / max(abs(flip), 0.12), vUv.y)) - vec2(0.55, 0.8);
        a = 1.0 - smoothstep(-soft, 0.0, max(box.x, box.y));
        c *= 0.78 + 0.35 * abs(flip) + 0.3 * smoothstep(0.85, 1.0, abs(flip));
    } else {
        a = (1.0 - smoothstep(0.1, 1.0, d)) * smoothstep(-1.0, 0.7, t);
        solid = 0.35;
    }
    a *= vColor.a;
    color = vec4(finish(c, vFog).rgb * a, a * solid);
    if (vShape == 4) color.rgb *= 1.0 - vFog.a;
}
