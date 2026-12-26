use super::cull::{Frustum, Sight};
use super::foam::FoamBuffers;
use super::gl::compile;
use super::hills::{Hillside, HillMesh};
use super::land::Land;
use super::mat::Cloth;
use super::picture::Picture;
use super::scene::{Lagoon, Scene};
use super::shadow::ShadowMap;
use super::slide::Slide;
use super::sprites::Sprites;
use super::toys::{Skin, Toys, light_box};
use super::{Meshes, Queue, View, bake};
use crate::course::mesh::Skins;
use crate::world::{LandMap, Theme};
use glam::Vec3;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes, WebGlPowerPreference,
    WebGlProgram, WebGlVertexArrayObject,
};

const SHADOW_SIZE: u32 = 1024;
// Vertices these make up out of their numbers, with no buffers. Mirrored in shaders/sea.vert, stars.vert and snow.vert
const SEA_VERTICES: i32 = 6 * 48 * 5;
const CLOUDS: i32 = 18;
const STARS: i32 = 260;
const SNOW: i32 = 700;

struct Programs {
    toys: [WebGlProgram; Skin::ALL.len()],
    toy_depth: WebGlProgram,
    slide: WebGlProgram,
    slide_depth: WebGlProgram,
    water: WebGlProgram,
    hills: WebGlProgram,
    sea: WebGlProgram,
    sky: WebGlProgram,
    cloud: WebGlProgram,
    stars: WebGlProgram,
    snow: WebGlProgram,
    foam: WebGlProgram,
    sprite: WebGlProgram,
    mat: WebGlProgram,
}

