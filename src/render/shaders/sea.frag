uniform highp sampler2D uLand;
in highp vec3 vPos;
in highp vec3 vMap;
out vec4 color;

// Mirrored in src/world/land.rs
const float STREET_REACH = 64.0;
const float SHORE_REACH = 32.0;
// Metres between the middles of the grid's streets, half their width and where their pavements end
const highp vec2 BLOCK = vec2(96.0, 72.0);
const float ROAD = 6.5;
const float WALK = 10.0;
// The grid's streets stop this far from the slide's, where buildings line it
const float LINED = 38.0;

float hash(highp vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

// A painted line `wide` across at `off` metres from its middle, fading rather than flickering once under a pixel
float line(highp float off, float wide, highp float pixel) {
    return clamp((wide - abs(off)) / pixel + 0.5, 0.0, 1.0) * min(wide * 2.0 / pixel, 1.0);
}

vec3 land(vec4 map, highp float pixel, float rough, float worn) {
    highp float own = map.r * STREET_REACH;
    highp vec2 at = vPos.xz / BLOCK, block = floor(at);
    highp vec2 off = BLOCK * 0.5 - abs(fract(at) - 0.5) * BLOCK;
    highp vec2 cut = off + max(LINED - own, 0.0) + (1.0 - uWalk.w) * 90.0;
    highp float grid = min(cut.x, cut.y), d = min(own, grid);
    float soft = max(pixel, 0.05);

    // Roofs: each block is split into lots with their own height and colour, edged with a parapet
    highp vec2 lots = fract(at) * vec2(4.0, 3.0);
    highp vec2 lot = floor(lots) + block * 7.0;
    float pick = hash(lot), tone = hash(lot + 3.7);
    vec3 roof = mix(uLot.rgb, pick < 0.3 ? uLot.rgb * vec3(1.25, 0.72, 0.6) : pick < 0.5 ? uLot.rgb * vec3(0.62, 0.72, 0.8) : pick < 0.62 ? uLot.rgb * vec3(0.55, 0.85, 0.75) : uLot.rgb * 1.2, uLot.w);
    roof *= mix(1.0, 0.75 + 0.45 * tone, uLot.w);
    highp vec2 rim = (0.5 - abs(fract(lots) - 0.5)) * BLOCK / vec2(4.0, 3.0);
    float near = clamp(1.5 - pixel, 0.0, 1.0);
    roof = mix(roof, roof * 1.35, uLot.w * near * (1.0 - smoothstep(0.6, 0.6 + soft, min(rim.x, rim.y))));
    highp vec2 shed = abs(fract(lots) - vec2(0.3 + 0.4 * pick, 0.3 + 0.4 * tone)) * BLOCK / vec2(4.0, 3.0);
    roof = mix(roof, roof * 0.7, uLot.w * near * (1.0 - smoothstep(2.0, 2.0 + soft, max(shed.x, shed.y))));

    vec3 grass = uGreen.rgb * (0.82 + 0.36 * rough);
    float park = smoothstep(-0.5, 0.5, (map.b - 0.502) * SHORE_REACH * 2.0);
    vec3 c = mix(roof, grass, park);

    highp vec2 slab = abs(fract(vPos.xz * 0.4) - 0.5) * 2.5;
    float joint = line(1.25 - max(slab.x, slab.y), 0.06, pixel);
    vec3 walk = uWalk.rgb * (1.0 - 0.18 * joint);
    c = mix(walk, c, smoothstep(WALK - soft, WALK + soft, d));

    vec3 street = uStreet.rgb * (0.85 + 0.3 * rough);
    float stripes = line(abs(own - 0.32), 0.12, pixel) + line(abs(grid - 0.32), 0.12, pixel) * step(ROAD + 4.0, own);
    street = mix(street, vec3(0.85, 0.5, 0.04), clamp(stripes, 0.0, 1.0) * uStreet.w * 0.9);
    float dashes = line(own - 3.3, 0.12, pixel) * smoothstep(0.45, 0.55, map.a);
    // Crossings where the grid's streets meet
    highp float far = max(off.x, off.y), low = min(off.x, off.y);
    float cross = step(ROAD + 1.0, far) * step(far, ROAD + 4.5) * step(low, ROAD - 0.6) * step(LINED, own);
    highp float along = off.x < off.y ? vPos.x : vPos.z;
    dashes += cross * mix(0.5, smoothstep(0.3, 0.5, abs(fract(along * 0.7) - 0.5) * 2.0), clamp(1.4 - pixel, 0.0, 1.0));
    street = mix(street, uWalk.rgb * 1.25, clamp(dashes, 0.0, 1.0) * uStreet.w * 0.85);
    c = mix(street, c, smoothstep(ROAD - soft, ROAD + soft, d));
    c = mix(c, uWalk.rgb * 1.2, line(d - ROAD - 0.15, 0.18, pixel) * uStreet.w);

    // Streets glow and roofs go dark at night
    float night = uSunColor.w;
    float lamps = (1.0 - smoothstep(2.0, 16.0, d)) * night * (1.0 - park);
    return c * (1.0 + lamps) * (worn * 2.0) + vec3(0.5, 0.26, 0.08) * lamps * 0.3;
}

void main() {
    if (holed(vPos.xz)) discard;
    highp vec3 offset = vPos - uEye.xyz;
    highp float far = length(offset);
    vec3 look = offset / far;
    vec4 fog = vec4(sky(vec3(look.x, 0.0, look.z)), haze(far * 0.7));
    float shadow = shaded(vMap);
    highp vec2 wide = fwidth(vPos.xz);

    float dry = 0.0;
    vec3 ground = vec3(0.0);
    if (uGround.w > 0.5) {
        vec4 map = textureLod(uLand, (vPos.xz - uGround.xy) * uGround.z, 0.0);
        float rough = textureLod(uNoise, vPos.xz * 0.013, 0.0).x;
        float worn = texture(uTiles, vec3(vPos.xz * 0.22, map.b > 0.502 ? 6.0 : 8.0)).r;
        float shore = (map.g - 0.502) * SHORE_REACH * 2.0;
        dry = 1.0 - smoothstep(-0.4, 0.4, shore);
        if (dry > 0.0) {
            ground = land(map, max(max(wide.x, wide.y), 0.001), rough, worn);
            // A stone quay along the water
            ground = mix(ground, uWalk.rgb * 0.8, smoothstep(-3.0, -2.6, shore));
            ground = lit(ground, vec3(0.0, 1.0, 0.0), shadow);
        }
        if (dry >= 1.0) {
            color = finish(ground, fog);
            return;
        }
    }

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
    water *= 0.7 + 0.3 * shadow;

    float edge = 1.0 - max(dot(-look, n), 0.0);
    edge *= edge;
    vec3 bounce = reflect(look, n);
    water = mix(water, sky(vec3(bounce.x, abs(bounce.y), bounce.z)), edge * edge * 0.6);
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    water += uSunColor.rgb * (pow(glint, 90.0) * 0.9 * shadow);
    color = finish(mix(water, ground, dry), fog);
}
