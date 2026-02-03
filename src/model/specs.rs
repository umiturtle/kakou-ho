use nalgebra::Vector3;
use crate::model::friction::FrictionMap;
use crate::model::core::{CoreShapeMap, MutualInductanceMap, SelfInductanceMap};
use crate::model::aerodynamic::AerodynamicMap;
use crate::config::SimConfig;
use uom::si::f64::{
    Acceleration, Angle, AngularVelocity, Area, Capacitance, ElectricCurrent,
    ElectricPotential, ElectricalResistance, ElectricalResistivity, Force, Inductance,
    Length, LinearMassDensity, MagneticFluxDensity, Mass, MassDensity,
    MassRate, MomentOfInertia, Ratio, SpecificHeatCapacity, ThermodynamicTemperature, Time, Velocity, Energy
};
use uom::si::time::second;
use uom::si::force::newton;
use uom::si::energy::joule;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;
use uom::si::angle::{radian, degree};
use uom::si::angular_velocity::radian_per_second;
use uom::si::electric_current::ampere;
use uom::si::electric_potential::volt;
use uom::si::electrical_resistance::ohm;
use uom::si::inductance::henry;
use uom::si::capacitance::farad;
use uom::si::mass::kilogram;
use uom::si::mass_density::kilogram_per_cubic_meter;
use uom::si::specific_heat_capacity::joule_per_kilogram_kelvin;
use uom::si::electrical_resistivity::ohm_meter;
use uom::si::acceleration::meter_per_second_squared;
use uom::si::thermodynamic_temperature::kelvin;

/// シミュレーションの状態
#[derive(Clone, Debug)]
pub struct State {
    /// 経過時間(s)
    pub t: Time,
    /// 位置(x,y,z)(m)
    pub z: Vector3<Length>,
    /// 速度(x,y,z)(m/s)
    pub v: Vector3<Velocity>,
    /// 傾き(x,y,z)(rad)
    pub theta: Vector3<Angle>,
    /// 角速度(x,y,z)(rad/s)
    pub omega: Vector3<AngularVelocity>,
    /// コイル電流(A)
    pub current_coil: ElectricCurrent,
    /// リング誘導電流(A)
    pub current_ring: ElectricCurrent,
    /// コンデンサ電圧(V)
    pub voltage_cap: ElectricPotential,

    /// 現在のコイル温度
    pub temp_coil: ThermodynamicTemperature,
    /// 現在のリング温度
    pub temp_ring: ThermodynamicTemperature,
    /// 現在のリング抵抗 (温度依存)
    pub resistance_ring: ElectricalResistance,
    /// 現在のコイル抵抗 (温度依存)
    pub resistance_coil: ElectricalResistance,

    /// 発生推力 (Z方向)
    pub generated_force_z: Force,
    /// ジュール熱発生量 (積算ではなく瞬時値またはステップごとの量)
    pub generated_heat_joule: Energy,
}

impl State {
    pub fn new_from_config(config: &SimConfig) -> Self {
        Self {
            t: Time::new::<second>(0.0),
            z: Vector3::new(Length::new::<meter>(0.0), Length::new::<meter>(0.0), Length::new::<meter>(config.initial_z)),
            v: Vector3::new(Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0)),
            theta: Vector3::new(Angle::new::<radian>(0.0), Angle::new::<radian>(0.0), Angle::new::<radian>(0.0)),
            omega: Vector3::new(AngularVelocity::new::<radian_per_second>(0.0), AngularVelocity::new::<radian_per_second>(0.0), AngularVelocity::new::<radian_per_second>(0.0)),
            current_coil: ElectricCurrent::new::<ampere>(0.0),
            current_ring: ElectricCurrent::new::<ampere>(0.0),
            voltage_cap: ElectricPotential::new::<volt>(config.charging_voltage),
            temp_coil: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
            temp_ring: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
            // リングの抵抗: アルミリングの典型的な値（数mΩ〜数十mΩ）
            resistance_ring: ElectricalResistance::new::<ohm>(0.01), // 10 mΩ
            // コイルの抵抗: 銅線の典型的な値（数十mΩ〜数百mΩ）
            resistance_coil: ElectricalResistance::new::<ohm>(config.nominal_circuit_resistance),
            generated_force_z: Force::new::<newton>(0.0),
            generated_heat_joule: Energy::new::<joule>(0.0),
        }
    }
}

