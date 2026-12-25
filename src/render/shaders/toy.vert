layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aColor;
layout(location = 3) in vec4 aLook;
layout(location = 4) in vec4 iRow0;
layout(location = 5) in vec4 iRow1;
layout(location = 6) in vec4 iRow2;
layout(location = 7) in vec4 iTintA;
layout(location = 8) in vec4 iTintB;
uniform mat4 uView;
out vec3 vPos;
out vec3 vNormal;
out vec3 vColor;
out vec2 vLook;

void main() {
    vec4 local = vec4(aPos, 1.0);
    vPos = vec3(dot(iRow0, local), dot(iRow1, local), dot(iRow2, local));
    vNormal = vec3(dot(iRow0.xyz, aNormal), dot(iRow1.xyz, aNormal), dot(iRow2.xyz, aNormal));
    float slot = aColor.a * 255.0;
    vec3 tint = slot < 0.5 ? vec3(1.0) : slot < 1.5 ? iTintA.rgb : iTintB.rgb;
    vColor = aColor.rgb * tint;
    vLook = aLook.xy;
    gl_Position = uView * vec4(vPos, 1.0);
}
