use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use crate::constants;

#[pyclass]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SimConfig {
    // ==========================================
    // シミュレーション設定
    // ==========================================
    #[pyo3(get, set)]
    pub dt: f64,
    #[pyo3(get, set)]
    pub simulation_duration: f64,
    #[pyo3(get, set)]
    pub debug_mode: bool, // デバッグモードフラグ

    // ==========================================
    // 形状・幾何パラメータ
    // ==========================================
    #[pyo3(get, set)]
    pub rail_length: f64,
    #[pyo3(get, set)]
    pub launcher_angle_deg: f64,

    // リング
    #[pyo3(get, set)]
    pub ring_inner_diameter: f64,
    #[pyo3(get, set)]
    pub ring_outer_diameter: f64,
    #[pyo3(get, set)]
    pub ring_height: f64,

    // コイル
    #[pyo3(get, set)]
    pub coil_radius: f64,
    #[pyo3(get, set)]
    pub coil_turns: f64,
    #[pyo3(get, set)]
    pub coil_wire_diameter: f64,

    // ==========================================
    // 電気回路パラメータ
    // ==========================================
    #[pyo3(get, set)]
    pub capacitance: f64,
    #[pyo3(get, set)]
    pub charging_voltage: f64,
    #[pyo3(get, set)]
    pub nominal_circuit_resistance: f64,
    #[pyo3(get, set)]
    pub stray_inductance: f64,
    #[pyo3(get, set)]
    pub thyristor_drop: f64,

    // ==========================================
    // 物性値
    // ==========================================
    // アルミ (リング)
    #[pyo3(get, set)]
    pub al_density: f64,
    #[pyo3(get, set)]
    pub al_resistivity: f64,
    #[pyo3(get, set)]
    pub al_specific_heat: f64,

    // 銅 (コイル)
    #[pyo3(get, set)]
    pub cu_density: f64,
    #[pyo3(get, set)]
    pub cu_resistivity: f64,
    #[pyo3(get, set)]
    pub cu_specific_heat: f64,

    // ==========================================
    // 環境・初期条件
    // ==========================================
    #[pyo3(get, set)]
    pub gravity: f64,
    #[pyo3(get, set)]
    pub initial_temp: f64,
    #[pyo3(get, set)]
    pub initial_z: f64,

    // ==========================================
    // マップ生成パラメータ
    // ==========================================
    #[pyo3(get, set)]
    pub friction_base_mu: f64,
    #[pyo3(get, set)]
    pub friction_roughness: f64,
}

#[pymethods]
impl SimConfig {
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    #[staticmethod]
    pub fn default_config() -> Self {
        Self::default()
    }

    /// TOMLファイルから設定を読み込む
    #[staticmethod]
    pub fn from_toml(path: &str) -> PyResult<Self> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            pyo3::exceptions::PyFileNotFoundError::new_err(format!("Failed to read config file: {}", e))
        })?;
        let config: Self = toml::from_str(&content).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("Failed to parse TOML: {}", e))
        })?;
        Ok(config)
    }

    /// 設定をTOMLファイルに保存する
    pub fn save_toml(&self, path: &str) -> PyResult<()> {
        let toml_string = toml::to_string(self).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("Failed to serialize config to TOML: {}", e))
        })?;
        std::fs::write(path, toml_string).map_err(|e| {
            pyo3::exceptions::PyIOError::new_err(format!("Failed to write config file: {}", e))
        })?;
        Ok(())
    }
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            dt: 1.0e-6, // 発散防止のため小さく設定
            simulation_duration: constants::SIMULATION_DURATION,
            debug_mode: false,
            rail_length: constants::RAIL_LENGTH,
            launcher_angle_deg: constants::LAUNCHER_ANGLE_DEG,
            ring_inner_diameter: constants::RING_INNER_DIAMETER,
            ring_outer_diameter: constants::RING_OUTER_DIAMETER,
            ring_height: constants::RING_HEIGHT,
            coil_radius: constants::COIL_RADIUS,
            coil_turns: constants::COIL_TURNS,
            coil_wire_diameter: constants::COIL_WIRE_DIAMETER,
            capacitance: constants::CAPACITANCE,
            charging_voltage: constants::CHARGING_VOLTAGE,
            nominal_circuit_resistance: constants::NOMINAL_CIRCUIT_RESISTANCE,
            stray_inductance: constants::STRAY_INDUCTANCE,
            thyristor_drop: constants::THYRISTOR_DROP,
            al_density: constants::AL_DENSITY,
            al_resistivity: constants::AL_RESISTIVITY,
            al_specific_heat: constants::AL_SPECIFIC_HEAT,
            cu_density: constants::CU_DENSITY,
            cu_resistivity: constants::CU_RESISTIVITY,
            cu_specific_heat: constants::CU_SPECIFIC_HEAT,
            gravity: constants::GRAVITY,
            initial_temp: constants::INITIAL_TEMP,
            initial_z: constants::INITIAL_Z,
            friction_base_mu: constants::FRICTION_BASE_MU,
            friction_roughness: constants::FRICTION_ROUGHNESS,
        }
    }
}
