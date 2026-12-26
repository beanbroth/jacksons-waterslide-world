in highp vec3 vToEye;
in vec3 vNormal;
in vec3 vColor;
in highp vec3 vMap;
in vec2 vLook;
in vec4 vFog;
out vec4 color;

void main() {
    vec3 n = normalize(vNormal);
    vec3 toEye = normalize(vToEye);
    float gloss = vLook.x, glow = vLook.y;
    vec3 paint = vColor;
#ifdef WALLS
    if (vFacade > 0) {
        Wall wall = facade(vColor);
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
