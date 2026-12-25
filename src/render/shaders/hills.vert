layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aColor;
layout(location = 3) in vec4 aPath;
out vec3 vPos;
out vec3 vNormal;
out vec4 vColor;
out vec4 vPath;
out vec3 vMap;
out vec4 vFog;

void main() {
    vPos = aPos;
    vNormal = aNormal;
    vColor = vec4(aColor.rgb * aColor.rgb, aColor.a);
    vPath = vec4(aPath.rgb * aPath.rgb, aPath.a);
    vMap = mapped(aPos, aNormal);
    vFog = fogged(aPos);
    gl_Position = uView * vec4(aPos, 1.0);
}
