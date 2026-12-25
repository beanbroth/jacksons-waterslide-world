uniform vec3 uEye;
uniform vec3 uSun;
uniform vec3 uSunColor;
uniform vec3 uSkyColor;
uniform vec3 uGroundColor;
uniform vec4 uFog;
uniform float uTime;

vec3 lit(vec3 albedo, vec3 n, vec3 toEye, float gloss, float glow) {
    float sun = max(dot(n, uSun), 0.0);
    vec3 ambient = mix(uGroundColor, uSkyColor, n.y * 0.5 + 0.5);
    float shine = pow(max(dot(n, normalize(uSun + toEye)), 0.0), mix(8.0, 64.0, gloss)) * gloss;
    float rim = pow(1.0 - max(dot(n, toEye), 0.0), 3.0) * 0.25;
    return albedo * (uSunColor * sun * 1.1 + ambient * 0.75 + glow * 1.5) + uSunColor * shine * 0.6 + uSkyColor * rim;
}

vec4 finish(vec3 color, float far) {
    float fog = 1.0 - exp(-far * uFog.a);
    return vec4(sqrt(clamp(mix(color, uFog.rgb, fog * fog), 0.0, 1.0)), 1.0);
}
