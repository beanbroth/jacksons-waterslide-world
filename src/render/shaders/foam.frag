in highp vec2 vUv;
in vec4 vLook;
in vec4 vFog;
out vec4 color;

// 1 inside, 0 outside, with an edge one pixel wide
float cut(float inside) {
    return clamp(inside / max(fwidth(inside), 1e-4) + 0.5, 0.0, 1.0);
}

// Flat white and pale blue with hard edges, as cartoons draw foam. Kinds mirror FoamKind in ../foam.rs
void main() {
    float age = vLook.x, strength = vLook.y, seed = vLook.w;
    float body, crest;
    if (vLook.z < 0.5) {
        float side = abs(vUv.x);
        float lumps = texture(uNoise, vec2(vUv.x * 0.21 + seed, vUv.y * 0.1)).x;
        float web = texture(uNoise, vec2(vUv.x * 0.16 + seed, vUv.y * 0.08)).a;
        // Two arms that thin out, and break into dashes where the noise is low
        float off = abs(side - 0.82 + (lumps - 0.5) * 0.18);
        float wide = 0.058 * strength * (1.0 - age * age) * clamp((lumps + 0.75 - age * 1.3) * 3.0, 0.0, 1.0);
        float there = smoothstep(0.01, 0.03, wide);
        crest = cut(wide - off) * there;
        body = cut(wide * 1.7 - off) * there;
        // A few threads of foam between them, right behind the rider
        float thread = cut(web - 0.78 - age * 0.9) * cut(0.72 - side) * strength;
        body = max(body, thread * 0.9);
    } else {
        float lumps = texture(uNoise, vec2(vUv.x * 0.5 - uRush.z * 2.0, vUv.y * 0.12 + seed)).x;
        float streak = texture(uNoise, vec2(vUv.x * 0.8 - uRush.z * 2.0, vUv.y * 0.1 + seed)).a;
        float top = (0.7 + (lumps - 0.5) * 1.5) * strength;
        body = cut(top - vUv.y) * smoothstep(0.02, 0.1, strength);
        crest = body * max(max(cut(vUv.y - top + 0.24), cut(0.1 - vUv.y)), cut(streak - 0.8));
        body *= 0.9;
    }
    vec3 white = uAmbientUp.rgb * 0.8 + uSunColor.rgb * 0.7;
    white = mix(vec3(dot(white, vec3(0.2, 0.6, 0.2))), white, 0.35);
    float a = max(body, crest);
    color = vec4(finish(white * mix(vec3(0.42, 0.8, 1.0), vec3(1.0), crest), vFog).rgb * a, a);
}
