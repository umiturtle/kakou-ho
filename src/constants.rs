//! シミュレーションで使用する定数・パラメータ定義
//! 値を変更する場合はこのファイルを編集してください。

// ==========================================
// シミュレーション設定
// ==========================================
pub const DT: f64 = 1.0e-6; // 時間刻み (s)
pub const SIMULATION_DURATION: f64 = 0.0001; // シミュレーション時間 (s) - 100 µs に短縮

// ==========================================
// 形状・幾何パラメータ
// ==========================================
pub const RAIL_LENGTH: f64 = 0.5; // レール長さ (m)
pub const LAUNCHER_ANGLE_DEG: f64 = 45.0; // 発射台角度 (度)

// リング
pub const RING_INNER_DIAMETER: f64 = 0.016; // (m)
pub const RING_OUTER_DIAMETER: f64 = 0.019; // (m)
pub const RING_HEIGHT: f64 = 0.01; // (m) (質量計算用)

// コイル
pub const COIL_RADIUS: f64 = 0.01; // (m) (平均半径など)
pub const COIL_TURNS: f64 = 10.0; // 巻き数
pub const COIL_WIRE_DIAMETER: f64 = 0.002; // 導線直径 (m)

// ==========================================
// 電気回路パラメータ
// ==========================================
pub const CAPACITANCE: f64 = 0.1; // コンデンサ容量 (F) - 実際の値
pub const CHARGING_VOLTAGE: f64 = 30.0; // 充電電圧 (V) - 実際の値
pub const NOMINAL_CIRCUIT_RESISTANCE: f64 = 0.01; // 回路抵抗 (Ohm)
pub const STRAY_INDUCTANCE: f64 = 2.0e-5; // 浮遊インダクタンス (H)
pub const THYRISTOR_DROP: f64 = 1.5; // サイリスタ電圧降下 (V)

// ==========================================
// 物性値
// ==========================================
// アルミ (リング)
pub const AL_DENSITY: f64 = 2700.0; // (kg/m^3)
pub const AL_RESISTIVITY: f64 = 2.65e-8; // (Ohm m)
pub const AL_SPECIFIC_HEAT: f64 = 900.0; // (J/kg K)

// 銅 (コイル)
pub const CU_DENSITY: f64 = 8960.0; // (kg/m^3)
pub const CU_RESISTIVITY: f64 = 1.68e-8; // (Ohm m)
pub const CU_SPECIFIC_HEAT: f64 = 385.0; // (J/kg K)

// ==========================================
// 環境・初期条件
// ==========================================
pub const GRAVITY: f64 = 9.80665; // (m/s^2)
pub const INITIAL_TEMP: f64 = 293.15; // 20度 (K)
pub const INITIAL_Z: f64 = 0.0; // 初期位置 (m)

// ==========================================
// マップ生成パラメータ
// ==========================================
pub const FRICTION_BASE_MU: f64 = 0.35; // 基準摩擦係数
pub const FRICTION_ROUGHNESS: f64 = 0.02; // 摩擦のばらつき

// ==========================================
// 誤差パラメータ (InstanceSpecs用) - 標準偏差 (Standard Deviation)
// ==========================================
pub const MASS_OFFSET_STD_DEV: f64 = 0.00000005; // 質量のばらつき (kg)
pub const VOLTAGE_OFFSET_STD_DEV: f64 = 0.5; // 電圧のばらつき (V)
pub const R_CIRCUIT_OFFSET_STD_DEV: f64 = 0.0001; // 回路抵抗のばらつき (Ohm)
pub const INITIAL_Z_ERROR_STD_DEV: f64 = 0.001; // 初期位置のばらつき (m)
pub const INITIAL_THETA_ERROR_STD_DEV: f64 = 0.1; // 初期角度のばらつき (rad)
pub const DRAG_COEFF_FACTOR_STD_DEV: f64 = 0.05; // 空力係数倍率のばらつき (比率, 1.0中心)
pub const FRICTION_FACTOR_STD_DEV: f64 = 0.1; // 摩擦係数倍率のばらつき (比率, 1.0中心)
pub const INITIAL_TEMP_COIL_STD_DEV: f64 = 2.0; // 初期コイル温度のばらつき (K)
pub const INITIAL_TEMP_RING_STD_DEV: f64 = 2.0; // 初期リング温度のばらつき (K)
pub const WIND_VELOCITY_STD_DEV: f64 = 0.5; // 風速のばらつき (m/s)
pub const REMNANT_MAGNETIZATION_STD_DEV: f64 = 0.01; // 残留磁化のばらつき (T)
