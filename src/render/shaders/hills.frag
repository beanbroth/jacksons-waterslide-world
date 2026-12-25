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
    float mottle = (broad.x - 0.5) * 0.5 + (fine.x - 0.5) * 0.35;
    vec3 ground = vColor.rgb * (1.0 + mottle * vColor.a);
    vec3 albedo = mix(ground, vPath.rgb * (1.0 + (fine.x - 0.5) * 0.12) * (1.0 - edge * 0.25), path);
    vec2 slope = (fine.yz - 0.5) * 0.5 * (1.0 - path);
    vec3 n = normalize(vNormal + vec3(slope.x, 0.0, slope.y));
    color = finish(lit(albedo, n, shaded(vMap)), vFog);
}
