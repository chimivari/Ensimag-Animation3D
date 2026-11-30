use crate::prelude::*;
use crate::rendering::shader::ShaderProgram;
use crate::resource::weights_parser::WeightsParser;
use std::ffi::c_void;
use std::mem::size_of;

pub trait Drawable: Component {
    fn render(&self);
    // WARN: Should be removed, a shader shouldn't be bound to a model, as a model can be reused
    // using multiple transforms, and also shaders
    // fn bind_shader_program(&mut self, shader_program: &ShaderProgram);
}

pub struct Lines {
    gl_shader_program_slot: u32,
    vao: u32,
    vbo: u32,
    vertices: Box<[Vec3]>,
}

impl Lines {
    pub fn new(vertices: &[Vec3], shader_program: &ShaderProgram) -> Self {
        let mut vao: u32 = u32::MAX;
        let mut vbo: u32 = u32::MAX;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);

            gl::BindVertexArray(vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                // I know, but there is NO WAY this fails
                isize::try_from(size_of::<Vec3>() * vertices.len()).unwrap(),
                vertices.as_ptr() as *const c_void,
                gl::DYNAMIC_DRAW,
            );
            // Vertices

            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                (3 * size_of::<f32>()) as i32,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            // Unbind VAO
            // Should VBO be unbinded ??
            gl::BindVertexArray(0);
        }

        Self {
            vertices: Box::from(vertices),
            vao,
            vbo,
            gl_shader_program_slot: shader_program.gl_program_slot,
        }
    }

    pub fn update_all_vertices(&mut self, new_values: &[Vec3]) {
        self.vertices = Box::from(new_values);
        unsafe {
            // gl::BindVertexArray(self.vao);
            // gl::EnableVertexAttribArray(0);

            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                // I know, but there is NO WAY this fails
                isize::try_from(size_of::<Vec3>() * self.vertices.len()).unwrap(),
                self.vertices.as_ptr() as *const c_void,
                gl::DYNAMIC_DRAW,
            );
        }
    }

    pub fn update_vertices(&mut self, indices: &[usize], new_values: &[Vec3]) {}

    pub fn update_vertex(&mut self, index: usize, vertex: &Vec3) {}

    pub fn bind_shader_program(&mut self, shader_program: &ShaderProgram) {
        self.gl_shader_program_slot = shader_program.gl_program_slot;
    }
}

impl Component for Lines {}

impl Drawable for Lines {
    fn render(&self) {
        unsafe {
            gl::UseProgram(self.gl_shader_program_slot);

            gl::BindVertexArray(self.vao);
            gl::EnableVertexAttribArray(0);

            gl::DrawArrays(gl::LINES, 0, self.vertices.len() as i32);

            // gl::DisableVertexAttribArray(0);
            // gl::BindVertexArray(0);
        }
    }
}

impl Drop for Lines {
    fn drop(&mut self) {
        if self.vao == u32::MAX {
            return;
        }

        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }

        self.gl_shader_program_slot = u32::MAX;
        self.vao = u32::MAX;
        self.vbo = u32::MAX;
    }
}

#[repr(C)]
struct AugmentedVertex
{
    vertex: Vec3,
    normal: Vec3
}

#[repr(C)]
struct AnimatedVertex
{
    vertex: Vec3,
    normal: Vec3,
    bone_indices: IVec4,
    bone_weights: Vec4
}

pub struct Mesh {
    gl_shader_program_slot: u32,
    vao: u32,
    vbo: u32,
    ebo: u32,
    n_elements: u32,
    // Mesh information is stored on the GPU
}

fn compute_vec3_running_average(avg: &Vec3, x: &Vec3, n: u8) -> Vec3
{
    ((avg * n as f32) + x) / ((n + 1) as f32)
}

fn compute_mesh_per_vertex_normals(vertices: &Vec<Vec3>, faces: &Vec<UVec3>) -> Vec<AugmentedVertex>
{
    let mut res: Vec<AugmentedVertex> = vertices.into_iter()
        .map(|v| AugmentedVertex { vertex: *v, normal: Vec3 { x: 1.0, y : 0.5, z: 0.0} })
        .collect();
    // Count of all faces touching a vertex
    let mut count: Vec<u8> = vec![0; vertices.len()];

    for face in faces
    {
        let u = vertices[face.x as usize];
        let v = vertices[face.y as usize];
        let w = vertices[face.z as usize];

        let face_normal = (u - v).cross(u - w).normalize();

        // Update normal average for all vertices
        res[face.x as usize].normal = compute_vec3_running_average(
            &res[face.x as usize].normal, &face_normal, count[face.x as usize]);
        count[face.x as usize] += 1;

        res[face.y as usize].normal = compute_vec3_running_average(
            &res[face.y as usize].normal, &face_normal, count[face.y as usize]);
        count[face.y as usize] += 1;

        res[face.z as usize].normal = compute_vec3_running_average(
            &res[face.z as usize].normal, &face_normal, count[face.z as usize]);
        count[face.z as usize] += 1;
    }

    res
}

