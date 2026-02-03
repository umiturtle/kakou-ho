pub mod simulator;
pub mod model;
pub mod physics;
pub mod constants;
pub mod logger;
pub mod config;

#[cfg(test)]
mod simulator_tests;

use pyo3::prelude::*;
use crate::model::specs::{BaseSpecs, InstanceSpecs, State};
use crate::simulator::Simulator;
use crate::logger::SimulationLogger;
use crate::config::SimConfig;
use uom::si::f64::{Mass, ElectricPotential, ElectricalResistance, Length, Angle, Ratio, ThermodynamicTemperature, Velocity, MagneticFluxDensity, Inductance, ElectricCurrent};
use uom::si::mass::kilogram;
use uom::si::electric_potential::volt;
use uom::si::electrical_resistance::ohm;
use uom::si::length::meter;
use uom::si::angle::radian;
use uom::si::ratio::ratio;
use uom::si::thermodynamic_temperature::kelvin;
use uom::si::velocity::meter_per_second;
use uom::si::magnetic_flux_density::tesla;
use uom::si::inductance::henry;
use uom::si::electric_current::ampere;
use nalgebra::Vector3;
use rayon::prelude::*;

/// Pythonから渡されるパラメータ構造体
#[pyclass]
#[derive(Clone, Debug)]
pub struct SimParams {
    #[pyo3(get, set)]
    pub mass_offset: f64,
    #[pyo3(get, set)]
    pub voltage_offset: f64,
    #[pyo3(get, set)]
    pub r_circuit_offset: f64,
    #[pyo3(get, set)]
    pub initial_z_error_z: f64,
    #[pyo3(get, set)]
    pub drag_coeff_factor: f64,
    #[pyo3(get, set)]
    pub friction_factor: f64,
    #[pyo3(get, set)]
    pub wind_velocity_x: f64,
}

#[pymethods]
impl SimParams {
    #[new]
    fn new() -> Self {
        Self {
            mass_offset: 0.0,
            voltage_offset: 0.0,
            r_circuit_offset: 0.0,
            initial_z_error_z: 0.0,
            drag_coeff_factor: 1.0,
            friction_factor: 1.0,
            wind_velocity_x: 0.0,
        }
    }
}

// 簡易的なマップ生成ヘルパー
fn create_dummy_maps(config: &SimConfig) -> (crate::model::core::CoreShapeMap, crate::model::core::SelfInductanceMap, crate::model::core::MutualInductanceMap) {
    let core_shape_map = crate::model::core::CoreShapeMap::new(vec![
        (Length::new::<meter>(-1.0), Length::new::<meter>(config.coil_radius * 0.8)),
        (Length::new::<meter>(10.0), Length::new::<meter>(config.coil_radius * 0.8)),
    ]);

    // 自己インダクタンス: テストコード同様の値
    let self_inductance_map = crate::model::core::SelfInductanceMap::new(vec![
        (ElectricCurrent::new::<ampere>(0.0), Inductance::new::<henry>(1.0e-3)), // 1 mH
        (ElectricCurrent::new::<ampere>(10000.0), Inductance::new::<henry>(0.8e-3)), // 0.8 mH
    ]);

    // 相互インダクタンス: テストコード同様
    let mut m_data = Vec::new();
    let points = vec![
        (Length::new::<meter>(0.0), Inductance::new::<henry>(1.0e-5)),
        (Length::new::<meter>(0.1), Inductance::new::<henry>(2.0e-5)),
        (Length::new::<meter>(0.2), Inductance::new::<henry>(1.5e-5)),
    ];
    for (z, l) in points {
        m_data.push((z, l));
    }
    let mutual_inductance_map = crate::model::core::MutualInductanceMap::new(m_data);

    (core_shape_map, self_inductance_map, mutual_inductance_map)
}

