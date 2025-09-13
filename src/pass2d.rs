use glam::*;
use miniquad::*;

const MAX_VERTICES_PER_TEXTURE: usize = 0x10000;

#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub pos: Vec2,
    pub size: Vec2,
}

impl Rect {
    pub fn new(pos: Vec2, size: Vec2) -> Self {
        Self { pos, size }
    }
    pub fn contains_point(&self, xy: Vec2) -> bool {
        let x = self.pos.x < xy.x && xy.x < self.pos.x + self.size.x;
        let y = self.pos.y < xy.y && xy.y < self.pos.y + self.size.y;
        x && y
    }
}

#[derive(Debug, Clone)]
pub struct RenderTile {
    pub world_rect: Rect,
    pub color: Vec4,
    pub z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct Vertex {
    pos: Vec4,
    color: Vec4,
}

pub struct Pass2d {
    pipeline: Pipeline,
    bindings: Bindings,
}

impl Pass2d {
    pub fn new(ctx: &mut Box<dyn RenderingBackend>) -> Self {
        let vertices = vec![Vertex::default(); 4 * MAX_VERTICES_PER_TEXTURE];
        let vertex_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Stream,
            BufferSource::slice(&vertices),
        );
        let indices = [0_u16; 6 * MAX_VERTICES_PER_TEXTURE];
        let index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Stream,
            BufferSource::slice(&indices),
        );
        let bindings = Bindings {
            vertex_buffers: vec![vertex_buffer],
            index_buffer,
            images: vec![],
        };
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: shader::VERTEX,
                    fragment: shader::FRAGMENT,
                },
                shader::meta(),
            )
            .unwrap();
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default(), BufferLayout::default()],
            &[
                VertexAttribute::new("vertex_pos", VertexFormat::Float4),
                VertexAttribute::new("vertex_color", VertexFormat::Float4),
            ],
            shader,
            PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );

        Self { pipeline, bindings }
    }

    pub fn draw(
        &self,
        ctx: &mut Box<dyn RenderingBackend>,
        tiles: &Vec<RenderTile>,
        resolution: Vec2,
    ) {
        ctx.apply_pipeline(&self.pipeline);

        let mut vertices: Vec<Vertex> = vec![];
        let mut indices: Vec<u16> = vec![];

        let mut written = 0;

        for tile in tiles.iter() {
            let mut vs = [
                Vertex {
                    pos: Vec4::new(0., 0., 0., 1.),
                    color: tile.color,
                },
                Vertex {
                    pos: Vec4::new(1., 0., 0., 1.),
                    color: tile.color,
                },
                Vertex {
                    pos: Vec4::new(1., 1., 0., 1.),
                    color: tile.color,
                },
                Vertex {
                    pos: Vec4::new(0., 1., 0., 1.),
                    color: tile.color,
                },
            ];
            for v in &mut vs {
                let vertex_pos =
                    Vec2::new(v.pos.x, v.pos.y) * tile.world_rect.size + tile.world_rect.pos;
                let vertex_pos = (vertex_pos / resolution - Vec2::new(0.5, 0.5))
                    * Vec2::new(2.0, 2.0)
                    * Vec2::new(1.0, -1.0);
                v.pos = Vec4::new(vertex_pos.x, vertex_pos.y, tile.z, 1.);
            }
            vertices.extend(vs);
            indices.extend([0, 1, 2, 0, 2, 3].map(|index| index + written as u16 * 4));
            written += 1;
        }

        ctx.buffer_update(
            self.bindings.vertex_buffers[0],
            BufferSource::slice(&vertices),
        );
        ctx.buffer_update(self.bindings.index_buffer, BufferSource::slice(&indices));
        ctx.apply_bindings(&Bindings {
            images: vec![],
            ..self.bindings.clone()
        });
        ctx.draw(0, indices.len() as i32, 1);
    }
}

mod shader {
    use miniquad::*;

    pub const VERTEX: &str = r#"#version 100
    attribute vec4 vertex_pos;
    attribute vec4 vertex_color;
    varying lowp vec4 color;
    void main() {
        gl_Position = vertex_pos;
        color = vertex_color;
    }"#;

    pub const FRAGMENT: &str = r#"#version 100
    varying lowp vec4 color;
    void main() {
        gl_FragColor = color;
    }"#;

    pub fn meta() -> ShaderMeta {
        ShaderMeta {
            images: vec![],
            uniforms: UniformBlockLayout { uniforms: vec![] },
        }
    }
}
