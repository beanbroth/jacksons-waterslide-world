layout(location = 0) in vec3 aPos;
layout(location = 1) in vec2 aFlow;
layout(location = 2) in vec3 aNormal;
layout(location = 3) in vec4 aColor;
layout(location = 4) in vec3 aAlong;
out vec3 vToEye;
out vec3 vNormal;
out vec3 vAlong;
out vec3 vMap;
out vec4 vColor;
out vec4 vFog;
out vec2 vFlow;
out vec2 vWake;

void main() {
    vToEye = uEye.xyz - aPos;
    vNormal = aNormal;
    vAlong = aAlong;
    vFlow = aFlow;
    vColor = vec4(aColor.rgb * aColor.rgb, aColor.a);
    vMap = mapped(aPos, aNormal);
    vFog = fogged(aPos);
    vec3 behind = uWake.xyz - aPos;
    vWake = vec2(dot(behind, uWakeSide.xyz), dot(behind, uWakeAhead.xyz));
    gl_Position = uView * vec4(aPos, 1.0);
}
