in vec2 vUv;
in vec4 vColor;
flat in int vShape;
out vec4 color;

float heart(vec2 p) {
    p = vec2(abs(p.x), p.y * 1.05 + 0.15 - sqrt(abs(p.x)) * 0.55);
    return smoothstep(0.8, 0.7, length(p));
}

float flake(vec2 p) {
    float turn = mod(atan(p.y, p.x) + 0.5236, 1.0472) - 0.5236;
    vec2 arm = length(p) * vec2(cos(turn), abs(sin(turn)));
    float bar = step(arm.x, 0.95) * smoothstep(0.12, 0.06, arm.y);
    return max(bar, smoothstep(0.1, 0.05, abs(arm.x - arm.y * 0.6 - 0.55)) * step(arm.y, 0.25));
}

float flame(vec2 p) {
    p.y = p.y * 0.95 + 0.2;
    return length(vec2(p.x * mix(1.2, 3.6, smoothstep(-0.1, 1.1, p.y)), p.y)) / 0.8;
}

void main() {
    float d = length(vUv);
    float a;
    if (vShape == 2) a = smoothstep(0.25, 0.1, abs(d - 0.75));
    else if (vShape == 4) a = pow(max(1.0 - d, 0.0), 2.0);
    else if (vShape == 5) a = step(max(abs(vUv.x), abs(vUv.y)), 0.8);
    else if (vShape == 7) a = heart(vUv);
    else if (vShape == 8) a = smoothstep(1.0, 0.9, d) * (0.2 + 0.8 * smoothstep(0.65, 0.9, d)) + smoothstep(0.25, 0.1, length(vUv - vec2(-0.35, 0.4)));
    else if (vShape == 9) a = flake(vUv);
    else if (vShape == 10) a = smoothstep(0.0, 0.35, 1.0 - sqrt(abs(vUv.x)) - sqrt(abs(vUv.y)));
    else if (vShape == 11) a = smoothstep(1.0, 0.8, flame(vUv));
    else a = smoothstep(1.0, 0.8, d);
    a = min(a, 1.0) * vColor.a;
    // Light adds up: glows and glints put colour down without hiding what is behind
    vec3 rgb = vShape == 11 ? mix(vec3(1.0, 0.97, 0.7), vColor.rgb, smoothstep(0.1, 0.75, flame(vUv))) : vColor.rgb;
    color = vec4(rgb * a, vShape == 4 || vShape == 10 ? 0.0 : a);
}