/// シミュレーションを実行し、結果を返す関数
#[pyfunction]
fn run_simulation(config: SimConfig, params: SimParams, return_log: bool) -> PyResult<(f64, f64, String, String)> {
    let friction_map = crate::model::friction::FrictionMap::new(0, 10.0, config.friction_base_mu, config.friction_roughness);
    let (core_shape_map, self_inductance_map, mutual_inductance_map) = create_dummy_maps(&config);

    let drag_inertial_map = crate::model::aerodynamic::AerodynamicMap::new(
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.01),
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.02),
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.05)
    );
    let drag_viscous_map = crate::model::aerodynamic::AerodynamicMap::new(
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.001),
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.002),
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.005)
    );

    let base_specs = BaseSpecs::from_config(
        &config,
        self_inductance_map,
        mutual_inductance_map,
        drag_inertial_map,
        drag_viscous_map
    );

    let instance_specs = InstanceSpecs {
        mass_offset: Mass::new::<kilogram>(params.mass_offset),
        voltage_offset: ElectricPotential::new::<volt>(params.voltage_offset),
        r_circuit_offset: ElectricalResistance::new::<ohm>(params.r_circuit_offset),
        initial_z_error: Vector3::new(Length::new::<meter>(0.0), Length::new::<meter>(0.0), Length::new::<meter>(params.initial_z_error_z)),
        initial_theta_error: Vector3::new(Angle::new::<radian>(0.0), Angle::new::<radian>(0.0), Angle::new::<radian>(0.0)),
        drag_coeff_factor: Ratio::new::<ratio>(params.drag_coeff_factor),
        friction_factor: Ratio::new::<ratio>(params.friction_factor),
        initial_temp_coil: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
        initial_temp_ring: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
        wind_velocity: Vector3::new(Velocity::new::<meter_per_second>(params.wind_velocity_x), Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0)),
        remnant_core_magnetization: MagneticFluxDensity::new::<tesla>(0.0),
        friction_seed: 0,
        friction_map,
        core_shape_map,
    };

    let state = State::new_from_config(&config);
    let mut sim = Simulator::new(base_specs, instance_specs, state);

    let downsample = if return_log { 100 } else { 1000000 };
    let mut logger = if return_log { Some(SimulationLogger::new(downsample)) } else { None };

    let dt = uom::si::f64::Time::new::<uom::si::time::second>(config.dt);
    let duration = config.simulation_duration;
    let steps = (duration / config.dt) as usize;

    let mut max_velocity = 0.0;
    let mut exit_reason = "Completed".to_string();

    for i in 0..steps {
        sim.step(dt);

        if let Some(ref mut l) = logger {
            l.log(&sim.state);
        }

        let v_z = sim.state.v.z.get::<meter_per_second>();
        if v_z > max_velocity {
            max_velocity = v_z;
        }

        // 数値安定性チェック（より厳格に）
        let i_coil = sim.state.current_coil.get::<ampere>();
        let i_ring = sim.state.current_ring.get::<ampere>();
        let v_cap = sim.state.voltage_cap.get::<uom::si::electric_potential::volt>();
        let z_val = sim.state.z.z.get::<meter>();

        // NaN/Inf チェック
        if !v_z.is_finite() || !i_coil.is_finite() || !i_ring.is_finite() || !v_cap.is_finite() {
            exit_reason = format!("Diverged: Non-finite values at step {}: v_z={}, I_coil={}, I_ring={}, V_cap={}",
                                i, v_z, i_coil, i_ring, v_cap);
            break;
        }

        // 物理的に不合理な値のチェック
        if v_z.abs() > 1000.0 {
            exit_reason = format!("Diverged: Velocity too high ({} m/s) at step {}", v_z, i);
            break;
        }
        if z_val.abs() > 100.0 {
            exit_reason = format!("Diverged: Position too far ({} m) at step {}", z_val, i);
            break;
        }
        if i_coil.abs() > 1.0e6 || i_ring.abs() > 1.0e6 {
            exit_reason = format!("Diverged: Current too high at step {}: I_coil={}, I_ring={}",
                                i, i_coil, i_ring);
            break;
        }

        // 終了判定: 地面に付いたか (z < -0.01)
        if z_val < -0.01 {
            exit_reason = "Hit ground".to_string();
            break;
        }
    }

    let final_distance = sim.state.z.z.get::<meter>();
    let log_json = if let Some(l) = logger { l.to_json() } else { "{}".to_string() };

    Ok((final_distance, max_velocity, log_json, exit_reason))
}