/// その回のスペック
#[derive(Clone)]
pub struct InstanceSpecs {
    /// 質量誤差 (公称値からのズレ)
    pub mass_offset: Mass,
    /// 充電電圧誤差
    pub voltage_offset: ElectricPotential,
    /// 回路抵抗誤差
    pub r_circuit_offset: ElectricalResistance,
    /// 初期位置誤差
    pub initial_z_error: Vector3<Length>,
    /// 初期角度誤差
    pub initial_theta_error: Vector3<Angle>,

    /// 空力係数倍率 (1.05倍など)
    pub drag_coeff_factor: Ratio,
    /// 摩擦係数倍率
    pub friction_factor: Ratio,

    /// 初期コイル温度
    pub initial_temp_coil: ThermodynamicTemperature,
    /// 初期リング温度
    pub initial_temp_ring: ThermodynamicTemperature,
    /// 風
    pub wind_velocity: Vector3<Velocity>,
    /// 残留磁束密度
    pub remnant_core_magnetization: MagneticFluxDensity,

    // --- マップ・シード ---
    pub friction_seed: u64,
    // #[serde(skip)]
    /// 摩擦マップ
    pub friction_map: FrictionMap,
    // #[serde(skip)]
    /// 鉄心形状マップ
    pub core_shape_map: CoreShapeMap,
}

impl InstanceSpecs {
    // 定数からデフォルト値を生成するメソッドなどを追加可能
}

/// 装置依存の定数 (BaseSpecs)
#[derive(Clone)]
pub struct BaseSpecs {
    /// コンデンサ容量
    pub capacitance: Capacitance,
    /// 公称回路抵抗
    pub nominal_r_circuit: ElectricalResistance,
    /// 公称充電電圧
    pub nominal_charging_voltage: ElectricPotential,
    /// 回路浮遊インダクタンス
    pub stray_inductance: Inductance,
    /// サイリスタ電圧降下
    pub thyristor_drop: ElectricPotential,

    /// コイル巻き数
    pub coil_turns: f64,
    /// コイル導線断面積 (熱計算用)
    pub coil_wire_cross_section: Area,
    /// コイル導線総質量 (熱計算用)
    pub coil_wire_total_mass: Mass,
    /// コイル導線の比熱容量
    pub coil_specific_heat: SpecificHeatCapacity,
    /// コイルの基準抵抗 (20℃)
    pub coil_resistance_base: ElectricalResistance,

    /// 自己インダクタンスマップ (電流依存)
    pub self_inductance_map: SelfInductanceMap,
    /// 相互インダクタンスマップ (位置依存)
    pub mutual_inductance_map: MutualInductanceMap,

    /// リング質量 (公称値)
    pub ring_mass_base: Mass,
    /// リング内径
    pub ring_inner_diameter: Length,
    /// リング外径
    pub ring_outer_diameter: Length,
    /// リング材料密度
    pub ring_material_density: MassDensity,
    /// リング比熱容量
    pub ring_specific_heat: SpecificHeatCapacity,
    /// リング基準抵抗率 (20℃)
    pub ring_resistivity_base: ElectricalResistivity,

    /// 空力中心オフセット
    pub aerodynamic_center_offset: Length,
    /// 慣性モーメント
    pub moment_of_inertia: MomentOfInertia,
    /// 重力加速度
    pub gravity: Acceleration,

    /// 基準初期位置
    pub nominal_first_z: Vector3<Length>,
    /// 基準初期速度
    pub nominal_first_v: Vector3<Velocity>,
    /// 基準初期傾き
    pub nominal_first_theta: Vector3<Angle>,
    /// 発射台角度(rad)
    pub launcher_angle: Vector3<Angle>,

