use uom::si::f64::{
    ElectricCurrent, ElectricPotential, ElectricalResistance, Inductance, Force
};
use uom::si::electric_potential::volt;
use uom::si::electric_current::ampere;
use uom::si::force::newton;

/// 電気回路の微分方程式 (dI/dt, dV/dt) を計算する
///
/// 回路方程式:
/// 1. コンデンサ放電: dV_cap/dt = -I_coil / C
/// 2. コイル回路: (L_coil + L_stray) * dI_coil/dt + M * dI_ring/dt + (R_coil + R_circuit) * I_coil + v * dM/dz * I_ring = V_cap - V_thyristor
/// 3. リング回路: L_ring * dI_ring/dt + M * dI_coil/dt + R_ring * I_ring + v * dM/dz * I_coil = 0
///
/// これを行列形式で解いて dI_coil/dt, dI_ring/dt を求める。
/// [ L_coil+L_stray   M      ] [ dI_coil/dt ]   [ V_cap - V_thy - (R_coil+R_circ)*I_coil - v*dM/dz*I_ring ]
/// [ M                L_ring ] [ dI_ring/dt ] = [ -R_ring*I_ring - v*dM/dz*I_coil                       ]
///
/// 行列式 det = (L_coil+L_stray)*L_ring - M^2
///
pub fn calculate_electrical_derivatives(
    current_coil: ElectricCurrent,
    current_ring: ElectricCurrent,
    voltage_cap: ElectricPotential,
    l_coil: Inductance,
    l_stray: Inductance,
    l_ring: Inductance,
    mutual_inductance: Inductance, // M
    dmdz: f64, // dM/dz (H/m) だが uom での扱いが難しいため f64 で渡すか、Inductance/Length とする
    resistance_coil: ElectricalResistance,
    resistance_circuit: ElectricalResistance,
    resistance_ring: ElectricalResistance,
    capacitance: uom::si::f64::Capacitance,
    thyristor_drop: ElectricPotential,
    velocity_z: uom::si::f64::Velocity,
) -> (ElectricCurrent, ElectricCurrent, ElectricPotential) { // (dI_coil/dt, dI_ring/dt, dV_cap/dt) の「変化率」を返す。単位は A/s, V/s だが uom の型定義が面倒なので、ここでは便宜上 ElectricCurrent, ElectricPotential を返り値の型として使い、呼び出し元で dt を掛ける想定にするか、あるいはSI単位系で計算して値を返す。
    // uom で dI/dt (A/s) の型を作るのは手間なので、ここでは計算内部は f64 で行い、
    // 戻り値も「1秒あたりの変化量」として返すことにする。
    // 呼び出し元で `current_coil + deriv.0 * dt` のように使う。

    let i_c = current_coil.get::<ampere>();
    let i_r = current_ring.get::<ampere>();
    let v_cap = voltage_cap.get::<volt>();

    let l_c = l_coil.get::<uom::si::inductance::henry>();
    let l_s = l_stray.get::<uom::si::inductance::henry>();
    let l_r = l_ring.get::<uom::si::inductance::henry>();
    let m = mutual_inductance.get::<uom::si::inductance::henry>();

    let r_c = resistance_coil.get::<uom::si::electrical_resistance::ohm>();
    let r_circ = resistance_circuit.get::<uom::si::electrical_resistance::ohm>();
    let r_r = resistance_ring.get::<uom::si::electrical_resistance::ohm>();

    let c = capacitance.get::<uom::si::capacitance::farad>();
    let v_thy = thyristor_drop.get::<volt>();
    let v_z = velocity_z.get::<uom::si::velocity::meter_per_second>();

    // コンデンサ電圧の変化率 dV/dt = -I / C
    // サイリスタが導通している場合のみ電流が流れる（逆流阻止などは呼び出し元で判定するか、ここで判定するか）
    // ここでは単純に微分方程式を記述する
    // ただし、電流が0以下になろうとしたら（逆流）、サイリスタがオフになるため電流は0で固定されるべき。
    // 簡易的に、電流が正または電圧が閾値以上なら放電継続とする。
    let dv_cap_dt = if v_cap > v_thy || i_c > 0.0 {
        -i_c / c
    } else {
        0.0
    };

    // 連立方程式の右辺 (RHS)
    // Eq1: (L_c + L_s) * dIc/dt + M * dIr/dt = V_cap - V_thy - (R_c + R_circ) * Ic - v * dM/dz * Ir
    // Eq2: M * dIc/dt + L_r * dIr/dt         = -R_r * Ir - v * dM/dz * Ic

    // 速度起電力項
    let emf_speed_coil = v_z * dmdz * i_r; // v * dM/dz * Ir
    let emf_speed_ring = v_z * dmdz * i_c; // v * dM/dz * Ic

    // 電圧降下項
    let drop_coil = (r_c + r_circ) * i_c;
    let drop_ring = r_r * i_r;

    // 有効電圧
    // サイリスタ電圧降下を考慮。電圧が足りない場合は電流が流れない等の処理は必要だが、
    // ここでは連続的な物理モデルとして記述。
    // 電流が流れている間は電圧が低くてもインダクタンスにより流れ続けるため、
    // 単純に v_cap - v_thy とする。ただし、逆電圧阻止は別途考慮が必要。
    let v_source = if v_cap > v_thy { v_cap - v_thy } else { 0.0 };

    // サイリスタの逆流阻止ロジック:
    // もし電流が0以下で、かつ印加電圧も負（または不十分）なら、電流変化率は0（電流0を維持）
    // ここでは簡易的に、電流が流れているか、電圧が十分なら計算を行う。
    // そうでなければ dI/dt = 0 とする（厳密には不連続だが）

    let rhs1 = v_source - drop_coil - emf_speed_coil;
    let rhs2 = -drop_ring - emf_speed_ring;

    // 行列式
    let l1 = l_c + l_s;
    let l2 = l_r;
    let det = l1 * l2 - m * m;

    // 初期ステップで詳細ログ出力
    static mut STEP_COUNT: i32 = 0;
    unsafe {
        STEP_COUNT += 1;
        if STEP_COUNT <= 3 {
            eprintln!("\n=== ELECTRICAL CALC STEP {} ===", STEP_COUNT);
            eprintln!("Input: V_cap={:.3}V, I_coil={:.6}A, I_ring={:.6}A, v_z={:.3}m/s", v_cap, i_c, i_r, v_z);
            eprintln!("Inductance: L1(Lcoil+Lstray)={:.2e}, L2(Lring)={:.2e}, M={:.2e}", l1, l2, m);
            eprintln!("Determinant: det = L1*L2 - M^2 = {:.2e} * {:.2e} - ({:.2e})^2 = {:.2e}", 
                l1, l2, m, det);
            eprintln!("RHS: rhs1={:.3}V (v_source-drop-emf), rhs2={:.3}V", rhs1, rhs2);
            eprintln!("Resistance: Rc+Rcircuit={:.3}Ω, Rring={:.3}Ω", r_c + r_circ, r_r);
        }
    }

    if det.abs() < 1e-12 {
        // 特異点（ありえないが回避）
        eprintln!("ERROR: det too small: {:.2e}", det);
        return (
            ElectricCurrent::new::<ampere>(0.0),
            ElectricCurrent::new::<ampere>(0.0),
            ElectricPotential::new::<volt>(dv_cap_dt)
        );
    }

    // クラメルの公式または逆行列で解く
    // [ dIc/dt ] = (1/det) * [ L2   -M ] [ rhs1 ]
    // [ dIr/dt ]             [ -M   L1 ] [ rhs2 ]

    let mut dic_dt = (l2 * rhs1 - m * rhs2) / det;
    let dir_dt = (-m * rhs1 + l1 * rhs2) / det;

    // 異常検知用ログ
    unsafe {
        if STEP_COUNT <= 3 || dic_dt.abs() > 100.0 || dir_dt.abs() > 100.0 {
            eprintln!("Output: dI_coil/dt={:.2e}A/s, dI_ring/dt={:.2e}A/s", dic_dt, dir_dt);
            if dic_dt.abs() > 100.0 || dir_dt.abs() > 100.0 {
                eprintln!("WARNING: Large derivative detected!");
            }
        }
    }

    // サイリスタによる電流遮断（簡易）
    if i_c <= 0.0 && dic_dt < 0.0 && v_source <= 0.0 {
        dic_dt = 0.0;
    }

    (
        ElectricCurrent::new::<ampere>(dic_dt), // これは A/s だが便宜上 A 型で返す
        ElectricCurrent::new::<ampere>(dir_dt),
        ElectricPotential::new::<volt>(dv_cap_dt) // V/s
    )
}

