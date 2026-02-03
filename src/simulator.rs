use crate::model::specs::{BaseSpecs, InstanceSpecs, State};
use crate::physics::{electromagnetics, mechanics, thermal};
use uom::si::f64::{Time, Length, ElectricCurrent, ElectricPotential};
use uom::si::time::second;
use uom::si::length::meter;
use uom::si::electric_current::ampere;
use uom::si::electric_potential::volt;
use uom::si::electrical_resistance::ohm;
use uom::si::ratio::ratio;
use uom::si::thermodynamic_temperature::kelvin;
use uom::si::velocity::meter_per_second;
use uom::si::acceleration::meter_per_second_squared;
use uom::si::angular_velocity::radian_per_second;
use uom::si::angular_acceleration::radian_per_second_squared;
use uom::si::angle::radian;
use uom::si::force::newton;
use nalgebra::Vector3;

pub struct Simulator {
    pub base_specs: BaseSpecs,
    pub instance_specs: InstanceSpecs,
    pub state: State,
}

impl Simulator {
    pub fn new(base_specs: BaseSpecs, instance_specs: InstanceSpecs, initial_state: State) -> Self {
        Self {
            base_specs,
            instance_specs,
            state: initial_state,
        }
    }

    /// シミュレーションを1ステップ進める
    pub fn step(&mut self, dt: Time) {
        let dt_sec = dt.get::<second>();

        // --- Phase 1: 環境と幾何学の準備 ---
        let z_curr = self.state.z.z;
        let z_val = z_curr.get::<meter>();

        // マップからの値取得
        let mu_val = self.instance_specs.friction_map.get_mu_at(z_val);
        let friction_coeff = uom::si::f64::Ratio::new::<ratio>(mu_val * self.instance_specs.friction_factor.get::<ratio>());

        let core_radius = self.instance_specs.core_shape_map.get_radius_at(z_curr);

        // インダクタンス関連
        let mutual_inductance = self.base_specs.mutual_inductance_map.get_at(z_curr);
        // dM/dz の計算 (簡易微分)
        let dz = Length::new::<meter>(0.001);
        let m_next = self.base_specs.mutual_inductance_map.get_at(z_curr + dz);
        let dmdz = (m_next.get::<uom::si::inductance::henry>() - mutual_inductance.get::<uom::si::inductance::henry>()) / 0.001;

        // --- Phase 2: 電気回路の更新 ---

        // 温度による抵抗更新
        let r_coil = thermal::calculate_resistance_at_temp(
            self.base_specs.coil_resistance_base,
            uom::si::f64::ThermodynamicTemperature::new::<kelvin>(crate::constants::INITIAL_TEMP), // 基準温度
            self.state.temp_coil,
            0.00393 // 銅の温度係数
        );
        let _r_ring = thermal::calculate_resistance_at_temp(
            thermal::update_resistance( // 抵抗率ベースで初期値を補正する場合
                 uom::si::f64::ElectricalResistance::new::<ohm>(0.0), // TODO: 形状から計算が必要
                 self.base_specs.ring_resistivity_base,
                 self.base_specs.ring_resistivity_base // ここでは簡易
            ),
            uom::si::f64::ThermodynamicTemperature::new::<kelvin>(crate::constants::INITIAL_TEMP),
            self.state.temp_ring,
            0.00429 // アルミの温度係数
        );
        // TODO: r_ringの絶対値計算ロジックが不足しているため、一旦stateの値を更新する形にする
        // 実際にはBaseSpecsに基準抵抗を持たせるか、形状から計算する

        self.state.resistance_coil = r_coil;
        // self.state.resistance_ring = r_ring; // 仮

        // インダクタンスの更新 (磁気飽和)
        let l_coil = self.base_specs.self_inductance_map.get_at(self.state.current_coil);
        // リング自己インダクタンス: 100 µH（アルミリング典型値）
        let l_ring = uom::si::f64::Inductance::new::<uom::si::inductance::henry>(1.0e-4);

        // デバッグ用：各値を取得
        let step_num = (self.state.t.get::<second>() / dt_sec) as i32;
        let m_val = mutual_inductance.get::<uom::si::inductance::henry>();
        let l_c = l_coil.get::<uom::si::inductance::henry>();
        let l_r = l_ring.get::<uom::si::inductance::henry>();
        let det = l_c * l_r - m_val * m_val;

        if step_num <= 20 {
            eprintln!("STEP {}: L_coil={:.2e} L_ring={:.2e} M={:.2e} det={:.2e}",
                step_num, l_c, l_r, m_val, det);
            eprintln!("  I_coil={:.4} I_ring={:.4} V_cap={:.4}",
                self.state.current_coil.get::<ampere>(),
                self.state.current_ring.get::<ampere>(),
                self.state.voltage_cap.get::<volt>());
        }

        // 回路方程式
        let (dic_dt, dir_dt, dv_dt) = electromagnetics::calculate_electrical_derivatives(
            self.state.current_coil,
            self.state.current_ring,
            self.state.voltage_cap,
            l_coil,
            self.base_specs.stray_inductance,
            l_ring,
            mutual_inductance,
            dmdz,
            self.state.resistance_coil,
            self.base_specs.nominal_r_circuit + self.instance_specs.r_circuit_offset,
            self.state.resistance_ring,
            self.base_specs.capacitance,
            self.base_specs.thyristor_drop,
            self.state.v.z
        );

        // ローレンツ力
        let f_lorentz = electromagnetics::calculate_force_z(
            self.state.current_coil,
            self.state.current_ring,
            dmdz
        );
        self.state.generated_force_z = f_lorentz;

        // ローレンツ力の詳細ログ
        if step_num <= 3 {
            let i_c = self.state.current_coil.get::<ampere>();
            let i_r = self.state.current_ring.get::<ampere>();
            let f_val = f_lorentz.get::<newton>();
            eprintln!("  Lorentz Force Calc: I_coil={:.6}A, I_ring={:.6}A, dM/dz={:.3e}, F={:.3e}N",
                i_c, i_r, dmdz, f_val);
        }

        // --- Phase 3: 熱力学の更新 ---
        let (dt_coil, _heat_coil) = thermal::calculate_temperature_rise(
            self.state.current_coil,
            self.state.resistance_coil,
            self.base_specs.coil_wire_total_mass,
            self.base_specs.coil_specific_heat,
            dt
        );
        let (dt_ring, heat_ring) = thermal::calculate_temperature_rise(
            self.state.current_ring,
            self.state.resistance_ring,
            self.base_specs.ring_mass_base + self.instance_specs.mass_offset,
            self.base_specs.ring_specific_heat,
            dt
        );

        // uomの加算代入が型推論で失敗する場合があるため、明示的に加算して代入
        self.state.temp_coil = uom::si::f64::ThermodynamicTemperature::new::<kelvin>(
            self.state.temp_coil.get::<kelvin>() + dt_coil.get::<uom::si::temperature_interval::kelvin>()
        );
        self.state.temp_ring = uom::si::f64::ThermodynamicTemperature::new::<kelvin>(
            self.state.temp_ring.get::<kelvin>() + dt_ring.get::<uom::si::temperature_interval::kelvin>()
        );
        self.state.generated_heat_joule = heat_ring; // リングの発熱を記録

        // --- Phase 4: 流体力学の計算 ---
        // マップから取得
        let drag_inertial = self.base_specs.drag_inertial_map.get_at(self.state.theta.x); // 簡易的にX軸回転を使用
        let drag_viscous = self.base_specs.drag_viscous_map.get_at(self.state.theta.x);

        // --- Phase 5: 剛体力学と衝突 ---
        let (contact_force, contact_torque) = mechanics::calculate_contact_forces(
            self.state.z,
            self.state.theta,
            self.state.v,
            self.state.omega,
            self.base_specs.ring_inner_diameter / 2.0,
            uom::si::f64::Length::new::<meter>(crate::constants::RING_HEIGHT),
            core_radius,
            friction_coeff,
            1.0e3, // Stiffness (N/m) - 1e7から削減（異常な加速を防止）
            1.0e2  // Damping (N/(m/s)) - 1e4から削減
        );

        let (acc_linear, acc_angular) = mechanics::calculate_dynamics(
            f_lorentz,
            self.base_specs.ring_mass_base + self.instance_specs.mass_offset,
            self.base_specs.moment_of_inertia,
            self.state.v,
            self.state.theta,
            self.base_specs.gravity,
            self.base_specs.launcher_angle,
            drag_inertial,
            drag_viscous,
            contact_force,
            contact_torque
        );

        // --- Phase 6: 積分と更新 ---

        // 電気
        self.state.current_coil = ElectricCurrent::new::<ampere>(
            self.state.current_coil.get::<ampere>() + dic_dt.get::<ampere>() * dt_sec
        );

        // リング電流：ダイオードによる逆流防止（負値に成らない）
        let new_i_ring = self.state.current_ring.get::<ampere>() + dir_dt.get::<ampere>() * dt_sec;
        self.state.current_ring = ElectricCurrent::new::<ampere>(new_i_ring.max(0.0));

        self.state.voltage_cap = ElectricPotential::new::<volt>(
            self.state.voltage_cap.get::<volt>() + dv_dt.get::<volt>() * dt_sec
        );

        // 運動
        let v_prev = self.state.v;

        // uomのVector3加算が直接できないため、成分ごとに計算して新しいVector3を作る
        // 加速度 (m/s^2) * 時間 (s) = 速度変化 (m/s)
        let v_new_x = self.state.v.x.get::<meter_per_second>() + acc_linear.x.get::<meter_per_second_squared>() * dt_sec;
        let v_new_y = self.state.v.y.get::<meter_per_second>() + acc_linear.y.get::<meter_per_second_squared>() * dt_sec;
        let v_new_z = self.state.v.z.get::<meter_per_second>() + acc_linear.z.get::<meter_per_second_squared>() * dt_sec;
        self.state.v = Vector3::new(
            uom::si::f64::Velocity::new::<meter_per_second>(v_new_x),
            uom::si::f64::Velocity::new::<meter_per_second>(v_new_y),
            uom::si::f64::Velocity::new::<meter_per_second>(v_new_z)
        );

        // 速度 (m/s) * 時間 (s) = 位置変化 (m)
        let z_new_x = self.state.z.x.get::<meter>() + v_prev.x.get::<meter_per_second>() * dt_sec;
        let z_new_y = self.state.z.y.get::<meter>() + v_prev.y.get::<meter_per_second>() * dt_sec;
        let z_new_z = self.state.z.z.get::<meter>() + v_prev.z.get::<meter_per_second>() * dt_sec;
        self.state.z = Vector3::new(
            uom::si::f64::Length::new::<meter>(z_new_x),
            uom::si::f64::Length::new::<meter>(z_new_y),
            uom::si::f64::Length::new::<meter>(z_new_z)
        );

        let omega_prev = self.state.omega;

        // 角加速度 (rad/s^2) * 時間 (s) = 角速度変化 (rad/s)
        let omega_new_x = self.state.omega.x.get::<radian_per_second>() + acc_angular.x.get::<radian_per_second_squared>() * dt_sec;
        let omega_new_y = self.state.omega.y.get::<radian_per_second>() + acc_angular.y.get::<radian_per_second_squared>() * dt_sec;
        let omega_new_z = self.state.omega.z.get::<radian_per_second>() + acc_angular.z.get::<radian_per_second_squared>() * dt_sec;
        self.state.omega = Vector3::new(
            uom::si::f64::AngularVelocity::new::<radian_per_second>(omega_new_x),
            uom::si::f64::AngularVelocity::new::<radian_per_second>(omega_new_y),
            uom::si::f64::AngularVelocity::new::<radian_per_second>(omega_new_z)
        );

        // 角速度 (rad/s) * 時間 (s) = 角度変化 (rad)
        let theta_new_x = self.state.theta.x.get::<radian>() + omega_prev.x.get::<radian_per_second>() * dt_sec;
        let theta_new_y = self.state.theta.y.get::<radian>() + omega_prev.y.get::<radian_per_second>() * dt_sec;
        let theta_new_z = self.state.theta.z.get::<radian>() + omega_prev.z.get::<radian_per_second>() * dt_sec;
        self.state.theta = Vector3::new(
            uom::si::f64::Angle::new::<radian>(theta_new_x),
            uom::si::f64::Angle::new::<radian>(theta_new_y),
            uom::si::f64::Angle::new::<radian>(theta_new_z)
        );

        self.state.t += dt;
    }
}
