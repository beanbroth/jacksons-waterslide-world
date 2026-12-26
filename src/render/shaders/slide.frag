in highp vec3 vToEye;
in vec3 vNormal;
in highp vec3 vMap;
in vec3 vColor;
in vec4 vFog;
in highp vec2 vFlow;
out vec4 color;

const float MOULDED = 9.0;
// Metres between the seams that run down it
const float SEAMS = 3.2;

void main() {
    vec3 n = normalize(vNormal), toEye = normalize(vToEye);
    // The map is ragged where the sun only grazes the walls
    float shadow = shaded(vMap) * smoothstep(0.0, 0.25, dot(n, uSun.xyz));
    // The rims are too narrow to show any of it
    float worn = mix(texture(uTiles, vec3(vFlow.x / SEAMS + 0.5, vFlow.y / SEAMS, MOULDED)).r * 2.0, 1.0, smoothstep(0.1, 0.3, vColor.g));
    vec3 c = lit(vColor * worn, n, shadow);

    // Polished plastic: pale sky at a glance, whitened so that it never turns the red purple, and a broad sheen
    float edge = 1.0 - max(dot(n, toEye), 0.0);
    edge *= edge;
    vec3 bounce = reflect(-toEye, n);
    vec3 above = mix(sky(vec3(bounce.x, abs(bounce.y), bounce.z)), uSunColor.rgb, 0.45);
    c += above * ((0.012 + 0.2 * edge * edge) * (0.6 + 0.4 * shadow));
    float glint = max(dot(bounce, uSun.xyz), 0.0);
    glint *= glint;
    glint *= glint;
    glint *= glint;
    c += uSunColor.rgb * ((glint * 0.1 + smoothstep(0.35, 0.8, glint * glint) * 0.35) * shadow * worn);
    color = finish(c, vFog);
}
