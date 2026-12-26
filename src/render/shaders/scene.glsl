// Mirrored by Scene in ../scene.rs. Precisions are spelled out because the two stages have to agree on them
layout(std140) uniform Scene {
    highp mat4 uView;
    highp mat4 uShadow;
    // w: a clock of 0 to TAU that repeats, so only whole multiples of it may be used
    highp vec4 uEye;
    // The camera's axes, scaled to reach the edges of the screen
    highp vec4 uRight;
    highp vec4 uUp;
    highp vec4 uAhead;
    // w: shadows on
    mediump vec4 uSun;
    // w: night
    mediump vec4 uSunColor;
    // w: snow
    mediump vec4 uSky;
    // w: haze per metre
    mediump vec4 uHorizon;
    mediump vec4 uAmbientUp;
    mediump vec4 uAmbientDown;
    mediump vec4 uSea;
    mediump vec4 uShallows;
    mediump vec4 uCloud;
    // w: radius, 0 for none
    highp vec4 uLagoon;
    // w: radius, 0 for none
    highp vec4 uHole;
    highp vec4 uRush;
    highp vec4 uSwell;
    // x: size of a shadow texel, y: filter it softly
    highp vec4 uMap;
    // Land in place of the sea. xy: the corner of its map, z: one over the map's size, w: 1 for land
    highp vec4 uGround;
    mediump vec4 uStreet;
    mediump vec4 uWalk;
    mediump vec4 uLot;
    mediump vec4 uGreen;
};

// Over the hole that some levels end in, where there is no ground or water
bool holed(highp vec2 at) {
    return uHole.w > 0.0 && distance(at, uHole.xz) < uHole.w;
}