pub struct Renderer {
    gl: Gl,
    size: (i32, i32),
    programs: Programs,
    scene: Option<WebGlBuffer>,
    empty: Option<WebGlVertexArrayObject>,
    toys: Toys,
    slide: Slide,
    water: Slide,
    hills: Hillside,
    foam: FoamBuffers,
    sprites: Sprites,
    cloth: Cloth,
    shadow: ShadowMap,
    picture: Picture,
    lagoon: Lagoon,
    hole: Lagoon,
    land: Land,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, meshes: Meshes) -> Result<Self, JsValue> {
        let options = WebGlContextAttributes::new();
        options.set_alpha(false);
        options.set_antialias(true);
        options.set_power_preference(WebGlPowerPreference::HighPerformance);
        let gl: Gl = canvas.get_context_with_context_options("webgl2", &options)?.ok_or("WebGL2 is not available")?.dyn_into()?;
        let textures = bake::Textures::ask(&gl)?;
        let programs = programs(&gl)?;
        // Before anything draws: a program whose block has no buffer draws nothing
        let scene = gl.create_buffer();
        gl.bind_buffer(Gl::UNIFORM_BUFFER, scene.as_ref());
        gl.buffer_data_with_i32(Gl::UNIFORM_BUFFER, size_of::<Scene>() as i32, Gl::DYNAMIC_DRAW);
        gl.bind_buffer_base(Gl::UNIFORM_BUFFER, 0, scene.as_ref());
        let empty = gl.create_vertex_array();
        textures.draw(&gl, empty.as_ref())?;
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LEQUAL);
        gl.enable(Gl::CULL_FACE);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        Ok(Self {
            size: (1, 1),
            scene,
            empty,
            toys: Toys::new(&gl, meshes),
            slide: Slide::default(),
            water: Slide::default(),
            hills: Hillside::default(),
            foam: FoamBuffers::new(&gl),
            sprites: Sprites::new(&gl),
            cloth: Cloth::new(&gl, &programs.mat),
            shadow: ShadowMap::new(&gl, SHADOW_SIZE),
            picture: Picture::default(),
            lagoon: Lagoon::default(),
            hole: Lagoon::default(),
            land: Land::default(),
            programs,
            gl,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1) as i32, height.max(1) as i32);
    }

    pub fn aspect(&self) -> f32 {
        self.size.0 as f32 / self.size.1 as f32
    }

    pub fn set_slide(&mut self, skins: &Skins) {
        self.slide.set(&self.gl, &skins.slide);
        self.water.set(&self.gl, &skins.water);
    }

    pub fn set_hills(&mut self, mesh: &HillMesh) {
        self.hills.set(&self.gl, mesh);
    }

    // Where the sea turns shallow round the pool at the slide's end
    pub fn set_lagoon(&mut self, center: Vec3, radius: f32) {
        self.lagoon = Lagoon { center, radius };
    }

    // What is cut out of the sea and the ground, a radius of 0 for nothing
    pub fn set_hole(&mut self, center: Vec3, radius: f32) {
        self.hole = Lagoon { center, radius };
    }

    pub fn set_land(&mut self, map: &LandMap) {
        self.land.set(&self.gl, map);
    }

    // Texels across the shadow map, 0 for no shadows
    pub fn set_shadow(&mut self, size: u32) {
        if self.shadow.size() != size.max(1) as i32 {
            self.shadow.delete(&self.gl);
            self.shadow = ShadowMap::new(&self.gl, size);
        }
    }

    pub fn draw(&mut self, view: &View, theme: &Theme, queue: &Queue) {
        let (gl, programs) = (&self.gl, &self.programs);
        let matrix = view.matrix(self.aspect());
        let camera = Sight { frustum: Frustum::of(&matrix), eye: view.eye };
        let map = self.shadow.on().then(|| self.shadow.fit(theme.sun_direction, view.focus));
        let light = map.as_ref().map(light_box);
        let scene = Scene::new(view, &matrix, self.aspect(), theme, map.as_ref().map(|m| (&self.shadow, m)));
        self.share(&scene.lagoon(self.lagoon).hole(self.hole).land(theme, self.land.corner, self.land.size));
        self.toys.refine(gl);
        self.toys.upload(gl, queue, Some(&camera), light.as_ref());

        if let Some(light) = &light {
            self.shadow.begin(gl);
            gl.use_program(Some(&programs.toy_depth));
            self.toys.cast(gl);
            if !queue.staged {
                gl.use_program(Some(&programs.slide_depth));
                self.slide.draw(gl, light, None);
            }
            self.shadow.end(gl);
        }

        gl.viewport(0, 0, self.size.0, self.size.1);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        self.toys.draw(gl, &programs.toys);
        if !queue.staged {
            gl.use_program(Some(&programs.slide));
            self.slide.draw(gl, &camera.frustum, Some(view.eye));
            gl.use_program(Some(&programs.hills));
            self.hills.draw(gl, &camera.frustum);
        }
        if let Some(mat) = &queue.mat {
            gl.use_program(Some(&programs.mat));
            self.cloth.draw(gl, mat, &camera.frustum);
        }
        gl.bind_vertex_array(self.empty.as_ref());
        if !queue.staged {
            gl.use_program(Some(&programs.sea));
            gl.draw_arrays(Gl::TRIANGLES, 0, SEA_VERTICES);
        }
        gl.use_program(Some(&programs.sky));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);

        gl.enable(Gl::BLEND);
        gl.depth_mask(false);
        gl.disable(Gl::CULL_FACE);
        if theme.night > 0.0 {
            gl.use_program(Some(&programs.stars));
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, STARS);
        }
        if !queue.staged {
            gl.use_program(Some(&programs.cloud));
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, CLOUDS);
            // Lies on the slide and hides nothing in the depth, so froth and spray at its surface show over it
            gl.use_program(Some(&programs.water));
            self.water.draw(gl, &camera.frustum, Some(view.eye));
        }
        gl.use_program(Some(&programs.foam));
        self.foam.draw(gl, &queue.foam);
        gl.use_program(Some(&programs.sprite));
        self.sprites.draw(gl, &queue.sprites);
        if theme.snow > 0.0 {
            gl.bind_vertex_array(self.empty.as_ref());
            gl.use_program(Some(&programs.snow));
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, (SNOW as f32 * theme.snow) as i32);
        }
        gl.enable(Gl::CULL_FACE);
        gl.depth_mask(true);
        gl.disable(Gl::BLEND);
        gl.bind_vertex_array(None);
    }

    // A square picture of the queue on nothing, as RGBA rows from the top
    pub fn thumbnail(&mut self, view: &View, theme: &Theme, queue: &Queue, size: u32) -> Vec<u8> {
        let gl = &self.gl;
        self.share(&Scene::new(view, &view.matrix(1.0), 1.0, theme, None).clear_air());
        self.toys.upload(gl, queue, None, None);
        self.picture.begin(gl, size.max(1) as i32);
        self.toys.draw(gl, &self.programs.toys);
        if !queue.sprites.is_empty() {
            gl.enable(Gl::BLEND);
            gl.disable(Gl::CULL_FACE);
            gl.use_program(Some(&self.programs.sprite));
            self.sprites.draw(gl, &queue.sprites);
            gl.enable(Gl::CULL_FACE);
            gl.disable(Gl::BLEND);
        }
        gl.bind_vertex_array(None);
        self.picture.end(gl)
    }

    fn share(&self, scene: &Scene) {
        self.gl.bind_buffer(Gl::UNIFORM_BUFFER, self.scene.as_ref());
        self.gl.buffer_sub_data_with_i32_and_u8_array(Gl::UNIFORM_BUFFER, 0, bytemuck::bytes_of(scene));
    }
}

