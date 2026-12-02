use feather_vr::prelude::*;

const TURN_SPEED: f32 = 2.5;
const MOVE_SPEED: f32 = 2.0;

pub fn control_player(player: &mut Player, physics: &mut PhysicsManager, hands: &XRHands, delta: f32) {
    if delta <= 0.0 { return; }

    player.turn(-hands.right_controls.thumbstick.x * TURN_SPEED * delta);

    let (body_pos, body_rot) = physics.get_rigid_pos_rot(player.body.rigidbody).unwrap();
    let head = player.head_world();

    // Set body XZ under the head (skip huge jumps, e.g. tracking glitches)
    let gap = Vec2::new(head.x - body_pos.x, head.z - body_pos.z);
    if gap.length() < 0.5 {
        physics.set_rigid_position(Vec3::new(head.x, body_pos.y, head.z), body_rot, true, player.body.rigidbody);
    }

    // Thumbstick movement via velocity
    let look = player.look_yaw();
    let forward = look * Vec3::NEG_Z;
    let right = look * Vec3::X;
    let lstick = hands.left_controls.thumbstick;
    let stick_vel = (forward * lstick.y + right * lstick.x) * MOVE_SPEED;

    let mut v = physics.get_velocity(player.body.rigidbody);
    v.x = stick_vel.x;
    v.z = stick_vel.z;

    if physics.is_grounded(&player.body, player.capsule_half_total()) && hands.right_controls.secondary_button {
        v.y = 5.0;
    }

    physics.set_velocity(player.body.rigidbody, v);

    // Physics hands follow tracked poses
    let (lp, lr) = player.to_world(hands.left_position, hands.left_rotation);
    let (rp, rr) = player.to_world(hands.right_position, hands.right_rotation);
    physics.set_rigid_kinematic_target(lp, lr, player.left_hand.physics_object.rigidbody);
    physics.set_rigid_kinematic_target(rp, rr, player.right_hand.physics_object.rigidbody);
}
