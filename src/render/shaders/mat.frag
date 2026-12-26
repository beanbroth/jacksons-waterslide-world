// The mat's own colour, its rings' and its star's
uniform vec3 uPaints[3];
in highp vec2 vSpot;
in vec3 vNormal;
in highp vec3 vMap;
in vec4 vFog;
out vec4 color;

const float TAU = 6.2831853;
const float SPRINGS = 48.0;

// Metres of a five-pointed star's outline from here, as shares of the mat, below 0 inside it
float star(vec2 at, float size) {
    const vec2 a = vec2(0.809, -0.588), b = vec2(-0.809, -0.588);
    at.x = abs(at.x);
    at -= 2.0 * max(dot(a, at), 0.0) * a;
    at -= 2.0 * max(dot(b, at), 0.0) * b;
    at.x = abs(at.x);
    at.y -= size;
    vec2 side = vec2(0.588, 0.809) * 0.5 - vec2(0.0, 1.0);
    float along = clamp(dot(at, side) / dot(side, side), 0.0, size);
    return length(at - side * along) * sign(at.y * side.x - at.x * side.y);
}

float cover(float inside) {
    return clamp(inside / fwidth(inside) + 0.5, 0.0, 1.0);
}

void main() {
    float out_ = length(vSpot);
    vec3 paint;
    if (out_ > 0.875) {
        // Springs from the mat's hem out to the rim, with nothing between them
        highp float turn = atan(vSpot.x, vSpot.y) / TAU * SPRINGS;
        float across = abs(fract(turn) - 0.5);
        float coil = abs(fract((out_ - 0.875) * 72.0 + (fract(turn) - 0.5) * 0.6) - 0.5);
        if (across > 0.17) discard;
        paint = vec3(0.5, 0.53, 0.57) * (0.35 + 1.3 * coil) * (1.0 - across * 2.2);
    } else {
        float ring = 0.035 - abs(out_ - 0.66);
        float gold = star(vSpot, 0.5);
        paint = mix(uPaints[0], uPaints[1], max(cover(ring), cover(out_ - 0.8)));
        paint = mix(paint, vec3(1.0), cover(0.035 - gold));
        paint = mix(paint, uPaints[2], cover(-gold));
        // Stitches round the hem
        paint *= 1.0 - 0.25 * cover(0.006 - abs(out_ - 0.835));
    }
    vec3 n = normalize(gl_FrontFacing ? vNormal : -vNormal);
    float shadow = gl_FrontFacing ? shaded(vMap) * smoothstep(0.0, 0.25, dot(n, uSun.xyz)) : 0.0;
    // Light comes through the cloth from above
    vec3 c = lit(paint, n, shadow) + (gl_FrontFacing ? vec3(0.0) : paint * 0.25);
    color = finish(c, vFog);
}
