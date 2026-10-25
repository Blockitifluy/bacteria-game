//! A [`Controller`] that spawns particles.
use std::{
    collections::VecDeque,
    f32, ptr,
    sync::{Arc, atomic::AtomicU32},
};

use ultraviolet::{Mat4, Vec2};

use crate::{
    controller::{Controller, ControllerID, HealthController},
    graphics::{Drawable, Texture, drawable::Mesh, shader::particle_shader},
    sprite::Positional,
};

/// A description of how particles spawn from an [`Emitter`].
///
/// To get the direction use the function [`Self::get_spawn_direction`].
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum SpawnDirection {
    /// Spawn particles in one single direction.
    Dir(Vec2),
    /// Spawn particles in every direction.
    #[default]
    Circle,
    /// Spawn particles in a sector (a slice of a circle, like a pie).
    Sector {
        /// The midpoint angle
        mid: f32,
        /// The angle spread in radians.
        angle: f32,
    },
}

impl SpawnDirection {
    /// Makes a `mid` vector and `angle` into [`Self::Sector`].
    /// # Parameters
    /// - `mid`: the middle vector,
    /// - `angle`: the angle spread
    #[must_use]
    pub fn vector_sector(mid: Vec2, angle: f32) -> Self {
        let mid_angle = mid.y.atan2(mid.x);

        Self::Sector {
            mid: mid_angle,
            angle,
        }
    }

    /// Gets the spawning direction.
    /// # Returns
    /// The normalised direction of the spawn.
    #[must_use]
    pub fn get_spawn_direction(self) -> Vec2 {
        match self {
            Self::Dir(dir) => dir,
            Self::Circle => {
                let angle = rand::random_range(0.0..=f32::consts::TAU);

                Vec2::new(angle.sin(), angle.cos())
            }
            Self::Sector { mid, angle } => {
                let angle = mid + rand::random_range(-angle..=angle);

                Vec2::new(angle.sin(), angle.cos()).normalized()
            }
        }
    }
}

/// Describes how particles are rotated.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ParticleRotation {
    /// Rotation is constant for every particle.
    Const(f32),
    /// Every particle has a random rotation.
    Random,
    /// Every particle has a random rotation within range of `min` and `max`.
    Range {
        /// The minimum rotation
        min: f32,
        /// The maximum rotation
        max: f32,
    },
}

impl ParticleRotation {
    /// Gets the rotation.
    /// # Return
    /// The rotation in radians.
    #[must_use]
    pub fn get_rotation(self) -> f32 {
        use rand::random_range;
        match self {
            Self::Const(x) => x,
            Self::Range { min, max } => random_range(min..=max),
            Self::Random => random_range(0.0..=f32::consts::TAU),
        }
    }
}

impl Default for ParticleRotation {
    fn default() -> Self {
        Self::Const(0.0)
    }
}

/// The emittion properties.
#[derive(Clone)]
pub struct EmitterProperties {
    /// How long does the particle live for one second.
    pub particle_lifetime: f32,
    /// The inital speed of the emitter.
    pub speed: f32,
    /// The inital scale of the emitter.
    pub scale: Vec2,
    /// The rate of particles per second.
    pub rate: f32,
    /// Describes how particles spawn from the emitter.
    pub spawn_direction: SpawnDirection,
    /// Particles spawn with a random rotation
    pub rotation: ParticleRotation,
    /// The rotational speed of a particle.
    ///
    /// If this value is not 0, then you might want to enable [`Self::random_rotation`].
    pub rotational_speed: f32,
    /// How long does it take for the emitter to expire.
    /// If [`None`] then, the emitter doesn't expire.
    pub expire: Option<f32>,
}

impl Default for EmitterProperties {
    fn default() -> Self {
        Self {
            particle_lifetime: 1.0,
            speed: 1.0,
            scale: Vec2::new(0.2, 0.2),
            rate: 5.0,
            spawn_direction: SpawnDirection::default(),
            expire: None,
            rotation: ParticleRotation::default(),
            rotational_speed: 0.0,
        }
    }
}

