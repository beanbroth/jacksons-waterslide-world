// Mirrored by Scene in ../scene.rs
layout(std140) uniform Scene {
    mat4 uView;
    mat4 uShadow;
    // w: a clock of 0 to TAU that repeats, so only whole multiples of it may be used
    vec4 uEye;
    // The camera's axes, scaled to reach the edges of the screen
    vec4 uRight;
    vec4 uUp;
    vec4 uAhead;
    // w: shadows on
    vec4 uSun;
    // w: night
    vec4 uSunColor;
    // w: snow
    vec4 uSky;
    // w: haze per metre
    vec4 uHorizon;
    vec4 uAmbientUp;
    vec4 uAmbientDown;
    vec4 uSea;
    vec4 uShallows;
    vec4 uCloud;
    // w: radius, 0 for none
    vec4 uLagoon;
    vec4 uRush;
    vec4 uSwell;
    // w: strength
    vec4 uWake;
    vec4 uWakeAhead;
    vec4 uWakeSide;
    // x: size of a shadow texel, y: filter it softly
    vec4 uMap;
};
