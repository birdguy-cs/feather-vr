use glam::Quat;
use rapier3d::{parry::query::Ray, prelude::*};
use wgpu::naga::MathFunction::Radians;

use crate::models::Model;

pub static mut GRAVITY: Vector3 = Vector::new(0.0, -9.81, 0.0);

pub struct PhysicsObject {
    pub collider: ColliderHandle,
    pub rigidbody: RigidBodyHandle,
    pub layer: usize,
    pub ignored_layers: Vec<usize>,
}

impl PhysicsObject {
    pub fn interaction_groups(&self) -> InteractionGroups {
        assert!(self.layer < 32, "Rapier supports at most 32 layers");

        let membership = Group::from_bits_truncate(1u32 << self.layer);

        let mut filter = Group::ALL;
        for &l in &self.ignored_layers {
            filter.remove(Group::from_bits_truncate(1u32 << l));
        }

        InteractionGroups::new(membership, filter, InteractionTestMode::And)
    }

    pub fn apply_layers(&self, colliders: &mut ColliderSet) {
        if let Some(c) = colliders.get_mut(self.collider) {
            c.set_collision_groups(self.interaction_groups());
        }
    }
}

pub struct PhysicsManager {
    pub rigid_body_set: RigidBodySet,
    pub collider_set: ColliderSet,
    integration_parameters: IntegrationParameters,
    physics_pipeline: PhysicsPipeline,
    island_manager: IslandManager,
    broad_phase: BroadPhaseBvh,
    narrow_phase: NarrowPhase,
    impulse_joint_set: ImpulseJointSet,
    multibody_joint_set: MultibodyJointSet,
    ccd_solver: CCDSolver,
    physics_hooks: (),
    event_handler: (),
}

impl PhysicsManager {
    pub fn new() -> PhysicsManager {
        // Create all structures necessary for physics simulation
        let rigid_body_set = RigidBodySet::new();
        let collider_set = ColliderSet::new();
        let integration_parameters = IntegrationParameters::default();
        let physics_pipeline = PhysicsPipeline::new();
        let island_manager = IslandManager::new();
        let broad_phase = DefaultBroadPhase::new();
        let narrow_phase = NarrowPhase::new();
        let impulse_joint_set = ImpulseJointSet::new();
        let multibody_joint_set = MultibodyJointSet::new();
        let ccd_solver = CCDSolver::new();
        let physics_hooks = ();
        let event_handler = ();

        let physics_manager = PhysicsManager {
            rigid_body_set,
            collider_set,
            integration_parameters,
            physics_pipeline,
            island_manager,
            broad_phase,
            narrow_phase,
            impulse_joint_set,
            multibody_joint_set,
            ccd_solver,
            physics_hooks,
            event_handler,
        };

        physics_manager
    }

    pub fn physics_tick(&mut self) {
        self.physics_pipeline.step(
            unsafe { GRAVITY },
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.rigid_body_set,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            &mut self.ccd_solver,
            &self.physics_hooks,
            &self.event_handler,
        );
    }

    pub fn set_rigid_position(&mut self, position: Vec3, rotation: Quat, wake_up: bool, rb: RigidBodyHandle) {
        let pose = Pose3::from_parts(position, rotation);

        if let Some(rb) = self.rigid_body_set.get_mut(rb) {
            rb.set_position(pose, wake_up);
        }
    }

    pub fn set_rigid_kinematic_target(&mut self, position: Vec3, rotation: Quat, rb: RigidBodyHandle) {
        let pose = Pose3::from_parts(position, rotation);
        if let Some(rb) = self.rigid_body_set.get_mut(rb) {
            rb.set_next_kinematic_position(pose);
        }
    }

    pub fn get_rigid_pos_rot(&self, rb: RigidBodyHandle) -> Option<(Vec3, Quat)> {
        if let Some(rb) = self.rigid_body_set.get(rb) {
            let pos = rb.position();

            return Some((pos.translation, pos.rotation));
        }

        None
    }

    pub fn set_velocity(&mut self, handle: RigidBodyHandle, vel: Vec3) {
        if let Some(rb) = self.rigid_body_set.get_mut(handle) {
            rb.set_linvel(vel, true); // true = wake the body up
        }
    }

