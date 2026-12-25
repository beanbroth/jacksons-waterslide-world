layout(location = 0) in vec3 aPos;
layout(location = 1) in vec2 aFlow;
layout(location = 2) in vec3 aNormal;
layout(location = 3) in vec4 aState;
layout(location = 4) in vec3 aAlong;
out vec3 vToEye;
out vec3 vNormal;
out vec3 vAlong;
out vec3 vMap;
out vec4 vFog;
out vec2 vFlow;
// Metres in from the bank, crest, fall and froth. Packed by State in ../../course/water.rs
out vec4 vState;

void main() {
    vToEye = uEye.xyz - aPos;
    vNormal = aNormal;
    vAlong = aAlong;
    vFlow = aFlow;
    vState = vec4(aState.r * 2.55 - 0.5, aState.gba);
    vMap = mapped(aPos, aNormal);
    vFog = fogged(aPos);
    // Drawn where it is, but a touch nearer the eye as the depth test sees it, so the slide never shows through far away
    gl_Position = uView * vec4(aPos, 1.0);
    vec4 nearer = uView * vec4(aPos + vToEye * 0.0015, 1.0);
    gl_Position.z = nearer.z / nearer.w * gl_Position.w;
}
