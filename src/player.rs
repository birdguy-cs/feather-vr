use glam::{Quat, Vec3};

use crate::{PhysicsManager, XRHands, physics_manager::{self, PhysicsObject}, world::GameObject};

pub struct Player {
    pub stage_head: (Vec3, Quat),

    pub rig_origin: Vec3,
    pub rig_yaw: Quat,
    pub height_and_radius: (f32, f32),

    pub body: PhysicsObject,

    pub left_hand: GameObject,
    pub right_hand: GameObject,
}

impl Player {
    pub fn new(left_hand: GameObject, right_hand: GameObject, body: PhysicsObject, height_and_radius: (f32, f32), rig_origin: Vec3) -> Player {
        Player {
            stage_head: (Vec3::ZERO, Quat::IDENTITY),

            rig_origin,

            rig_yaw: Quat::IDENTITY,

            height_and_radius,

            body,

            left_hand,
            right_hand,
        }
    }

    pub fn capsule_half_total(&self) -> f32 {
        self.height_and_radius.0 / 2.0
    }

    pub fn to_world(&self, pos: Vec3, rot: Quat) -> (Vec3, Quat) {
        (self.rig_origin + self.rig_yaw * pos, self.rig_yaw * rot)
    }

    pub fn head_world(&self) -> Vec3 {
        self.rig_origin + self.rig_yaw * self.stage_head.0
    }

    pub fn look(&self) -> Quat {
        self.rig_yaw * self.stage_head.1
    }

    pub fn look_yaw(&self) -> Quat {
        self.rig_yaw * Self::fix_y_rotation(self.stage_head.1)
    }

    pub fn turn(&mut self, yaw_delta: f32) {
        let head = self.head_world();
        self.rig_yaw = Self::fix_y_rotation(Quat::from_rotation_y(yaw_delta) * self.rig_yaw);
        self.rig_origin = head - self.rig_yaw * self.stage_head.0;
    }

    fn sync_rig_to_body(&mut self, physics_manager: &PhysicsManager) {
        let (body_pos, _) = physics_manager.get_rigid_pos_rot(self.body.rigidbody).unwrap();
        let head = self.head_world();

        self.rig_origin.x += body_pos.x - head.x;
        self.rig_origin.z += body_pos.z - head.z;
        self.rig_origin.y = body_pos.y - self.capsule_half_total();
    }

    pub fn update_visuals(&mut self, physics: &PhysicsManager, hands: &XRHands) {
        self.sync_rig_to_body(physics);

        let (lp, lr) = self.to_world(hands.left_position, hands.left_rotation);
        let (rp, rr) = self.to_world(hands.right_position, hands.right_rotation);
        self.left_hand.model.position = lp;
        self.left_hand.model.rotation = lr;
        self.right_hand.model.position = rp;
        self.right_hand.model.rotation = rr;
    }


    pub fn fix_y_rotation(q: Quat) -> Quat {
        let t = Quat::from_xyzw(0.0, q.y, 0.0, q.w);
        if t.length_squared() < 1e-8 { Quat::IDENTITY } else { t.normalize() }
    }
}
