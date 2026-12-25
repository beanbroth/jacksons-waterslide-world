vec3 sky(vec3 dir) {
    float fall = 1.0 - clamp(dir.y * 1.1, 0.0, 1.0);
    fall *= fall;
    float near = max(dot(dir, uSun.xyz), 0.0);
    near *= near;
    near *= near;
    return mix(uSky.rgb, uHorizon.rgb, fall * fall) + uSunColor.rgb * (near * near * 0.14);
}

float haze(float far) {
    float fog = 1.0 - exp(-far * uHorizon.w);
    return fog * fog;
}

// The colour of the sky behind a thing and how much of it hides that thing
vec4 fogged(vec3 pos) {
    vec3 offset = pos - uEye.xyz;
    float far = length(offset);
    return vec4(sky(offset / max(far, 0.001)), haze(far));
}

// Pushed off the surface so it does not shade itself
vec3 mapped(vec3 pos, vec3 normal) {
    return (uShadow * vec4(pos + normal * 0.07 + uSun.xyz * 0.03, 1.0)).xyz;
}