    /// 空気慣性抵抗マップ (kg/m)
    pub drag_inertial_map: AerodynamicMap<LinearMassDensity>,
    /// 空気粘性抵抗マップ (kg/s)
    pub drag_viscous_map: AerodynamicMap<MassRate>,
}

impl BaseSpecs {
    pub fn from_config(
        config: &SimConfig,
        self_inductance_map: SelfInductanceMap,
        mutual_inductance_map: MutualInductanceMap,
        drag_inertial_map: AerodynamicMap<LinearMassDensity>,
        drag_viscous_map: AerodynamicMap<MassRate>,
    ) -> Self {
        // コイル断面積の概算 (円形断面と仮定)
        let wire_area = Area::new::<uom::si::area::square_meter>(PI * (config.coil_wire_diameter / 2.0).powi(2));

        // コイル質量の概算 (2*pi*r * turns * area * density)
        let coil_len = 2.0 * PI * config.coil_radius * config.coil_turns;
        let coil_mass = Mass::new::<kilogram>(coil_len * wire_area.get::<uom::si::area::square_meter>() * config.cu_density);

        // リング質量の概算 (pi*(ro^2 - ri^2) * h * density)
        let ring_area = PI * ((config.ring_outer_diameter/2.0).powi(2) - (config.ring_inner_diameter/2.0).powi(2));
        let ring_vol = ring_area * config.ring_height;
        let ring_mass = Mass::new::<kilogram>(ring_vol * config.al_density);

        // 慣性モーメント (円筒: 1/2 * m * (ri^2 + ro^2))
        let moment = 0.5 * ring_mass.get::<kilogram>() * ((config.ring_inner_diameter/2.0).powi(2) + (config.ring_outer_diameter/2.0).powi(2));

        Self {
            capacitance: Capacitance::new::<farad>(config.capacitance),
            nominal_r_circuit: ElectricalResistance::new::<ohm>(config.nominal_circuit_resistance),
            nominal_charging_voltage: ElectricPotential::new::<volt>(config.charging_voltage),
            stray_inductance: Inductance::new::<henry>(config.stray_inductance),
            thyristor_drop: ElectricPotential::new::<volt>(config.thyristor_drop),

            coil_turns: config.coil_turns,
            coil_wire_cross_section: wire_area,
            coil_wire_total_mass: coil_mass,
            coil_specific_heat: SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(config.cu_specific_heat),
            coil_resistance_base: ElectricalResistance::new::<ohm>(0.0), // TODO: 計算または定数化

            self_inductance_map,
            mutual_inductance_map,

            ring_mass_base: ring_mass,
            ring_inner_diameter: Length::new::<meter>(config.ring_inner_diameter),
            ring_outer_diameter: Length::new::<meter>(config.ring_outer_diameter),
            ring_material_density: MassDensity::new::<kilogram_per_cubic_meter>(config.al_density),
            ring_specific_heat: SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(config.al_specific_heat),
            ring_resistivity_base: ElectricalResistivity::new::<ohm_meter>(config.al_resistivity),

            aerodynamic_center_offset: Length::new::<meter>(0.0), // TODO
            moment_of_inertia: MomentOfInertia::new::<uom::si::moment_of_inertia::kilogram_square_meter>(moment),
            gravity: Acceleration::new::<meter_per_second_squared>(config.gravity),

            nominal_first_z: Vector3::new(Length::new::<meter>(0.0), Length::new::<meter>(0.0), Length::new::<meter>(config.initial_z)),
            nominal_first_v: Vector3::new(Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0)),
            nominal_first_theta: Vector3::new(Angle::new::<radian>(0.0), Angle::new::<radian>(0.0), Angle::new::<radian>(0.0)),
            launcher_angle: Vector3::new(Angle::new::<degree>(0.0), Angle::new::<degree>(config.launcher_angle_deg), Angle::new::<degree>(0.0)),

            drag_inertial_map,
            drag_viscous_map,
        }
    }
}

use std::f64::consts::PI;
