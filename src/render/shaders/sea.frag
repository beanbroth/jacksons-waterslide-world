in highp vec3 vPos;
in highp vec3 vMap;
out vec4 color;

void main() {
    if (holed(vPos.xz)) discard;
    highp vec3 offset = vPos - uEye.xyz;
    highp float far = length(offset);
    vec3 look = offset / far;
    vec4 broad = texture(uNoise, vPos.xz * 0.0045 + uSwell.xy);
    vec4 fine = texture(uNoise, vPos.zx * 0.021 + broad.yz * 0.05 + uSwell.zw);
    // Low down the big pattern spreads out into nothing, so a finer one joins it
    vec4 near = uEye.y < 70.0 ? texture(uNoise, vPos.xz * 0.09 - uSwell.zw * 3.0 + fine.yz * 0.1) : vec4(0.5, 0.5, 0.5, 0.0);
    vec2 slope = (near.yz - 0.5) * 0.4 + (broad.yz - 0.5) * 0.35 + (fine.yz - 0.5) * 0.5;
    vec3 n = normalize(vec3(-slope.x, 1.0, -slope.y));

    float shallow = 0.0, rings = 0.0;
    if (uLagoon.w > 0.0) {
        highp float d = distance(vPos.xz, uLagoon.xz) / uLagoon.w + (broad.x - 0.5) * 0.5;
        shallow = 1.0 - smoothstep(1.0, 3.2, d);
        highp float wave = sin(d * 9.0 - uEye.w * 12.0 + fine.x * 1.5);
        rings = smoothstep(0.75, 1.0, wave) * smoothstep(0.9, 1.1, d) * (1.0 - smoothstep(1.6, 3.4, d));
    }
    float patches = smoothstep(0.35, 0.75, broad.x);
    vec3 water = mix(uSea.rgb, uShallows.rgb, max(shallow, patches * 0.3));
    float crest = smoothstep(0.55, 0.9, fine.a * (0.4 + broad.x));
    water += uShallows.rgb * (crest * 0.35 + (fine.x - 0.5) * 0.3 + near.a * near.a * 0.16) + rings * 0.35;
    float shadow = shaded(vMap);
    water *= 0.7 + 0.3 * shadow;

    float edge = 1.0 - max(dot(-look, n), 0.0);
    edge *= edge;
    vec3 bounce = reflect(look, n);
    water = mix(water, sky(vec3(bounce.x, abs(bounce.y), bounce.z)), edge * edge * 0.6);
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    water += uSunColor.rgb * (pow(glint, 90.0) * 0.9 * shadow);
    color = finish(water, vec4(sky(vec3(look.x, 0.0, look.z)), haze(far * 0.7)));
}