/// ローレンツ力 (Z方向推力) を計算する
/// F = I_coil * I_ring * dM/dz
pub fn calculate_force_z(
    current_coil: ElectricCurrent,
    current_ring: ElectricCurrent,
    dmdz: f64, // H/m
) -> Force {
    let i_c = current_coil.get::<ampere>();
    let i_r = current_ring.get::<ampere>();

    let f = i_c * i_r * dmdz;
    Force::new::<newton>(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uom::si::electric_current::ampere;
    use uom::si::electric_potential::volt;
    use uom::si::electrical_resistance::ohm;
    use uom::si::inductance::henry;
    use uom::si::capacitance::farad;
    use uom::si::velocity::meter_per_second;
    use uom::si::force::newton;

    #[test]
    fn test_calculate_force_z_basic() {
        let i_coil = ElectricCurrent::new::<ampere>(100.0);
        let i_ring = ElectricCurrent::new::<ampere>(-50.0);
        let dmdz = 1.0e-4; // H/m

        let force = calculate_force_z(i_coil, i_ring, dmdz);

        // F = I_coil * I_ring * dM/dz
        let expected = 100.0 * (-50.0) * 1.0e-4;
        assert!((force.get::<newton>() - expected).abs() < 1e-9);
    }

    #[test]
    fn test_calculate_force_z_zero_current() {
        let force1 = calculate_force_z(
            ElectricCurrent::new::<ampere>(0.0),
            ElectricCurrent::new::<ampere>(100.0),
            1.0e-4
        );
        assert_eq!(force1.get::<newton>(), 0.0);

        let force2 = calculate_force_z(
            ElectricCurrent::new::<ampere>(100.0),
            ElectricCurrent::new::<ampere>(0.0),
            1.0e-4
        );
        assert_eq!(force2.get::<newton>(), 0.0);
    }

    #[test]
    fn test_calculate_force_z_direction() {
        let i_coil = ElectricCurrent::new::<ampere>(100.0);
        let dmdz = 1.0e-4;

        // リング電流が負なら引力（負の力）
        let force_neg = calculate_force_z(
            i_coil,
            ElectricCurrent::new::<ampere>(-50.0),
            dmdz
        );
        assert!(force_neg.get::<newton>() < 0.0);

        // リング電流が正なら斥力（正の力）
        let force_pos = calculate_force_z(
            i_coil,
            ElectricCurrent::new::<ampere>(50.0),
            dmdz
        );
        assert!(force_pos.get::<newton>() > 0.0);
    }

    #[test]
    fn test_electrical_derivatives_capacitor_discharge() {
        let i_coil = ElectricCurrent::new::<ampere>(10.0);
        let i_ring = ElectricCurrent::new::<ampere>(0.0);
        let v_cap = ElectricPotential::new::<volt>(100.0);
        let c = uom::si::f64::Capacitance::new::<farad>(0.1);

        let l_coil = Inductance::new::<henry>(1.0e-3);
        let l_stray = Inductance::new::<henry>(1.0e-5);
        let l_ring = Inductance::new::<henry>(1.0e-6);
        let m = Inductance::new::<henry>(1.0e-5);

        let r_coil = ElectricalResistance::new::<ohm>(0.01);
        let r_circuit = ElectricalResistance::new::<ohm>(0.01);
        let r_ring = ElectricalResistance::new::<ohm>(0.001);
        let v_thy = ElectricPotential::new::<volt>(1.0);
        let v_z = uom::si::f64::Velocity::new::<meter_per_second>(0.0);

        let (_, _, dv_dt) = calculate_electrical_derivatives(
            i_coil, i_ring, v_cap,
            l_coil, l_stray, l_ring, m, 0.0,
            r_coil, r_circuit, r_ring, c, v_thy, v_z
        );

        // dV/dt = -I/C
        let expected_dv_dt = -10.0 / 0.1;
        assert!((dv_dt.get::<volt>() - expected_dv_dt).abs() < 1e-6);
    }

    #[test]
    fn test_electrical_derivatives_no_backflow() {
        // 電流が0でサイリスタがオフの場合
        let i_coil = ElectricCurrent::new::<ampere>(0.0);
        let i_ring = ElectricCurrent::new::<ampere>(0.0);
        let v_cap = ElectricPotential::new::<volt>(0.5); // サイリスタ降下以下

        let c = uom::si::f64::Capacitance::new::<farad>(0.1);
        let l_coil = Inductance::new::<henry>(1.0e-3);
        let l_stray = Inductance::new::<henry>(1.0e-5);
        let l_ring = Inductance::new::<henry>(1.0e-6);
        let m = Inductance::new::<henry>(1.0e-5);
        let r_coil = ElectricalResistance::new::<ohm>(0.01);
        let r_circuit = ElectricalResistance::new::<ohm>(0.01);
        let r_ring = ElectricalResistance::new::<ohm>(0.001);
        let v_thy = ElectricPotential::new::<volt>(1.0);
        let v_z = uom::si::f64::Velocity::new::<meter_per_second>(0.0);

        let (dic_dt, _, dv_dt) = calculate_electrical_derivatives(
            i_coil, i_ring, v_cap,
            l_coil, l_stray, l_ring, m, 0.0,
            r_coil, r_circuit, r_ring, c, v_thy, v_z
        );

        // 電圧が低く電流が0なら変化しない
        assert_eq!(dv_dt.get::<volt>(), 0.0);
        assert_eq!(dic_dt.get::<ampere>(), 0.0);
    }

    #[test]
    fn test_electrical_derivatives_induced_emf() {
        // 速度起電力のテスト
        let i_coil = ElectricCurrent::new::<ampere>(100.0);
        let i_ring = ElectricCurrent::new::<ampere>(-50.0);
        let v_cap = ElectricPotential::new::<volt>(50.0);

        let c = uom::si::f64::Capacitance::new::<farad>(0.1);
        let l_coil = Inductance::new::<henry>(1.0e-3);
        let l_stray = Inductance::new::<henry>(1.0e-5);
        let l_ring = Inductance::new::<henry>(1.0e-6);
        let m = Inductance::new::<henry>(1.0e-5);
        let dmdz = 1.0e-4; // H/m

        let r_coil = ElectricalResistance::new::<ohm>(0.01);
        let r_circuit = ElectricalResistance::new::<ohm>(0.01);
        let r_ring = ElectricalResistance::new::<ohm>(0.001);
        let v_thy = ElectricPotential::new::<volt>(1.0);
        let v_z = uom::si::f64::Velocity::new::<meter_per_second>(10.0);

        let (dic_dt, dir_dt, _) = calculate_electrical_derivatives(
            i_coil, i_ring, v_cap,
            l_coil, l_stray, l_ring, m, dmdz,
            r_coil, r_circuit, r_ring, c, v_thy, v_z
        );

        // 速度が存在すると起電力が発生し、電流変化率に影響
        assert!(dic_dt.get::<ampere>().is_finite());
        assert!(dir_dt.get::<ampere>().is_finite());
    }

    #[test]
    fn test_electrical_derivatives_matrix_determinant_check() {
        // 特異行列のケース（M^2 = L1 * L2 となる極端な相互インダクタンス）
        let i_coil = ElectricCurrent::new::<ampere>(10.0);
        let i_ring = ElectricCurrent::new::<ampere>(-5.0);
        let v_cap = ElectricPotential::new::<volt>(100.0);

        let c = uom::si::f64::Capacitance::new::<farad>(0.1);
        let l_coil = Inductance::new::<henry>(1.0e-3);
        let l_stray = Inductance::new::<henry>(0.0);
        let l_ring = Inductance::new::<henry>(1.0e-6);
        let m = Inductance::new::<henry>(1.0e-4); // sqrt(1e-3 * 1e-6) = 1e-4.5なので近い

        let r_coil = ElectricalResistance::new::<ohm>(0.01);
        let r_circuit = ElectricalResistance::new::<ohm>(0.01);
        let r_ring = ElectricalResistance::new::<ohm>(0.001);
        let v_thy = ElectricPotential::new::<volt>(1.0);
        let v_z = uom::si::f64::Velocity::new::<meter_per_second>(0.0);

        let (dic_dt, dir_dt, _) = calculate_electrical_derivatives(
            i_coil, i_ring, v_cap,
            l_coil, l_stray, l_ring, m, 0.0,
            r_coil, r_circuit, r_ring, c, v_thy, v_z
        );

        // 特異点近くでも0を返す（エラーにならない）
        assert!(dic_dt.get::<ampere>().is_finite());
        assert!(dir_dt.get::<ampere>().is_finite());
    }
}

