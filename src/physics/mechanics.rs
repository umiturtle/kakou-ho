use nalgebra::Vector3;
use uom::si::f64::{
    Acceleration, Angle, AngularVelocity, Force, Length, LinearMassDensity, Mass, MassRate, Ratio, Velocity, Torque, MomentOfInertia
};
use uom::si::force::newton;
use uom::si::acceleration::meter_per_second_squared;
use uom::si::angle::radian;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;
use uom::si::torque::newton_meter;
use uom::si::angular_velocity::radian_per_second;
use uom::si::moment_of_inertia::kilogram_square_meter;

/// 衝突点情報
pub struct ContactPoint {
    pub position: Vector3<Length>, // ワールド座標
    pub normal: Vector3<f64>, // 法線ベクトル (内向き)
    pub penetration: Length, // めり込み深さ
    pub relative_velocity: Vector3<Velocity>, // 相対速度
}

/// 8点モデルによる衝突判定と反力・摩擦力の計算
/// 戻り値: (合力, 合トルク)
pub fn calculate_contact_forces(
    ring_center: Vector3<Length>,
    ring_rotation: Vector3<Angle>, // Euler angles (roll, pitch, yaw) or Quaternion
    ring_velocity: Vector3<Velocity>,
    ring_angular_velocity: Vector3<AngularVelocity>,
    ring_inner_radius: Length,
    ring_height: Length,
    core_radius: Length,
    friction_coeff: Ratio,
    stiffness: f64, // バネ定数 (N/m)
    damping: f64, // 減衰係数 (N/(m/s))
) -> (Vector3<Force>, Vector3<Torque>) {
    let mut total_force = Vector3::new(Force::new::<newton>(0.0), Force::new::<newton>(0.0), Force::new::<newton>(0.0));
    let mut total_torque = Vector3::new(Torque::new::<newton_meter>(0.0), Torque::new::<newton_meter>(0.0), Torque::new::<newton_meter>(0.0));

    // リングの代表点 (上下端の円周上の点)
    // 上面: z = +h/2, 下面: z = -h/2
    // 円周上: 45度刻みで8点ずつ、計16点などを配置
    let num_points = 8;
    let h_half = ring_height.get::<meter>() / 2.0;
    let r_inner = ring_inner_radius.get::<meter>();
    let r_core = core_radius.get::<meter>();
    let mu = friction_coeff.get::<uom::si::ratio::ratio>();

    // 簡易的な回転行列 (本来はQuaternion推奨)
    // ここでは微小角と仮定して近似するか、あるいは真面目に回転行列を作る
    // 今回はZ軸周りの回転は無視し、X, Y軸周りの傾きのみ考慮する簡易実装とする
    let theta_x = ring_rotation.x.get::<radian>();
    let theta_y = ring_rotation.y.get::<radian>();

    for i in 0..num_points {
        let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_points as f64);
        let cos_a = angle.cos();
        let sin_a = angle.sin();

        // ローカル座標での点 (上下2セット)
        for z_sign in [-1.0, 1.0] {
            let local_x = r_inner * cos_a;
            let local_y = r_inner * sin_a;
            let local_z = h_half * z_sign;

            // ワールド座標への変換 (回転 + 並進)
            // R * p + T
            // 簡易回転: Rx * Ry * p
            // Ry (Y軸回転):
            // x' = x cos - z sin
            // z' = x sin + z cos
            let x1 = local_x * theta_y.cos() - local_z * theta_y.sin();
            let z1 = local_x * theta_y.sin() + local_z * theta_y.cos();
            let y1 = local_y;

            // Rx (X軸回転):
            // y'' = y' cos - z' sin
            // z'' = y' sin + z' cos
            let y2 = y1 * theta_x.cos() - z1 * theta_x.sin();
            let z2 = y1 * theta_x.sin() + z1 * theta_x.cos();
            let x2 = x1;

            let world_pos_x = ring_center.x.get::<meter>() + x2;
            let world_pos_y = ring_center.y.get::<meter>() + y2;
            let world_pos_z = ring_center.z.get::<meter>() + z2;

            // 1. 鉄心との衝突判定 (XY平面での距離がコア半径より小さいか)
            // コアは (0, 0) 中心と仮定
            let dist_sq = world_pos_x * world_pos_x + world_pos_y * world_pos_y;
            let dist = dist_sq.sqrt();

            if dist < r_core {
                // めり込み発生
                let penetration = r_core - dist;

                // 法線ベクトル (接触点から中心へ向かう方向 = 押し返す方向)
                // コア中心(0,0)から接触点(x,y)へのベクトルは (x,y)。
                // 逆にコアからリングを押し返す力は、中心から外向き。
                // リング内面がコア外面に当たっているので、リングは「外側」に押される。
                let normal_x = world_pos_x / dist;
                let normal_y = world_pos_y / dist;
                let normal = Vector3::new(normal_x, normal_y, 0.0);

                // 接触点での速度
                // v_point = v_cm + omega x r
                let r_vec = Vector3::new(x2, y2, z2); // 重心からの位置ベクトル
                let v_cm = Vector3::new(
                    ring_velocity.x.get::<meter_per_second>(),
                    ring_velocity.y.get::<meter_per_second>(),
                    ring_velocity.z.get::<meter_per_second>()
                );
                let omega = Vector3::new(
                    ring_angular_velocity.x.get::<radian_per_second>(),
                    ring_angular_velocity.y.get::<radian_per_second>(),
                    ring_angular_velocity.z.get::<radian_per_second>()
                );
                let v_rot = omega.cross(&r_vec);
                let v_point = v_cm + v_rot;

                // 垂直抗力 Fn = k * penetration - c * v_normal
                let v_normal_mag = v_point.dot(&normal);
                let f_normal_mag = (stiffness * penetration - damping * v_normal_mag).max(0.0);
                let f_normal = normal * f_normal_mag;

                // 摩擦力 Ff = -mu * Fn * v_tangent / |v_tangent|
                let v_tangent = v_point - normal * v_normal_mag;
                let v_tangent_mag = v_tangent.norm();
                let f_friction = if v_tangent_mag > 1e-6 {
                    -v_tangent * (mu * f_normal_mag / v_tangent_mag)
                } else {
                    Vector3::zeros()
                };

                let f_total_point = f_normal + f_friction;

                // 力とトルクの加算
                total_force += Vector3::new(
                    Force::new::<newton>(f_total_point.x),
                    Force::new::<newton>(f_total_point.y),
                    Force::new::<newton>(f_total_point.z)
                );

                let torque_point = r_vec.cross(&f_total_point);
                total_torque += Vector3::new(
                    Torque::new::<newton_meter>(torque_point.x),
                    Torque::new::<newton_meter>(torque_point.y),
                    Torque::new::<newton_meter>(torque_point.z)
                );
            }

            // 2. 床（スペーサー）との衝突判定
            // z = 0 が床面と仮定 (初期位置が0なので、少し下 -0.001 などを床とするか、
            // あるいはリングの下端が z_floor に達したら衝突とする)
            // ここでは z_floor = -0.005 (5mm下) とする
            let z_floor = -0.005;
            if world_pos_z < z_floor {
                let penetration = z_floor - world_pos_z;
                let normal = Vector3::new(0.0, 0.0, 1.0); // 上向き

                // 接触点での速度
                let r_vec = Vector3::new(x2, y2, z2);
                let v_cm = Vector3::new(
                    ring_velocity.x.get::<meter_per_second>(),
                    ring_velocity.y.get::<meter_per_second>(),
                    ring_velocity.z.get::<meter_per_second>()
                );
                let omega = Vector3::new(
                    ring_angular_velocity.x.get::<radian_per_second>(),
                    ring_angular_velocity.y.get::<radian_per_second>(),
                    ring_angular_velocity.z.get::<radian_per_second>()
                );
                let v_rot = omega.cross(&r_vec);
                let v_point = v_cm + v_rot;

                // 垂直抗力
                let v_normal_mag = v_point.dot(&normal);
                let f_normal_mag = (stiffness * penetration - damping * v_normal_mag).max(0.0);
                let f_normal = normal * f_normal_mag;

                // 摩擦力 (床との摩擦)
                let v_tangent = v_point - normal * v_normal_mag;
                let v_tangent_mag = v_tangent.norm();
                let f_friction = if v_tangent_mag > 1e-6 {
                    -v_tangent * (mu * f_normal_mag / v_tangent_mag)
                } else {
                    Vector3::zeros()
                };

                let f_total_point = f_normal + f_friction;

                total_force += Vector3::new(
                    Force::new::<newton>(f_total_point.x),
                    Force::new::<newton>(f_total_point.y),
                    Force::new::<newton>(f_total_point.z)
                );

                let torque_point = r_vec.cross(&f_total_point);
                total_torque += Vector3::new(
                    Torque::new::<newton_meter>(torque_point.x),
                    Torque::new::<newton_meter>(torque_point.y),
                    Torque::new::<newton_meter>(torque_point.z)
                );
            }
        }
    }

    (total_force, total_torque)
}

