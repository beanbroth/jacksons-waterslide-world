precision highp float;
in vec3 vDir;
out vec4 color;

void main() {
    vec3 dir = normalize(vDir);
    vec3 c = sky(dir);
    float sun = dot(dir, uSun.xyz);
    if (sun > 0.9) {
        float night = uSunColor.w;
        float glow = smoothstep(0.9, 1.0, sun);
        c += uSunColor.rgb * (glow * glow * mix(0.2, 0.1, night));
        vec3 side = normalize(cross(vec3(0.0, 1.0, 0.0), uSun.xyz));
        vec2 at = vec2(dot(dir, side), dot(dir, cross(uSun.xyz, side))) * 14.0;
        float disc = 1.0 - smoothstep(0.94, 1.0, length(at));
        float pits = smoothstep(0.26, 0.2, length(at - vec2(0.3, 0.35))) + smoothstep(0.17, 0.12, length(at - vec2(-0.35, -0.05)))
            + smoothstep(0.32, 0.26, length(at - vec2(0.2, -0.4))) + smoothstep(0.12, 0.08, length(at - vec2(-0.3, 0.5)));
        vec3 moon = vec3(1.0, 0.97, 0.86) * (1.0 - 0.16 * pits) * (0.85 + 0.25 * dot(at, vec2(0.5, 0.6)));
        c = mix(c, mix(uSunColor.rgb * 1.6, moon, night), disc);
    }
    color = finish(c, vec4(0.0));
}
