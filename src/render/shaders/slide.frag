in vec3 vToEye;
in vec3 vNormal;
in vec3 vAlong;
in vec3 vMap;
in vec4 vColor;
in vec4 vFog;
in vec2 vFlow;
in vec2 vWake;
out vec4 color;

void main() {
    vec3 n = normalize(vNormal), toEye = normalize(vToEye);
    vec3 along = normalize(vAlong), across = cross(along, n);
    float wet = vColor.a;

    // The same tiling noise at three sizes and speeds, drawn out along the flow. Mipmaps calm it far away
    vec4 swell = texture(uNoise, vec2(vFlow.x * 0.11, vFlow.y * 0.04 - uRush.x));
    vec2 bend = (swell.yz - 0.5) * 0.12;
    vec4 ripple = texture(uNoise, vec2(vFlow.x * 0.27 + 0.4, vFlow.y * 0.073 - uRush.y) + bend);
    vec4 streak = texture(uNoise, vec2(vFlow.x * 0.5 + 0.2, vFlow.y * 0.035 - uRush.z) + bend);

    vec2 slope = ((swell.yz - 0.5) * 0.7 + (ripple.yz - 0.5) * 0.9 + vec2(streak.y - 0.5, 0.0) * 0.6) * wet;
    n = normalize(n - (across * slope.x + along * slope.y * 0.5) * 0.7);

    float shadow = shaded(vMap);
    float web = min(ripple.a, swell.a * 0.6 + 0.4);
    vec3 c = lit(vColor.rgb * (1.0 + wet * (web * 0.9 - 0.12)), n, shadow);

    // Foam: long soft streaks, thicker where the sheet of water thins out at its edges and where the rider cuts it
    float thin = wet * (1.0 - wet) * 4.0;
    float reach = 0.5 + vWake.y * 0.13;
    float arm = (abs(vWake.x) - reach) * 3.2;
    float cut = (exp(-arm * arm) + 0.5 * (1.0 - smoothstep(0.0, reach, abs(vWake.x))))
        * smoothstep(-0.8, 0.4, vWake.y) * exp(-max(vWake.y, 0.0) * 0.16) * uWake.w;
    float grain = streak.x * 0.65 + ripple.x * 0.35;
    float foam = smoothstep(0.66, 0.86, grain + thin * 0.2 + cut * 0.42 + (swell.x - 0.5) * 0.25) * wet;
    foam = min(foam * (0.55 + 0.45 * ripple.x), 1.0);
    c = mix(c, (uAmbientUp.rgb + uSunColor.rgb * (0.25 + 0.4 * shadow)), foam * 0.85);

    float edge = 1.0 - max(dot(n, toEye), 0.0);
    edge *= edge;
    vec3 bounce = reflect(-toEye, n);
    c += sky(vec3(bounce.x, abs(bounce.y), bounce.z)) * ((0.02 + 0.3 * edge * edge) * (0.25 + 0.75 * wet));
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    glint *= glint;
    glint *= glint;
    glint *= glint;
    c += uSunColor.rgb * (glint * 0.12 + pow(glint, 14.0) * 1.1 * wet) * shadow;
    color = finish(c, vFog);
}
