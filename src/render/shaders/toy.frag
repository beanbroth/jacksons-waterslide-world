in highp vec3 vToEye;
in vec3 vNormal;
in vec3 vColor;
in highp vec3 vMap;
in vec2 vLook;
in vec4 vFog;
in highp vec3 vAt;
in vec3 vSide;
flat in vec3 vSides;
flat in vec3 vTops;
out vec4 color;

// The texture of what it is made of, laid on from the side it faces most
float tile() {
    vec3 side = abs(vSide);
    highp vec2 at = side.y > max(side.x, side.z) ? vAt.xz : side.x > side.z ? vAt.zy : vAt.xy;
    vec3 kind = vSide.y > 4.0 * max(side.x, side.z) ? vTops : vSides;
    return 1.0 + (texture(uTiles, vec3(at * kind.y, kind.x)).r * 2.0 - 1.0) * kind.z;
}

void main() {
    vec3 n = normalize(vNormal);
    vec3 toEye = normalize(vToEye);
    float gloss = vLook.x, glow = vLook.y;
    vec3 paint = vColor * tile();
#ifdef WALLS
    if (vFacade > 0) {
        Wall wall = facade(paint);
        paint = wall.color;
        gloss = mix(gloss, 0.9, wall.glass);
        glow = max(glow, wall.glow);
    }
#endif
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
