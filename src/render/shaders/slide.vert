layout(location = 0) in vec3 aPos;
layout(location = 2) in vec3 aNormal;
layout(location = 3) in vec4 aColor;
out vec3 vToEye;
out vec3 vNormal;
out vec3 vMap;
out vec3 vColor;
out vec4 vFog;

void main() {
    vToEye = uEye.xyz - aPos;
    vNormal = aNormal;
    vColor = aColor.rgb * aColor.rgb;
    vMap = mapped(aPos, aNormal);
    vFog = fogged(aPos);
    gl_Position = uView * vec4(aPos, 1.0);
}