/// 運動方程式を解いて加速度を計算する (更新版)
pub fn calculate_dynamics(
    force_lorentz_z: Force,
    mass: Mass,
    moment_of_inertia: MomentOfInertia,
    velocity: Vector3<Velocity>,
    _theta: Vector3<Angle>,
    gravity: Acceleration,
    launcher_angle: Vector3<Angle>,
    drag_inertial: LinearMassDensity,
    drag_viscous: MassRate,
    contact_force: Vector3<Force>,
    contact_torque: Vector3<Torque>,
) -> (Vector3<Acceleration>, Vector3<uom::si::f64::AngularAcceleration>) {
    let g = gravity.get::<meter_per_second_squared>();
    let m = mass.get::<uom::si::mass::kilogram>();
    let i_moment = moment_of_inertia.get::<kilogram_square_meter>();

    // 重力
    let pitch = launcher_angle.y.get::<radian>();
    let g_z = -g * pitch.sin();
    let g_y = -g * pitch.cos();
    let f_gravity = Vector3::new(0.0, m * g_y, m * g_z);

    // ローレンツ力
    let f_lorentz_val = force_lorentz_z.get::<newton>();
    let f_lorentz = Vector3::new(0.0, 0.0, f_lorentz_val);

    // 空気抵抗
    let v_z = velocity.z.get::<meter_per_second>();
    let k1 = drag_viscous.get::<uom::si::mass_rate::kilogram_per_second>();
    let k2 = drag_inertial.get::<uom::si::linear_mass_density::kilogram_per_meter>();
    let f_drag_z = -(k1 * v_z + k2 * v_z.abs() * v_z);
    let f_drag = Vector3::new(0.0, 0.0, f_drag_z);

    // 合力
    let f_contact_val = Vector3::new(
        contact_force.x.get::<newton>(),
        contact_force.y.get::<newton>(),
        contact_force.z.get::<newton>()
    );

    let f_total = f_gravity + f_lorentz + f_drag + f_contact_val;

    // 加速度計算の詳細ログ
    static mut STEP_NUM: i32 = 0;
    unsafe {
        STEP_NUM += 1;
        if STEP_NUM <= 5 {
            eprintln!("\n[DYNAMICS STEP {}]", STEP_NUM);
            eprintln!("  Forces:");
            eprintln!("    Gravity: {:.3e} N (z-component: {:.3e})", f_gravity.norm(), f_gravity.z);
            eprintln!("    Lorentz: {:.3e} N", f_lorentz_val);
            eprintln!("    Drag: {:.3e} N", f_drag.norm());
            eprintln!("    Contact: {:.3e} N", f_contact_val.norm());
            eprintln!("    Total: {:.3e} N", f_total.norm());
            eprintln!("  Acceleration:");
            let a_z = f_total.z / m;
            eprintln!("    a_z = {:.3e} m/s² (total_z={:.3e} / m={:.3e})", a_z, f_total.z, m);
        }
    }

    // 並進加速度
    let a = f_total / m;

    // 回転運動 (Eulerの運動方程式: I * domega/dt + omega x (I * omega) = tau)
    // ここではジャイロ効果を無視し、単純に I * alpha = tau とする (対角行列近似)
    let tau = Vector3::new(
        contact_torque.x.get::<newton_meter>(),
        contact_torque.y.get::<newton_meter>(),
        contact_torque.z.get::<newton_meter>()
    );

    // Ixx = Iyy = i_moment, Izz = 2*i_moment (円環近似)
    let alpha_x = tau.x / i_moment;
    let alpha_y = tau.y / i_moment;
    let alpha_z = tau.z / (2.0 * i_moment);

    (
        Vector3::new(
            Acceleration::new::<meter_per_second_squared>(a.x),
            Acceleration::new::<meter_per_second_squared>(a.y),
            Acceleration::new::<meter_per_second_squared>(a.z)
        ),
        Vector3::new(
            uom::si::f64::AngularAcceleration::new::<uom::si::angular_acceleration::radian_per_second_squared>(alpha_x),
            uom::si::f64::AngularAcceleration::new::<uom::si::angular_acceleration::radian_per_second_squared>(alpha_y),
            uom::si::f64::AngularAcceleration::new::<uom::si::angular_acceleration::radian_per_second_squared>(alpha_z)
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use uom::si::force::newton;
    use uom::si::mass::kilogram;
    use uom::si::moment_of_inertia::kilogram_square_meter;
    use uom::si::linear_mass_density::kilogram_per_meter;
    use uom::si::mass_rate::kilogram_per_second;
    use uom::si::ratio::ratio;
    use uom::si::angle::degree;

    #[test]
    fn test_calculate_dynamics_lorentz_force_only() {
        let f_lorentz = Force::new::<newton>(100.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::new(
            Velocity::new::<meter_per_second>(0.0),
            Velocity::new::<meter_per_second>(0.0),
            Velocity::new::<meter_per_second>(0.0)
        );
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(9.8);
        let launcher_angle = Vector3::new(
            Angle::new::<radian>(0.0),
            Angle::new::<radian>(0.0),
            Angle::new::<radian>(0.0)
        );
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.0);
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.0);
        let contact_force = Vector3::new(
            Force::new::<newton>(0.0),
            Force::new::<newton>(0.0),
            Force::new::<newton>(0.0)
        );
        let contact_torque = Vector3::zeros();

        let (acc, _) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // a_z = F_z / m (重力はゼロ角度なのでy方向)
        let expected_acc_z = 100.0 / 0.01; // 10000 m/s^2
        assert!((acc.z.get::<meter_per_second_squared>() - expected_acc_z).abs() < 1e-6);
    }

    #[test]
    fn test_calculate_dynamics_gravity_horizontal() {
        let f_lorentz = Force::new::<newton>(0.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::zeros();
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(9.8);
        let launcher_angle = Vector3::new(
            Angle::new::<radian>(0.0),
            Angle::new::<radian>(0.0), // 水平
            Angle::new::<radian>(0.0)
        );
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.0);
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.0);
        let contact_force = Vector3::zeros();
        let contact_torque = Vector3::zeros();

        let (acc, _) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // 水平なので重力はy方向のみ
        let expected_acc_y = -9.8;
        assert!((acc.y.get::<meter_per_second_squared>() - expected_acc_y).abs() < 1e-6);
        assert_eq!(acc.z.get::<meter_per_second_squared>(), 0.0);
    }

    #[test]
    fn test_calculate_dynamics_gravity_45deg() {
        let f_lorentz = Force::new::<newton>(0.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::zeros();
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(9.8);
        let launcher_angle = Vector3::new(
            Angle::new::<radian>(0.0),
            Angle::new::<degree>(45.0),
            Angle::new::<radian>(0.0)
        );
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.0);
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.0);
        let contact_force = Vector3::zeros();
        let contact_torque = Vector3::zeros();

        let (acc, _) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // 45度なのでy,z成分に分解
        let angle_rad = 45.0_f64.to_radians();
        let expected_acc_y = -9.8 * angle_rad.cos();
        let expected_acc_z = -9.8 * angle_rad.sin();

        assert!((acc.y.get::<meter_per_second_squared>() - expected_acc_y).abs() < 1e-6);
        assert!((acc.z.get::<meter_per_second_squared>() - expected_acc_z).abs() < 1e-6);
    }

    #[test]
    fn test_calculate_dynamics_drag_force() {
        let f_lorentz = Force::new::<newton>(0.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::new(
            Velocity::new::<meter_per_second>(0.0),
            Velocity::new::<meter_per_second>(0.0),
            Velocity::new::<meter_per_second>(10.0)
        );
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(0.0);
        let launcher_angle = Vector3::zeros();
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.01);
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.001);
        let contact_force = Vector3::zeros();
        let contact_torque = Vector3::zeros();

        let (acc, _) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // 抵抗力は速度と逆向き
        // F_drag = -(k1*v + k2*v*|v|) = -(0.01*10 + 0.001*10*10) = -(0.1 + 0.1) = -0.2
        let expected_drag = -(0.01 * 10.0 + 0.001 * 10.0 * 10.0);
        let expected_acc_z = expected_drag / 0.01;

        assert!((acc.z.get::<meter_per_second_squared>() - expected_acc_z).abs() < 1e-6);
        assert!(acc.z.get::<meter_per_second_squared>() < 0.0); // 減速
    }

    #[test]
    fn test_calculate_dynamics_contact_force() {
        let f_lorentz = Force::new::<newton>(0.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::zeros();
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(0.0);
        let launcher_angle = Vector3::zeros();
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.0);
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.0);
        let contact_force = Vector3::new(
            Force::new::<newton>(1.0),
            Force::new::<newton>(2.0),
            Force::new::<newton>(3.0)
        );
        let contact_torque = Vector3::zeros();

        let (acc, _) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // a = F / m
        assert!((acc.x.get::<meter_per_second_squared>() - 1.0 / 0.01).abs() < 1e-6);
        assert!((acc.y.get::<meter_per_second_squared>() - 2.0 / 0.01).abs() < 1e-6);
        assert!((acc.z.get::<meter_per_second_squared>() - 3.0 / 0.01).abs() < 1e-6);
    }

    #[test]
    fn test_calculate_dynamics_angular_acceleration() {
        let f_lorentz = Force::new::<newton>(0.0);
        let mass = Mass::new::<kilogram>(0.01);
        let moment = MomentOfInertia::new::<kilogram_square_meter>(1.0e-5);
        let velocity = Vector3::zeros();
        let theta = Vector3::zeros();
        let gravity = Acceleration::new::<meter_per_second_squared>(0.0);
        let launcher_angle = Vector3::zeros();
        let drag_inertial = LinearMassDensity::new::<kilogram_per_meter>(0.0);
        let drag_viscous = MassRate::new::<kilogram_per_second>(0.0);
        let contact_force = Vector3::zeros();
        let contact_torque = Vector3::new(
            Torque::new::<newton_meter>(1.0e-4),
            Torque::new::<newton_meter>(2.0e-4),
            Torque::new::<newton_meter>(3.0e-4)
        );

        let (_, ang_acc) = calculate_dynamics(
            f_lorentz, mass, moment, velocity, theta, gravity, launcher_angle,
            drag_inertial, drag_viscous, contact_force, contact_torque
        );

        // alpha = tau / I
        let expected_alpha_x = 1.0e-4 / 1.0e-5;
        let expected_alpha_y = 2.0e-4 / 1.0e-5;
        let expected_alpha_z = 3.0e-4 / (2.0 * 1.0e-5);

        assert!((ang_acc.x.get::<uom::si::angular_acceleration::radian_per_second_squared>() - expected_alpha_x).abs() < 1e-6);
        assert!((ang_acc.y.get::<uom::si::angular_acceleration::radian_per_second_squared>() - expected_alpha_y).abs() < 1e-6);
        assert!((ang_acc.z.get::<uom::si::angular_acceleration::radian_per_second_squared>() - expected_alpha_z).abs() < 1e-6);
    }

    #[test]
    fn test_contact_forces_no_penetration() {
        let ring_center = Vector3::new(
            Length::new::<meter>(0.0),
            Length::new::<meter>(0.0),
            Length::new::<meter>(0.01)
        );
        let ring_rotation = Vector3::zeros();
        let ring_velocity = Vector3::zeros();
        let ring_angular_velocity = Vector3::zeros();
        let ring_inner_radius = Length::new::<meter>(0.008);
        let ring_height = Length::new::<meter>(0.01);
        let core_radius = Length::new::<meter>(0.005); // リング内径より小さい
        let friction_coeff = uom::si::f64::Ratio::new::<ratio>(0.3);

        let (force, torque) = calculate_contact_forces(
            ring_center, ring_rotation, ring_velocity, ring_angular_velocity,
            ring_inner_radius, ring_height, core_radius, friction_coeff,
            1.0e7, 1.0e4
        );

        // めり込みなしなら力もゼロ
        assert_eq!(force.x.get::<newton>(), 0.0);
        assert_eq!(force.y.get::<newton>(), 0.0);
        assert_eq!(force.z.get::<newton>(), 0.0);
        assert_eq!(torque.x.get::<newton_meter>(), 0.0);
    }

    #[test]
    fn test_contact_forces_with_penetration() {
        let ring_center = Vector3::new(
            Length::new::<meter>(0.0),
            Length::new::<meter>(0.0),
            Length::new::<meter>(0.01)
        );
        let ring_rotation = Vector3::zeros();
        let ring_velocity = Vector3::zeros();
        let ring_angular_velocity = Vector3::zeros();
        let ring_inner_radius = Length::new::<meter>(0.008);
        let ring_height = Length::new::<meter>(0.01);
        let core_radius = Length::new::<meter>(0.009); // リング内径より大きい
        let friction_coeff = uom::si::f64::Ratio::new::<ratio>(0.3);

        let (force, _) = calculate_contact_forces(
            ring_center, ring_rotation, ring_velocity, ring_angular_velocity,
            ring_inner_radius, ring_height, core_radius, friction_coeff,
            1.0e7, 1.0e4
        );

        // めり込みありなら反力が発生
        let total_force = (force.x.get::<newton>().powi(2) +
                          force.y.get::<newton>().powi(2) +
                          force.z.get::<newton>().powi(2)).sqrt();
        assert!(total_force > 0.0);
    }
}
