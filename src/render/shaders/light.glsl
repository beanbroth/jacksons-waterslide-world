uniform mediump sampler2DShadow uShadowMap;
uniform mediump sampler2D uNoise;
// Greys that multiply a paint, one material a layer, see tiles.frag
uniform mediump sampler2DArray uTiles;

float shaded(highp vec3 at) {
    vec2 edge = abs(at.xy - 0.5);
    float inside = (1.0 - smoothstep(0.4, 0.5, max(edge.x, edge.y))) * uSun.w;
    if (inside <= 0.0) return 1.0;
    float light;
    if (uMap.y > 0.5) {
        highp vec2 a = vec2(0.4, 1.0) * uMap.x, b = vec2(1.0, -0.4) * uMap.x;
        light = 0.25 * (textureLod(uShadowMap, at + vec3(a, 0.0), 0.0) + textureLod(uShadowMap, at - vec3(a, 0.0), 0.0)
            + textureLod(uShadowMap, at + vec3(b, 0.0), 0.0) + textureLod(uShadowMap, at - vec3(b, 0.0), 0.0));
    } else {
        light = textureLod(uShadowMap, at, 0.0);
    }
    return mix(1.0, light, inside);
}

// Sunlight that wraps a little past the edge, with the shade under it kept rich: white plastic greys, coloured
// plastic deepens
vec3 lit(vec3 albedo, vec3 n, float shadow) {
    float facing = dot(n, uSun.xyz);
    float direct = max(facing, 0.0);
    float wrap = max(facing * 0.62 + 0.38, 0.0) - direct;
    float sun = direct * shadow + wrap * (0.4 + 0.6 * shadow);
    vec3 ambient = mix(uAmbientDown.rgb, uAmbientUp.rgb, n.y * 0.5 + 0.5);
    return albedo * ((0.45 + 0.55 * albedo) * ambient + uSunColor.rgb * (sun * 0.66));
}

// Keeps colours as picked up to a bright surface, then rolls off
vec4 finish(vec3 color, vec4 fog) {
    color = min(mix(color, fog.rgb, fog.a), 1.35);
    vec3 over = max(color - 0.65, 0.0);
    return vec4(sqrt(color - over * over * 0.714), 1.0);
}