struct Particle {
    position: Vec2,
    velocity: Vec2,
    rotation: f32,
    time_alive: f32,
}

/// A particle emitter.
pub struct Emitter {
    /// The texture of particle.
    pub texture: Arc<Texture>,
    /// The properties for the emitter.
    pub prop: EmitterProperties,

    particle_mesh: Mesh,
    particles: VecDeque<Particle>,
    last_spawn: f32,
    id: ControllerID,
    position: Vec2,
    time_alive: f32,
}

impl Emitter {
    /// Creates a new `emitter`.
    /// # Parameters
    /// - `texture`: the particle texture,
    /// - `prop`: the properties of
    pub fn new(texture: Arc<Texture>, prop: EmitterProperties, position: Vec2) -> Self {
        static INNER_ID: AtomicU32 = AtomicU32::new(0);

        let inner_id = INNER_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mesh = Mesh::create_quad(Vec2::one());
        Self {
            position,
            texture,
            prop,
            particle_mesh: mesh,
            last_spawn: 0.0,
            particles: VecDeque::with_capacity(16),
            id: ControllerID::ParticleEmitter(inner_id),
            time_alive: 0.0,
        }
    }

    /// Emits `amount` of particles from `self`.
    /// # Parameters
    /// - `amount`: the amount of particles to spawn
    pub fn emit(&mut self, amount: i32) {
        self.particles.reserve(amount as usize);
        for _ in 0..amount {
            let particle = Particle {
                position: self.position,
                velocity: self.prop.spawn_direction.get_spawn_direction() * self.prop.speed,
                rotation: self.prop.rotation.get_rotation(),
                time_alive: 0.0,
            };

            self.particles.push_back(particle);
        }
    }

    /// Clears all particles from `self`.
    pub fn clear(&mut self) {
        self.particles.clear();
    }

    fn update_particles(&mut self, delta: f32) {
        self.particles.retain_mut(|particle| {
            if particle.time_alive >= self.prop.particle_lifetime {
                return false;
            }

            particle.time_alive += delta;
            particle.position = Vec2::new(
                particle.velocity.x.mul_add(delta, particle.position.x),
                particle.velocity.y.mul_add(delta, particle.position.y),
            );
            particle.rotation = self.prop.rotational_speed.mul_add(delta, particle.rotation);
            true
        });
    }
}

impl Controller for Emitter {
    fn update(&mut self, context: &crate::game::GameContext, state: &mut crate::game::GameState) {
        let f_delta = context.delta as f32;
        self.last_spawn += f_delta;

        self.time_alive += f_delta;
        if self.prop.expire.is_some_and(|e| self.time_alive >= e) {
            state.map.controllers.remove(self.id);
            return;
        }

        let spawn_speed = 1.0 / self.prop.rate;
        if self.last_spawn >= spawn_speed {
            self.emit(1);
            self.last_spawn = 0.0;
        }

        self.update_particles(f_delta);
    }

    fn id(&self) -> ControllerID {
        self.id
    }

    fn hitbox(&self) -> Option<&crate::hitbox::Hitbox> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl HealthController for Emitter {
    fn health(&self) -> Option<f32> {
        None
    }

    fn max_health(&self) -> Option<f32> {
        None
    }

    fn set_health(&mut self, _: f32) {}

    fn set_max_health(&mut self, _: f32) {}
}

impl Positional for Emitter {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn set_position(&mut self, pos: Vec2) {
        self.position = pos;
    }
}

impl Drawable for Emitter {
    fn draw(&self, (): ()) {
        let shader = particle_shader();
        shader.use_prog();
        unsafe {
            gl::ActiveTexture(gl::TEXTURE3);
            gl::BindTexture(gl::TEXTURE_2D, self.texture.0);

            gl::BindVertexArray(self.particle_mesh.vao);
        }

        for particle in &self.particles {
            let model = Mat4::from_translation(particle.position.xyz())
                * Mat4::from_nonuniform_scale(self.prop.scale.xyz())
                * Mat4::from_rotation_z(particle.rotation);
            shader.set_uniform(c"particle.model", &model);

            unsafe {
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
            }
        }
    }
}