fn programs(gl: &Gl) -> Result<Programs, JsValue> {
    let speck = include_str!("shaders/speck.frag");
    let nothing = "void main() {}";
    let toy = |name, fragment: &str| compile(gl, name, include_str!("shaders/toy.vert"), fragment);
    let toys = [
        toy("toy", include_str!("shaders/toy.frag"))?,
        toy("wall", concat!("#define WALLS\n", include_str!("shaders/facade.glsl"), include_str!("shaders/toy.frag")))?,
        toy("lamps", concat!("#define WALLS\n#define LAMPS\n", include_str!("shaders/signs.glsl"), include_str!("shaders/facade.glsl"), include_str!("shaders/toy.frag")))?,
    ];
    let toy_depth = compile(gl, "toy depth", include_str!("shaders/toy_depth.vert"), nothing)?;
    let slide = compile(gl, "slide", include_str!("shaders/slide.vert"), include_str!("shaders/slide.frag"))?;
    let slide_depth = compile(gl, "slide depth", include_str!("shaders/slide_depth.vert"), nothing)?;
    let water = compile(gl, "water", include_str!("shaders/water.vert"), include_str!("shaders/water.frag"))?;
    let hills = compile(gl, "hills", include_str!("shaders/hills.vert"), include_str!("shaders/hills.frag"))?;
    let sea = compile(gl, "sea", include_str!("shaders/sea.vert"), include_str!("shaders/sea.frag"))?;
    let sky = compile(gl, "sky", include_str!("shaders/sky.vert"), include_str!("shaders/sky.frag"))?;
    let cloud = compile(gl, "cloud", include_str!("shaders/cloud.vert"), include_str!("shaders/cloud.frag"))?;
    let stars = compile(gl, "stars", include_str!("shaders/stars.vert"), speck)?;
    let snow = compile(gl, "snow", include_str!("shaders/snow.vert"), speck)?;
    let foam = compile(gl, "foam", include_str!("shaders/foam.vert"), include_str!("shaders/foam.frag"))?;
    let sprite = compile(gl, "sprite", include_str!("shaders/sprite.vert"), include_str!("shaders/sprite.frag"))?;
    let mat = compile(gl, "mat", include_str!("shaders/mat.vert"), include_str!("shaders/mat.frag"))?;
    let [toy, wall, lamps] = toys;
    Ok(Programs {
        toys: [toy.ready(gl)?, wall.ready(gl)?, lamps.ready(gl)?],
        toy_depth: toy_depth.ready(gl)?,
        slide: slide.ready(gl)?,
        slide_depth: slide_depth.ready(gl)?,
        water: water.ready(gl)?,
        hills: hills.ready(gl)?,
        sea: sea.ready(gl)?,
        sky: sky.ready(gl)?,
        cloud: cloud.ready(gl)?,
        stars: stars.ready(gl)?,
        snow: snow.ready(gl)?,
        foam: foam.ready(gl)?,
        sprite: sprite.ready(gl)?,
        mat: mat.ready(gl)?,
    })
}
