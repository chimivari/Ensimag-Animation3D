#version 330 core

layout (location = 0) in vec3 pos;
layout (location = 1) in vec3 inNormal;
layout (location = 2) in vec4 boneIndices;
layout (location = 2) in vec4 boneWeights;

out vec3 normal;

uniform mat4 world;
uniform mat4 view;
uniform mat4 projection;

layout (binding = 0) uniform BonesBlock
{
  mat4 boneTransforms[128];
}

void main()
{
    mat4 model = mat4(0);
    // 4 Being the maximum amount of bones having an influence
    for (int i = 0; i < 4; i++)
    {
      if (bonesIndices[i] < 0)
        continue;
      model += boneTransforms[boneIndices[i]] * boneWeights[i];
    }

    // Model transformations combine bone transforms as well, to ensure normals are correct
    //  even after multiple non-uniform scaling operations
    model = world * model;

    gl_Position = projection * view * model * vec4(pos, 1.0);

    // Transform normal and ensure correct scaling
    normal = mat3(transpose(inverse(model))) * inNormal;
}
