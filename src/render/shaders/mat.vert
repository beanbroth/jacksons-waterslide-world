// Mirrored by Mat in ../mat.rs
layout(location = 0) in vec2 aSpot;
// Its middle and its radius
uniform vec4 uMat;
// The way riders go over it, level
uniform vec2 uWay;
// Where from the middle, how deep, and the square of how wide
uniform vec4 uDents[12];
// Where from the middle, how far it has run, and how high it is
uniform vec4 uRings[6];
out highp vec2 vSpot;
out vec3 vNormal;
out highp vec3 vMap;
out vec4 vFog;

float high(vec2 at) {
    float down = 0.0, up = 0.0;
    for (int i = 0; i < 12; i++) {
        vec2 off = at - uDents[i].xy;
        float sag = uDents[i].z / (1.0 + dot(off, off) / uDents[i].w);
        float under = max(sag, 0.0);
        down += under * under * under;
        up -= min(sag, 0.0);
    }
    float at_rest = pow(down + 1e-6, 1.0 / 3.0);
    for (int i = 0; i < 6; i++) {
        float off = distance(at, uRings[i].xy) - uRings[i].z;
        up += uRings[i].w * cos(off * 1.6) * exp(-off * off * 0.12);
    }
    float edge = min(length(at) / uMat.w, 1.0);
    edge *= edge;
    return (up - at_rest) * (1.0 - edge * edge);
}

void main() {
    vec2 at = aSpot * uMat.w;
    float here = high(at);
    vec3 pos = uMat.xyz + vec3(at.x, here, at.y);
    vec2 slope = vec2(high(at + vec2(0.25, 0.0)), high(at + vec2(0.0, 0.25))) - here;
    vNormal = normalize(vec3(-slope.x, 0.25, -slope.y));
    vSpot = vec2(aSpot.y * uWay.x - aSpot.x * uWay.y, dot(aSpot, uWay));
    vMap = mapped(pos, vNormal);
    vFog = fogged(pos);
    gl_Position = uView * vec4(pos, 1.0);
}
