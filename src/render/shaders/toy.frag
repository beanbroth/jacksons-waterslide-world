in highp vec3 vToEye;
in vec3 vNormal;
in vec3 vColor;
in highp vec3 vMap;
in vec2 vLook;
in vec4 vFog;
in highp vec3 vWall;
flat in int vFacade;
out vec4 color;

float hash(highp vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

// How much of a pixel a pane covers: `at` runs 0 to 1 over each cell. Under a pixel or two it settles on the average
float pane(highp vec2 at, vec2 low, vec2 high, highp vec2 pixel) {
    highp vec2 edge = clamp((at - low) / pixel + 0.5, 0.0, 1.0) * clamp((high - at) / pixel + 0.5, 0.0, 1.0);
    vec2 share = high - low;
    vec2 calm = smoothstep(vec2(0.4), vec2(1.0), pixel);
    vec2 cover = mix(edge, share, calm);
    return cover.x * cover.y;
}

struct Wall {
    vec3 color;
    float glass;
    float glow;
};

// Metres to a bay and to a floor of windows, brick piers and glass
const highp vec2 PUNCHED = vec2(3.0, 3.8);
const highp vec2 CURTAIN = vec2(1.9, 3.8);
const highp vec2 PIERS = vec2(2.6, 3.8);

// Mirrors FACADES in tools/models/pack.py. Windows and lights are drawn here, so that a building is a few boxes
Wall facade(vec3 wall) {
    highp vec2 wide = max(fwidth(vWall.xy), 1e-4);
    // Lamps are all on from dusk, and stand out against its light
    float night = min(uSunColor.w * 2.0, 1.0), bright = 1.6 - 1.1 * uSunColor.w, seed = vWall.z;
    if (vFacade <= 3) {
        highp vec2 size = vFacade == 1 ? PUNCHED : vFacade == 2 ? CURTAIN : PIERS;
        highp vec2 at = vWall.xy / size, cell = floor(at), in_cell = fract(at), pixel = wide / size;
        float pick = hash(cell + floor(seed * 61.0)), calm = smoothstep(0.5, 1.2, max(pixel.x, pixel.y));
        pick = mix(pick, 0.5, calm);
        vec3 sheen = mix(vec3(0.02, 0.07, 0.12), uSky.rgb * 0.5, 0.25 + 0.45 * pick);
        float lit = mix(step(0.42, hash(cell * 1.7 + seed)), 0.55, calm) * night;
        vec3 lamp = mix(vec3(1.0, 0.62, 0.2), vec3(0.75, 0.85, 1.0), step(0.8, pick));
        float glass, trim, shimmer = 0.0;
        if (vFacade == 1) {
            glass = pane(in_cell, vec2(0.24, 0.22), vec2(0.76, 0.8), pixel);
            trim = pane(in_cell, vec2(0.18, 0.12), vec2(0.82, 0.22), pixel) + pane(in_cell, vec2(0.18, 0.8), vec2(0.82, 0.88), pixel) * 0.7;
            float bar = pane(in_cell, vec2(0.24, 0.49), vec2(0.76, 0.53), pixel);
            wall = mix(wall, min(wall * 1.5 + 0.12, 1.0), trim);
            glass *= 1.0 - bar * 0.7;
        } else if (vFacade == 2) {
            glass = pane(in_cell, vec2(0.05, 0.0), vec2(0.95, 0.74), pixel);
            // Light frames, and the sky slanting across the panes
            float streak = smoothstep(0.55, 0.6, fract((vWall.x + vWall.y * 0.6) * 0.021 + seed)) * 0.22;
            sheen = mix(uSky.rgb, wall, 0.55) * (0.62 + 0.24 * pick + streak);
            wall = mix(wall, vec3(1.0), 0.45);
            shimmer = 0.22;
        } else {
            float channel = pane(vec2(in_cell.x, 0.5), vec2(0.28, 0.0), vec2(0.72, 1.0), vec2(pixel.x, 0.01));
            glass = pane(in_cell, vec2(0.28, 0.26), vec2(0.72, 0.9), pixel);
            wall = mix(wall, wall * 0.62, channel);
        }
        return Wall(mix(wall, mix(sheen, lamp * bright, lit), glass), glass, glass * max(lit * 0.9, shimmer * (1.0 - night)));
    }
    // A clock that repeats, so everything turns a whole number of times in it
    highp float beat = uEye.w / 6.2831853;
    if (vFacade == 4) {
        // A wall of lamps, about 15 by 9 metres round the middle of its model. Pictures and moving patterns take turns
        highp vec2 dot_at = floor(vWall.xy / 0.4);
        vec2 p = vec2(dot_at) * 0.4;
        highp float phase = beat * 16.0 + seed * 7.0;
        int show = int(mod(floor(phase) + floor(seed * 40.0), 4.0));
        float t = fract(phase), k;
        vec2 lamp = fract(vWall.xy / 0.4) - 0.5;
        float round_lamp = mix(1.0 - 0.55 * smoothstep(0.1, 0.24, dot(lamp, lamp)), 0.8, clamp(wide.x * 4.0, 0.0, 1.0));
        if (int(floor(phase) + floor(seed * 90.0)) % 3 != 0) {
            int which = int(floor(seed * 50.0) + floor(phase)) % 5;
            highp vec2 spot = vec2(vWall.x, 0.25 * sin(t * 25.13) - vWall.y) / 0.56 + 8.0;
            int dot_kind = picture(which, ivec2(floor(spot)));
            const vec3 BACK[5] = vec3[5](vec3(0.1, 0.05, 0.4), vec3(1.0, 0.62, 0.3), vec3(0.02, 0.35, 0.3), vec3(0.95, 0.85, 0.5), vec3(0.05, 0.4, 0.85));
            const vec3 MAIN[5] = vec3[5](vec3(1.0, 0.75, 0.05), vec3(0.02, 0.3, 0.9), vec3(1.0, 0.7, 0.1), vec3(0.9, 0.04, 0.05), vec3(1.0, 0.8, 0.05));
            const vec3 SPOT[5] = vec3[5](vec3(0.3, 0.1, 0.0), vec3(1.0), vec3(0.85, 0.08, 0.03), vec3(0.1, 0.55, 0.1), vec3(1.0, 0.35, 0.0));
            const vec3 EDGE[5] = vec3[5](vec3(1.0), vec3(0.75, 0.95, 1.0), vec3(0.75, 0.35, 0.08), vec3(0.4, 0.75, 0.2), vec3(0.1, 0.06, 0.02));
            vec3 back = BACK[which] * (0.8 + 0.35 * step(0.5, fract((p.x + p.y) * 0.12 - t * 2.0)));
            vec3 show_color = dot_kind == 0 ? back : dot_kind == 1 ? MAIN[which] : dot_kind == 2 ? SPOT[which] : EDGE[which];
            return Wall(show_color * round_lamp, 0.0, 0.95);
        }
        if (show == 0) k = step(0.5, fract((p.x + p.y) * 0.16 - t * 3.0));
        else if (show == 1) k = mod(floor(p.x * 0.42 + t * 4.0) + floor(p.y * 0.42), 2.0);
        else if (show == 2) k = step(0.5, fract(length(p) * 0.2 - t * 3.0));
        else k = step(0.5, fract(p.y * 0.14 + 0.25 * sin(p.x * 0.5 + t * 6.2831853)));
        // Two clear colours well apart on the wheel
        highp float wheel = seed * 3.0 + float(show) * 0.21;
        vec3 shine = clamp(abs(fract(wheel + vec3(1.0, 0.667, 0.333)) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
        vec3 ink = clamp(abs(fract(wheel + 0.42 + vec3(1.0, 0.667, 0.333)) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
        shine = shine * 0.85 + 0.15;
        ink = ink * ink * 0.4 + 0.03;
        return Wall(mix(ink, shine, k) * round_lamp, 0.0, 0.95);
    }
    if (vFacade == 5) {
        // Bulbs that chase one another along a sign
        highp float along = (vWall.x + vWall.y) / 0.7;
        vec2 p = fract(vec2(vWall.xy) / 0.7) - 0.5;
        float on = 0.35 + 0.65 * step(0.5, fract(floor(along) / 3.0 - floor(beat * 256.0) / 3.0));
        float bulb = mix(1.0 - smoothstep(0.05, 0.14, dot(p, p)), 0.35, clamp(wide.x * 2.0, 0.0, 1.0));
        return Wall(mix(wall, vec3(1.0, 0.8, 0.4), bulb), 0.0, bulb * on);
    }
    if (vFacade == 7) {
        // News in lamps running along a sign some 3 metres high round the middle of its model
        highp vec2 spot = vec2(vWall.x / 0.42 + beat * NEWS_LAMPS, 3.5 - vWall.y / 0.42);
        vec2 lamp = fract(spot) - 0.5;
        float on = news(int(floor(spot.x)) + 4096, int(floor(spot.y)));
        float shape = mix(1.0 - smoothstep(0.1, 0.24, dot(lamp, lamp)), 0.7, clamp(wide.x * 4.0, 0.0, 1.0));
        return Wall(mix(vec3(0.03, 0.02, 0.06), vec3(1.0, 0.62, 0.08), on * shape), 0.0, on * shape);
    }
    highp vec2 at = vWall.xy / vec2(1.1, 0.42);
    at.x += 0.5 * mod(floor(at.y), 2.0);
    highp vec2 pixel = wide / vec2(1.1, 0.42);
    float brick = pane(fract(at), vec2(0.05, 0.1), vec2(1.0, 1.0), pixel);
    float tone = mix(hash(floor(at)), 0.5, smoothstep(0.4, 1.0, max(pixel.x, pixel.y)));
    return Wall(mix(wall * 1.25 + 0.03, wall * (0.86 + 0.28 * tone), brick), 0.0, 0.0);
}

void main() {
    vec3 n = normalize(vNormal);
    vec3 toEye = normalize(vToEye);
    float gloss = vLook.x, glow = vLook.y;
    vec3 paint = vColor;
    if (vFacade > 0) {
        Wall wall = facade(vColor);
        paint = wall.color;
        gloss = mix(gloss, 0.9, wall.glass);
        glow = max(glow, wall.glow);
    }
    float shadow = shaded(vMap);
    float shine = max(dot(n, normalize(uSun.xyz + toEye)), 0.0);
    shine = pow(shine, 12.0 + 180.0 * gloss * gloss);
    float edge = 1.0 - max(dot(n, toEye), 0.0);
    edge *= edge;
    vec3 around = mix(uAmbientDown.rgb, uHorizon.rgb, smoothstep(-0.15, 0.4, reflect(-toEye, n).y));
    vec3 c = lit(paint, n, shadow) + paint * (glow * 1.2);
    c += uSunColor.rgb * (smoothstep(0.1, 0.9, shine) * gloss * 0.55 * shadow);
    c += around * (gloss * 0.035 + edge * edge * (0.08 + 0.3 * gloss));
    color = finish(c, vFog);
}
