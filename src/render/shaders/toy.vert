layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aColor;
layout(location = 3) in vec4 aLook;
layout(location = 4) in vec4 iRow0;
layout(location = 5) in vec4 iRow1;
layout(location = 6) in vec4 iRow2;
layout(location = 7) in vec4 iTintA;
layout(location = 8) in vec4 iTintB;
out vec3 vToEye;
out vec3 vNormal;
out vec3 vColor;
out vec3 vMap;
out vec2 vLook;
out vec4 vFog;
// Metres along and up a wall
out vec2 vWall;
// A number of its own for each thing. Flat, because a hash of it shows the rounding of anything that is interpolated
flat out highp float vSeed;
flat out int vFacade;
// Metres from a thing's middle and which way it faces, both before it is turned
out vec3 vAt;
out vec3 vSide;
// Texture layer, repeats a metre and strength, on the sides and on flat tops
flat out vec3 vSides;
flat out vec3 vTops;

const float GRAIN = 0.0, STUDS = 1.0, BRICK = 2.0, CONCRETE = 3.0, WOOD = 4.0, STONE = 5.0, LEAF = 6.0, TREAD = 7.0, GRIT = 8.0;

// Mirrors Stuff in ../stuff.rs, sides and top of each
const vec3 STUFFS[20] = vec3[20](
    vec3(GRAIN, 1.6, 0.15), vec3(GRAIN, 1.6, 0.15),
    vec3(GRAIN, 0.9, 0.3), vec3(STUDS, 1.4, 0.8),
    vec3(BRICK, 0.23, 1.0), vec3(STUDS, 0.4, 1.0),
    vec3(CONCRETE, 0.26, 1.0), vec3(STUDS, 0.4, 1.0),
    vec3(WOOD, 0.9, 1.0), vec3(WOOD, 0.9, 1.0),
    vec3(STONE, 0.3, 1.0), vec3(STUDS, 0.7, 1.0),
    vec3(LEAF, 0.3, 1.0), vec3(LEAF, 0.3, 1.0),
    vec3(TREAD, 0.6, 1.0), vec3(TREAD, 0.6, 1.0),
    vec3(GRIT, 0.6, 0.8), vec3(GRIT, 0.6, 0.8),
    vec3(GRAIN, 1.0, 0.0), vec3(GRAIN, 1.0, 0.0)
);

void main() {
    vec4 local = vec4(aPos, 1.0);
    vec3 pos = vec3(dot(iRow0, local), dot(iRow1, local), dot(iRow2, local));
    // Divided by the scale squared so a stretched model's normals stay square to its faces
    vec3 scale = iRow0.xyz * iRow0.xyz + iRow1.xyz * iRow1.xyz + iRow2.xyz * iRow2.xyz;
    vec3 normal = aNormal / max(scale, 1e-8);
    vNormal = normalize(vec3(dot(iRow0.xyz, normal), dot(iRow1.xyz, normal), dot(iRow2.xyz, normal)));
    int code = int(aColor.a * 255.0 + 0.5), slot = code & 3;
    vec3 tint = slot == 0 ? vec3(1.0) : slot == 1 ? iTintA.rgb : iTintB.rgb;
    vColor = aColor.rgb * tint;
    vColor *= vColor;
    vLook = aLook.xy;
    vFacade = code >> 2;
    vec3 sized = aPos * sqrt(scale);
    // Off by a little so that no whole face lies on the edge between two windows
    vWall = vec2(abs(aNormal.x) > abs(aNormal.z) ? sized.z : sized.x, sized.y) + 0.0137;
    vSeed = fract(iRow0.w * 0.0713 + iRow2.w * 0.0391);
    vAt = sized;
    vSide = aNormal;
    int stuff = int(aLook.a * 255.0 + 0.5) * 2;
    vSides = STUFFS[stuff];
    vTops = STUFFS[stuff + 1];
    vToEye = uEye.xyz - pos;
    vMap = mapped(pos, vNormal);
    vFog = fogged(pos);
    gl_Position = uView * vec4(pos, 1.0);
}
