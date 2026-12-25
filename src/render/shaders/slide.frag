in vec3 vPos;
in vec3 vNormal;
in vec2 vFlow;
in vec4 vColor;
out vec4 color;

void main() {
    vec3 toEye = uEye - vPos;
    float far = length(toEye);
    vec3 albedo = vColor.rgb * vColor.rgb;
    float streak = sin(vFlow.x * 5.0 + sin(vFlow.y * 0.35 - uTime * 6.0) * 1.5) * sin(vFlow.y * 0.8 - uTime * 14.0 + vFlow.x);
    albedo = mix(albedo, vec3(0.8, 0.95, 1.0), smoothstep(0.75, 0.95, streak) * 0.6 * vColor.a);
    color = finish(lit(albedo, normalize(vNormal), toEye / far, mix(0.3, 0.9, vColor.a), 0.0), far);
}
