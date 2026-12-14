#[derive(Debug, Clone, Copy)]
pub struct PhysicsConfig {
    pub dir_epsilon: f32,
    pub bar_thickness: f32,
    pub sprint_multiplier: f32,
    pub player_accel_rate: f32,
    pub player_decel_rate: f32,
    pub charge_rate: f32,
    pub kick_cooldown_time: f32,
    pub pass_power_speed_scale: f32,
    pub pass_base_vz: f32,
    pub pass_power_vz_scale: f32,
    pub pass_base_speed: f32,
    pub shoot_power_exponent: f32,
    pub shoot_power_speed_scale: f32,
    pub shoot_base_vz: f32,
    pub shoot_power_vz_scale: f32,
    pub shoot_base_speed: f32,
    pub cross_power_speed_scale: f32,
    pub cross_base_vz: f32,
    pub cross_power_vz_scale: f32,
    pub cross_base_speed: f32,
    pub dribble_offset: f32,
    pub pickup_max_height: f32,
    pub pickup_radius: f32,
    pub gravity: f32,
    pub min_bounce_vz: f32,
    pub bounce_restitution: f32,
    pub bounce_slowing: f32,
    pub grass_friction: f32,
    pub air_drag: f32,
    pub min_ball_vel: f32,
    pub out_error: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            dir_epsilon: 1e-6,
            bar_thickness: 0.5,
            sprint_multiplier: 2.0,
            player_accel_rate: 1.5,
            player_decel_rate: 4.0,
            charge_rate: 1.5,
            kick_cooldown_time: 0.25,
            // kick_base_speed: 5.0,
            // kick_power_speed_scale: 25.0,
            // kick_base_vz: - 2.0,
            // kick_power_vz_scale: 12.0,

            // PASS
            pass_base_speed: 7.0,
            pass_power_speed_scale: 4.0,
            pass_base_vz: 0.0,
            pass_power_vz_scale: 1.7,

            // SHOOT
            shoot_power_exponent: 1.2,
            shoot_base_speed: 7.0,
            shoot_power_speed_scale: 10.0,
            shoot_base_vz: 2.0,
            shoot_power_vz_scale: 15.0,

            // CROSS
            cross_base_speed: 6.0,
            cross_power_speed_scale: 5.0,
            cross_base_vz: 5.0,
            cross_power_vz_scale: 9.0,

            dribble_offset: 0.6,
            pickup_max_height: 1.2,
            pickup_radius: 1.1,
            gravity: 9.81,
            min_bounce_vz: -1.1,
            bounce_restitution: 0.58,
            bounce_slowing: 0.72,
            grass_friction: 7.0,
            air_drag: 0.25,
            min_ball_vel: 0.05,
            out_error: 10.0,
        }
    }
}