layout(location = 0) in vec3 aPos;
layout(location = 4) in vec4 iRow0;
layout(location = 5) in vec4 iRow1;
layout(location = 6) in vec4 iRow2;

void main() {
    vec4 local = vec4(aPos, 1.0);
    vec4 pos = vec4(dot(iRow0, local), dot(iRow1, local), dot(iRow2, local), 1.0);
    gl_Position = vec4((uShadow * pos).xyz * 2.0 - 1.0, 1.0);
}