impl Mesh {
    /// Returns a new instance with generated buffers but empty
    pub fn new_empty(shader: &ShaderProgram) -> Self
    {
        let mut vao: u32 = u32::MAX;
        let mut vbo: u32 = u32::MAX;
        let mut ebo: u32 = u32::MAX;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);
            gl::GenBuffers(1, &mut ebo);
        }

        Self {
            n_elements: 0,
            gl_shader_program_slot: shader.gl_program_slot,
            vao,
            vbo,
            ebo,
        }
    }

    pub fn new(vertices: Vec<Vec3>, faces: Vec<UVec3>, shader: &ShaderProgram) -> Self {
        let vertices = compute_mesh_per_vertex_normals(&vertices, &faces);

        let mut res = Mesh::new_empty(shader);
        unsafe {

            gl::BindVertexArray(res.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, res.vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                isize::try_from(size_of::<AugmentedVertex>() * vertices.len()).unwrap(),
                vertices.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );

            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                size_of::<AugmentedVertex>() as i32,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::TRUE,
                size_of::<AugmentedVertex>() as i32,
                std::mem::offset_of!(AugmentedVertex, normal) as *const c_void
            );
            gl::EnableVertexAttribArray(1);

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, res.ebo);

            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                isize::try_from(size_of::<UVec3>() * faces.len()).unwrap(),
                faces.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );


            // unbind vao
            gl::BindVertexArray(0);
        }

        res.n_elements = (faces.len() * 3) as u32;

        res
    }
}

impl Component for Mesh {}

impl Drawable for Mesh {
    fn render(&self) {
        unsafe {
            gl::UseProgram(self.gl_shader_program_slot);

            gl::BindVertexArray(self.vao);
            // gl::EnableVertexAttribArray(0);
            // gl::EnableVertexAttribArray(1);

            gl::DrawElements(
                gl::TRIANGLES,
                self.n_elements as i32,
                gl::UNSIGNED_INT,
                std::ptr::null(),
            );
        }
    }
}

impl Drop for Mesh {
    fn drop(&mut self) {
        if self.vao == u32::MAX {
            return;
        }

        self.gl_shader_program_slot = u32::MAX;
        self.vao = u32::MAX;
        self.vbo = u32::MAX;

        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteBuffers(1, &self.ebo);
        }
    }
}

fn bind_weights_per_vertex(vertices: &Vec<AugmentedVertex>, weights_parser: &WeightsParser) -> Vec<AnimatedVertex>
{
    let mut res: Vec<AnimatedVertex> = Vec::with_capacity(vertices.len());

    for (i, vertex) in vertices.into_iter().enumerate() {
        let a = weights_parser.vertices_alias[i] as usize;
        let b = weights_parser.vertices_alias
                .get(i + 1).map(|&v| v as usize).unwrap_or(weights_parser.weights.len());

        let mut indices = [-1i32; 4];
        let mut weights = [0.0f32; 4];

        for j in a..b 
        {
            let offset = j - a;
            indices[offset] = weights_parser.joint_ids[j] as i32;
            weights[offset] = weights_parser.weights[j];
        }
        res.push(AnimatedVertex {
            vertex: vertex.vertex,
            normal: vertex.normal,
            bone_indices: IVec4::from_array(indices),
            bone_weights: Vec4::from_array(weights)
        })
    }

    res
}

pub struct AnimatedMesh
{
    mesh: Mesh,
    skeleton: Skeleton
}

impl AnimatedMesh
{
    pub fn new(vertices: Vec<Vec3>, faces: Vec<UVec3>, weights_parser: &WeightsParser, shader: &ShaderProgram, skeleton: Skeleton) -> Self
    {
        let vertices = compute_mesh_per_vertex_normals(&vertices, &faces);
        let vertices = bind_weights_per_vertex(&vertices, weights_parser);

        let mut mesh = Mesh::new_empty(shader);
        unsafe {

            gl::BindVertexArray(mesh.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                isize::try_from(size_of::<AnimatedVertex>() * vertices.len()).unwrap(),
                vertices.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );

            // Vertex position attribute
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                size_of::<AnimatedVertex>() as i32,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            // Vertex normal attribute
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::TRUE,
                size_of::<AnimatedVertex>() as i32,
                std::mem::offset_of!(AnimatedVertex, normal) as *const c_void
            );
            gl::EnableVertexAttribArray(1);

            // Vertex bone indices attribute
            gl::VertexAttribPointer(
                2,
                4,
                gl::INT,
                gl::FALSE,
                size_of::<AnimatedVertex>() as i32,
                std::mem::offset_of!(AnimatedVertex, bone_indices) as *const c_void
            );
            gl::EnableVertexAttribArray(2);

            // Vertex bone weights attribute
            gl::VertexAttribPointer(
                2,
                4,
                gl::FLOAT,
                gl::FALSE,
                size_of::<AnimatedVertex>() as i32,
                std::mem::offset_of!(AnimatedVertex, bone_weights) as *const c_void
            );
            gl::EnableVertexAttribArray(2);

            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, mesh.ebo);

            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                isize::try_from(size_of::<UVec3>() * faces.len()).unwrap(),
                faces.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );


            // unbind vao
            gl::BindVertexArray(0);
        }

        mesh.n_elements = (faces.len() * 3) as u32;

        Self {
            mesh,
            skeleton
        }
    }

    /// Sets the animation to the frame for the skeleton, for instance doesn't support any kind of
    /// interpolation
    pub fn animation_to_frame(frame_index: usize)
    {
        // TODO:
    }

}

impl Component for AnimatedMesh {}

impl Drawable for AnimatedMesh {
    fn render(&self) {
        self.mesh.render();
    }
}
