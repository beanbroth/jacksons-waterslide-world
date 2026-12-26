in highp vec3 vPos;
in vec3 vNormal;
in vec4 vColor;
// a: how far inside the path, half way is its edge
in highp vec4 vPath;
in highp vec3 vMap;
in vec4 vFog;
out vec4 color;

void main() {
    if (holed(vPos.xz)) discard;
    vec4 broad = texture(uNoise, vPos.xz * 0.006);
    vec4 fine = texture(uNoise, vPos.zx * 0.045);
    highp float inside = (vPath.a - 0.5) + (fine.x - 0.5) * 0.02;
    highp float soft = max(fwidth(vPath.a), 0.004);
    float path = smoothstep(-soft, soft, inside);
    float edge = path * (1.0 - smoothstep(0.02, 0.02 + soft * 2.0, inside));
    float grit = 0.55 + 0.9 * texture(uTiles, vec3(vPos.xz * 0.3, 8.0)).r;
    float mottle = (broad.x - 0.5) * 0.5 + (fine.x - 0.5) * 0.35;
    vec3 ground = vColor.rgb * (1.0 + mottle * vColor.a);
    vec3 albedo = mix(ground, vPath.rgb * (1.0 + (fine.x - 0.5) * 0.12) * (1.0 - edge * 0.25), path);
    vec2 slope = (fine.yz - 0.5) * 0.5 * (1.0 - path);
    vec3 n = normalize(vNormal + vec3(slope.x, 0.0, slope.y));
    // A path bluer than it is red is a pond
    float pond = path * step(vPath.r * 1.4, vPath.b);
    float shadow = shaded(vMap);
    if (pond > 0.0) {
        vec4 ripple = texture(uNoise, vPos.xz * 0.05 + uSwell.zw * 2.0);
        vec3 water = vPath.rgb * (0.85 + 0.5 * ripple.x) + smoothstep(0.62, 0.8, ripple.a) * 0.12;
        water += 0.45 * (1.0 - smoothstep(0.02, 0.05, inside + (ripple.x - 0.5) * 0.03));
        albedo = mix(albedo, water, pond);
        n = normalize(mix(n, vec3((ripple.y - 0.5) * 0.3, 1.0, (ripple.z - 0.5) * 0.3), pond));
    }
    color = finish(lit(albedo * mix(grit, 1.0, pond), n, shadow), vFog);
}