    pub fn get_velocity(&self, handle: RigidBodyHandle) -> Vec3 {
        self.rigid_body_set[handle].linvel().clone().into()
    }

    pub fn is_grounded(&self, obj: &PhysicsObject, half_total: f32) -> bool {
        let rb = &self.rigid_body_set[obj.rigidbody];
        let p = rb.translation();

        // Start slightly above the capsule's bottom, cast down a bit past it
        let start_offset = half_total - 0.05;
        let max_dist = 0.1; // 5 cm inside + 5 cm below the bottom

        let ray = Ray::new(Vector3::new(p.x, p.y - start_offset, p.z), Vector3::new(0.0, -1.0, 0.0));

        let filter = QueryFilter::default()
            .exclude_rigid_body(obj.rigidbody)          // not ourselves
            .groups(obj.interaction_groups())           // respect layers (skips hands)
            .exclude_sensors();

        let query = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.rigid_body_set,
            &self.collider_set,
            filter,
        );
    
        query.cast_ray(&ray, 0.1, true).is_some()
    }

    pub fn create_new_generic_capsule(&mut self, position: Vec3, rotation: Vec3, height_and_radius: (f32, f32), layer: usize, ignored_layers: Vec<usize>) -> PhysicsObject {
        let rigid_body = RigidBodyBuilder::dynamic()
            .translation(position)
            .enabled_rotations(false, false, false)
            .linear_damping(0.0)
            .ccd_enabled(true)
            .build();

        let half_height = (height_and_radius.0 / 2.0 - height_and_radius.1).max(0.0);
        let collider = ColliderBuilder::capsule_y(half_height, height_and_radius.1)
            .friction(0.0)
            .friction_combine_rule(CoefficientCombineRule::Min)
            .build();
    
        let rigid_body_handle = self.rigid_body_set.insert(rigid_body);
    
        let collider_handle =
            self.collider_set
                .insert_with_parent(collider, rigid_body_handle, &mut self.rigid_body_set);

        let object = PhysicsObject { collider: collider_handle, rigidbody: rigid_body_handle, layer, ignored_layers };

        object.apply_layers(&mut self.collider_set);

        object
    }

    pub fn create_new_object(&mut self, position: Vec3, rotation: Vec3, layer: usize, ignored_layers: Vec<usize>, kinematic: bool, model: Model) -> PhysicsObject {
        let rigid_body = if kinematic {
            RigidBodyBuilder::kinematic_position_based()
                .translation(position)
                .rotation(rotation)
                .build()
        } else {
            RigidBodyBuilder::dynamic()
                .translation(position)
                .rotation(rotation)
                .ccd_enabled(true) // stops fast objects tunnelling through thin floors
                .build()
        };
    
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
    
        for mesh in &model.meshes {
            let vertex_offset = vertices.len() as u32;
    
            vertices.extend(
                mesh.vertices
                    .iter()
                    .map(|v| [
                        v[0] * model.scale.x,
                        v[1] * model.scale.y,
                        v[2] * model.scale.z,
                    ]),
            );
    
            indices.extend(mesh.indices.iter().map(|index| index + vertex_offset));
        }
    
        let points: Vec<Vector> = vertices
            .iter()
            .map(|p| Vector::new(p[0], p[1], p[2]))
            .collect();
    
        let collider = if kinematic {
            // Static / kinematic world geometry (floor, walls, hands): exact mesh is fine
            let triangles: Vec<[u32; 3]> = indices
                .chunks_exact(3)
                .map(|i| [i[0], i[1], i[2]])
                .collect();
    
            ColliderBuilder::trimesh(points, triangles).expect("Failed to create trimesh")
        } else {
            // Dynamic objects need a solid shape with real volume (mass, inertia, stable contacts)
            ColliderBuilder::convex_hull(&points)
                .expect("Failed to create convex hull")
                .friction(0.7)
                .restitution(0.3)
        };
    
        let rigid_body_handle = self.rigid_body_set.insert(rigid_body);
    
        let collider_handle =
            self.collider_set
                .insert_with_parent(collider, rigid_body_handle, &mut self.rigid_body_set);

        let object = PhysicsObject { collider: collider_handle, rigidbody: rigid_body_handle, layer, ignored_layers };

        object.apply_layers(&mut self.collider_set);

        object
    }
}