/// 複数回のシミュレーションを並列実行する関数
#[pyfunction]
fn run_parallel_simulations(config: SimConfig, params_list: Vec<SimParams>) -> PyResult<Vec<(f64, f64)>> {
    let friction_map = crate::model::friction::FrictionMap::new(0, 10.0, config.friction_base_mu, config.friction_roughness);
    let (core_shape_map, self_inductance_map, mutual_inductance_map) = create_dummy_maps(&config);

    let drag_inertial_map = crate::model::aerodynamic::AerodynamicMap::new(
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.01),
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.02),
        uom::si::f64::LinearMassDensity::new::<uom::si::linear_mass_density::kilogram_per_meter>(0.05)
    );
    let drag_viscous_map = crate::model::aerodynamic::AerodynamicMap::new(
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.001),
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.002),
        uom::si::f64::MassRate::new::<uom::si::mass_rate::kilogram_per_second>(0.005)
    );

    let base_specs_template = BaseSpecs::from_config(
        &config,
        self_inductance_map,
        mutual_inductance_map,
        drag_inertial_map,
        drag_viscous_map
    );

    let results: Vec<(f64, f64)> = params_list.par_iter().map(|params| {
        let instance_specs = InstanceSpecs {
            mass_offset: Mass::new::<kilogram>(params.mass_offset),
            voltage_offset: ElectricPotential::new::<volt>(params.voltage_offset),
            r_circuit_offset: ElectricalResistance::new::<ohm>(params.r_circuit_offset),
            initial_z_error: Vector3::new(Length::new::<meter>(0.0), Length::new::<meter>(0.0), Length::new::<meter>(params.initial_z_error_z)),
            initial_theta_error: Vector3::new(Angle::new::<radian>(0.0), Angle::new::<radian>(0.0), Angle::new::<radian>(0.0)),
            drag_coeff_factor: Ratio::new::<ratio>(params.drag_coeff_factor),
            friction_factor: Ratio::new::<ratio>(params.friction_factor),
            initial_temp_coil: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
            initial_temp_ring: ThermodynamicTemperature::new::<kelvin>(config.initial_temp),
            wind_velocity: Vector3::new(Velocity::new::<meter_per_second>(params.wind_velocity_x), Velocity::new::<meter_per_second>(0.0), Velocity::new::<meter_per_second>(0.0)),
            remnant_core_magnetization: MagneticFluxDensity::new::<tesla>(0.0),
            friction_seed: 0,
            friction_map: friction_map.clone(),
            core_shape_map: core_shape_map.clone(),
        };

        let state = State::new_from_config(&config);
        let mut sim = Simulator::new(base_specs_template.clone(), instance_specs, state);

        let dt = uom::si::f64::Time::new::<uom::si::time::second>(config.dt);
        let duration = config.simulation_duration;
        let steps = (duration / config.dt) as usize;

        let mut max_velocity = 0.0;

        for _ in 0..steps {
            sim.step(dt);

            let v_z = sim.state.v.z.get::<meter_per_second>();
            if v_z > max_velocity {
                max_velocity = v_z;
            }

            if v_z.abs() > 1000.0 || sim.state.z.z.get::<meter>().abs() > 100.0 {
                break; // 発散ガード
            }

            if sim.state.z.z.get::<meter>() < -0.01 {
                break;
            }
        }

        (sim.state.z.z.get::<meter>(), max_velocity)
    }).collect();

    Ok(results)
}

#[pymodule]
fn kakou(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<SimConfig>()?;
    m.add_class::<SimParams>()?;
    m.add_function(wrap_pyfunction!(run_simulation, m)?)?;
    m.add_function(wrap_pyfunction!(run_parallel_simulations, m)?)?;
    Ok(())
}
