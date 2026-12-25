in highp vec3 vToEye;
in vec3 vNormal;
in vec3 vAlong;
in highp vec3 vMap;
in vec4 vFog;
in highp vec2 vFlow;
in highp vec4 vState;
out vec4 color;

// In linear light, as the other shaders' colours are once squared
const vec3 DEEP = vec3(0.004, 0.13, 0.78);
const vec3 BLUE = vec3(0.012, 0.31, 0.95);
const vec3 PALE = vec3(0.12, 0.66, 1.0);

// A hard edge one pixel soft, and never harder than `soft`
float cut(float at, float value, float soft) {
    float edge = max(fwidth(value), soft);
    return smoothstep(at - edge, at + edge, value);
}

void main() {
    highp float far = length(vToEye);
    vec3 toEye = vToEye / far, n = normalize(vNormal);
    vec3 along = normalize(vAlong), across = cross(along, n);
    float crest = vState.y, fall = vState.z, froth = vState.w;

    // One tiling noise four times: slow rolling hills that bend the rest, a net drawn out into flow lines, quick streaks,
    // and round bubbles for the foam
    vec4 hills = texture(uNoise, vec2(vFlow.x * 0.11, vFlow.y * 0.024 - uRush.x));
    highp vec2 bent = vFlow + (hills.yz - 0.5) * vec2(1.4, 5.0);
    vec4 net = texture(uNoise, vec2(bent.x * 0.16, bent.y * 0.034 - uRush.y));
    vec4 fast = texture(uNoise, vec2(bent.x * 0.5, bent.y * 0.042 - uRush.z));
    vec4 bubbles = texture(uNoise, vec2(bent.x * 0.34, vFlow.y * 0.11 - uRush.y * 3.0));
    // The net is brightest along lines thinner than a pixel, which would come out dotted
    net.a = min(net.a, 0.75);
    bubbles.a = min(bubbles.a, 0.8);
    float calm = 1.0 - smoothstep(30.0, 140.0, far);

    float shore = vState.x + (bubbles.x - 0.5) * 0.3 + (hills.x - 0.5) * 0.3;
    float water = cut(0.0, shore, 0.02);

    // Toy blue: deep in the middle, pale at the banks, in patches that roll down with the flow
    vec3 c = mix(PALE, BLUE, smoothstep(0.1, 0.9, shore));
    c = mix(c, DEEP, smoothstep(0.6, 1.9, shore) * 0.55);
    float patches = cut(0.55, hills.x + (net.x - 0.5) * 0.25, 0.03);
    c = mix(c, PALE, patches * 0.3);
    float lines = cut(0.62, net.a, 0.08) * calm;
    c = mix(c, PALE, lines * 0.6);
    c = mix(c, PALE, crest * 0.35);

    vec2 slope = (hills.yz - 0.5) * vec2(0.5, 0.35) + (net.yz - 0.5) * vec2(0.6, 0.3) + (fast.yz - 0.5) * vec2(0.45, 0.12);
    n = normalize(n - across * slope.x - along * slope.y);
    float shadow = shaded(vMap) * smoothstep(0.0, 0.25, dot(normalize(vNormal), uSun.xyz));
    c = lit(c, n, shadow) + c * 0.22;

    // Foam: a solid line at the bank that breaks up into bubbles further in, most where a bend throws the water, and
    // white streaks
    float reach = 0.5 + crest * 0.9;
    float bank = cut(0.5, 1.1 - shore / reach + (bubbles.a - 0.6) * 0.7 * smoothstep(0.05, 0.3, shore), 0.03);
    float run = fast.x * 0.62 + net.a * 0.32 + crest * 0.1 + fall * 0.35;
    float streak = cut(0.75, run, 0.025) * (0.45 + 0.55 * calm);
    float splash = cut(0.72, froth * 1.3 + (bubbles.a - 0.4) * 0.75, 0.03);
    float foam = max(max(bank, streak), splash);
    vec3 white = uAmbientUp.rgb * 0.95 + uSunColor.rgb * (0.25 + 0.4 * shadow);
    white = mix(vec3(dot(white, vec3(0.2, 0.6, 0.2))), white, 0.4) * mix(vec3(0.62, 0.86, 1.1), vec3(1.0), shadow);
    // Two flat tones, as a cartoon paints it
    white *= mix(vec3(0.5, 0.79, 0.98), vec3(1.0), cut(0.47, bubbles.x + shore * 0.05, 0.03));
    c = mix(c, white, foam * 0.95);

    // Sky on it at a glance, and the sun in hard little sparks
    float edge = 1.0 - max(dot(n, toEye), 0.0);
    edge *= edge;
    vec3 bounce = reflect(-toEye, n);
    // Half of it stays blue, or a pink evening turns the water purple
    c += mix(sky(vec3(bounce.x, abs(bounce.y), bounce.z)), PALE, 0.6) * (edge * edge * 0.35 * (1.0 - foam));
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    glint *= glint;
    glint *= glint;
    glint *= glint;
    c += uSunColor.rgb * ((glint * 0.12 + smoothstep(0.55, 0.75, glint * glint) * 0.9) * shadow * (1.0 - foam));

    // Thin at the very edge, and torn to ribbons as it falls
    float seen = water * mix(0.8, 0.97, max(smoothstep(0.1, 0.6, shore), foam));
    seen *= 1.0 - cut(1.08 - fall * 1.1, fast.x * 0.5 + net.x * 0.3 + hills.x * 0.3, 0.05);
    // Beside it the plastic is damp: a dark gloss that fades out
    float damp = smoothstep(-0.45, -0.05, vState.x) * (1.0 - water) * max(1.0 - fall * 40.0, 0.0) * 0.3 * calm;
    color = finish(c, vFog);
    color = vec4(color.rgb * seen, seen + damp * (1.0 - seen));
}
