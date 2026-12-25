in highp vec3 vToEye;
in vec3 vNormal;
in vec3 vAlong;
in highp vec3 vMap;
in vec4 vColor;
in vec4 vFog;
in highp vec2 vFlow;
in highp vec2 vWake;
out vec4 color;

void main() {
    highp float far = length(vToEye);
    vec3 n = normalize(vNormal), toEye = vToEye / far;
    vec3 along = normalize(vAlong), across = cross(along, n);
    float wet = smoothstep(0.02, 0.5, vColor.a);

    // One tiling noise at three sizes and speeds, drawn out long down the flow. Mipmaps calm it far away
    vec4 sheet = texture(uNoise, vec2(vFlow.x * 0.09, vFlow.y * 0.03 - uRush.x));
    vec4 lines = texture(uNoise, vec2(vFlow.x * 0.55 + sheet.y * 0.18, vFlow.y * 0.021 - uRush.y));
    vec4 fast = texture(uNoise, vec2(vFlow.x * 1.4 + sheet.z * 0.16 + 0.3, vFlow.y * 0.05 - uRush.z));

    vec2 slope = (sheet.yz - 0.5) * 0.5 + (lines.yz - 0.5) * vec2(0.5, 0.2) + (fast.yz - 0.5) * vec2(0.3, 0.1);
    n = normalize(n - (across * slope.x + along * slope.y) * wet);

    float shadow = shaded(vMap);
    vec3 c = lit(vColor.rgb * (1.0 + wet * (lines.x - 0.45) * 0.4), n, shadow);

    // Foam: thin streaks that calm down far away, a soft band where the water thins out up the walls, and the wake
    float band = 1.0 - abs(vColor.a - 0.45 - (sheet.x - 0.5) * 0.5) * 4.0;
    float reach = 0.5 + vWake.y * 0.13;
    float arm = (abs(vWake.x) - reach) * 3.2;
    float cut = (exp(-arm * arm) + 0.5 * (1.0 - smoothstep(0.0, reach, abs(vWake.x))))
        * smoothstep(-0.8, 0.4, vWake.y) * exp(-max(vWake.y, 0.0) * 0.16) * uWake.w;
    float run = lines.x * 0.55 + fast.x * 0.45;
    float foam = smoothstep(0.58, 0.76, run + max(band, 0.0) * 0.12 + cut * 0.2) * (0.3 + 0.7 * smoothstep(0.3, 0.7, fast.x));
    foam *= wet * (1.0 - smoothstep(25.0, 110.0, far) * 0.65);
    vec3 white = uAmbientUp.rgb * 0.8 + uSunColor.rgb * (0.3 + 0.4 * shadow);
    white = mix(vec3(dot(white, vec3(0.2, 0.6, 0.2))), white, 0.35);
    c = mix(c, white, foam * 0.85);

    // The wet shine: pale sky at a glance, whitened so that it never turns the red purple
    float edge = 1.0 - max(dot(n, toEye), 0.0);
    edge *= edge;
    vec3 bounce = reflect(-toEye, n);
    vec3 above = mix(sky(vec3(bounce.x, abs(bounce.y), bounce.z)), uSunColor.rgb, 0.45);
    c += above * ((0.01 + 0.17 * edge * edge) * (0.25 + 0.75 * wet) * (0.6 + 0.4 * shadow));
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    glint *= glint;
    glint *= glint;
    glint *= glint;
    c += uSunColor.rgb * (glint * 0.1 + pow(glint, 12.0) * 1.1 * wet) * shadow;
    color = finish(c, vFog);
}
