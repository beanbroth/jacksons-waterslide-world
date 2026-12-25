uniform mediump sampler2D uClouds;
in highp vec2 vUv;
in vec3 vSun;
in vec3 vFog;
in float vLow;
out vec4 color;

void main() {
    vec4 puff = texture(uClouds, vUv);
    vec3 n = vec3(puff.xy * 2.0 - 1.0, 0.0);
    n.z = sqrt(max(1.0 - dot(n.xy, n.xy), 0.0));
    float light = clamp(dot(n, vSun) * 0.5 + 0.5, 0.0, 1.0) * 0.7 + puff.b * 0.4;
    vec3 shade = mix(vFog, uCloud.rgb, 0.45);
    vec3 c = mix(shade, uCloud.rgb * 1.08, smoothstep(0.2, 0.85, light));
    c = finish(mix(vFog, c, smoothstep(-0.02, 0.16, vLow)), vec4(0.0)).rgb;
    color = vec4(c, 1.0) * (puff.a * smoothstep(-0.01, 0.03, vLow));
}
